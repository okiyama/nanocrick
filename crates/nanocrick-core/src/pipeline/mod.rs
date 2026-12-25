//! Operator chain execution (runtime-design §2–6).
use crate::savepoint::{Committer, Expect, FsStorage, Restored, Storage, Store};
use crate::state::{page_count, DirtyBitmap, StateTable};
use crate::NcError;
use nc_abi::{OpCtx, WireRecord};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

mod exec;
mod io;
mod ring;

pub use io::{FileSink, FileSource};
pub(crate) use io::start_writeback;

/// An operator's verdict on one record: `PASS`, `EMIT`, `DROP` or `REJECT`; any other value is a protocol violation (`bad_verdict`).
pub type Verdict = u8;
/// Pass the record to the next operator; after the last one it is not emitted.
pub const PASS: Verdict = 0;
/// Send the record to egress; valid from the last operator only.
pub const EMIT: Verdict = 1;
/// Stop the chain for this record without emitting it; state writes are kept.
pub const DROP: Verdict = 2;
/// Route the record to the DLQ; valid from the first operator only, before it writes anything.
pub const REJECT: Verdict = 3;

/// The protocol failure, if any, of operator `ctx.op_index` returning `v` (abi-design §9).
pub(crate) fn violation_of(ctx: &OpCtx, v: Verdict) -> Option<&'static str> {
    match v {
        PASS | DROP => None,
        EMIT if ctx.op_index + 1 == ctx.op_count => None,
        EMIT => Some("misplaced_emit"),
        REJECT if ctx.op_index == 0 => None,
        REJECT => Some("misplaced_reject"),
        _ => Some("bad_verdict"),
    }
}

thread_local! {
    /// Index within the current `apply_batch` slice of the record whose `apply` is running,
    /// so a caught panic can name its record. `usize::MAX` when unknown.
    static CURRENT_RECORD: Cell<usize> = const { Cell::new(usize::MAX) };
}

pub(crate) fn set_current_record(i: usize) {
    CURRENT_RECORD.with(|c| c.set(i));
}
pub(crate) fn current_record() -> usize {
    CURRENT_RECORD.with(|c| c.get())
}

/// The algebra flags of an operator (abi-design §9).
#[derive(Clone, Copy, Debug, Default)]
pub struct Algebra {
    /// The operator declares `NC_ALG_ASSOCIATIVE`.
    pub associative: bool,
    /// The operator declares `NC_ALG_COMMUTATIVE`.
    pub commutative: bool,
    /// The operator declares `NC_ALG_STICKY_ONLY`: every byte it owns that shares an 8-byte word with another operator's owned byte is a sticky `0` to `1` flag.
    pub sticky_only: bool,
}

/// An operator's static declaration (`nc_op_info_t`).
#[derive(Clone, Copy, Debug)]
pub struct OpInfo {
    /// The operator's name.
    pub name: &'static str,
    /// The ABI version the operator reports; `build()` requires `nc_abi::NC_ABI_VERSION`.
    pub abi_version: u32,
    /// The record layout the operator accepts; `build()` requires the pipeline's layout.
    pub layout_id: u8,
    /// The state profile the operator requires; `build()` requires the pipeline's profile.
    pub profile_id: u16,
    /// Bit `i` set: the operator may write slot byte `i`. Operators' masks must be pairwise disjoint.
    pub owned_slot_bytes: u64,
    /// Bit `k` set: the operator may write `op_scratch[k]`; operator `k` may claim only bit `k`.
    pub owned_scratch_bytes: u32,
    /// The operator's algebraic flags.
    pub algebra: Algebra,
}

/// Field-granular access to one live slot; never a `&mut StateSlot`.
#[derive(Clone, Copy)]
pub struct SlotRef<'a> {
    table: &'a StateTable,
    domain_id: u32,
    /// Bit `b` set: slot byte `b` is owned by the operator this ref was handed to.
    owned: u64,
}

impl<'a> SlotRef<'a> {
    pub(crate) fn new(table: &'a StateTable, domain_id: u32) -> SlotRef<'a> {
        assert!((domain_id as u64) < table.slot_count(), "slot {domain_id} out of range");
        SlotRef { table, domain_id, owned: u64::MAX }
    }
    /// The same slot, restricted to the operator-owned bytes in `owned` (bit `b` set: slot
    /// byte `b` is owned). Debug builds assert each setter's bytes lie in this mask.
    pub fn with_owned(self, owned: u64) -> SlotRef<'a> {
        SlotRef { owned, ..self }
    }
    /// Raw pointer to the slot for Tier-1 C operators (`nc_state_slot_t*`, NC-CORE-RT-042).
    /// Callers write through it only the bytes their operator owns.
    pub fn as_ptr(self) -> *mut nc_abi::StateSlot {
        self.table.byte_ptr(self.domain_id, 0) as *mut nc_abi::StateSlot
    }
    /// The slot viewed through the profile-1 (ACCOUNT) fields.
    // @spec NC-CORE-RT-032
    pub fn account(self) -> AccountRef<'a> {
        AccountRef { slot: self }
    }
    fn read_u64(&self, off: usize) -> u64 {
        let p = self.table.byte_ptr(self.domain_id, off) as *const u64;
        // SAFETY: `off` is a multiple of 8 below 64 within a 64-byte-aligned slot, so `p` is
        // aligned and in bounds; the caller's operator owns these bytes, so no other thread
        // writes them concurrently.
        u64::from_le(unsafe { p.read() })
    }
    fn write_u64(&self, off: usize, v: u64) {
        debug_assert!(
            self.owned >> off & 0xFF == 0xFF,
            "write of slot bytes {off}..{} outside the operator's owned mask {:#018x}",
            off + 8,
            self.owned
        );
        let p = self.table.byte_ptr(self.domain_id, off) as *mut u64;
        // SAFETY: as in `read_u64`; a raw-pointer store, never through `&mut StateSlot`.
        unsafe { p.write(v.to_le()) }
    }
    fn read_u8(&self, off: usize) -> u8 {
        // SAFETY: in-bounds byte owned by the calling operator.
        unsafe { self.table.byte_ptr(self.domain_id, off).read() }
    }
    fn write_u8(&self, off: usize, v: u8) {
        debug_assert!(
            self.owned >> off & 1 == 1,
            "write of slot byte {off} outside the operator's owned mask {:#018x}",
            self.owned
        );
        // SAFETY: in-bounds byte owned by the calling operator; a raw-pointer store.
        unsafe { self.table.byte_ptr(self.domain_id, off).write(v) }
    }

    /// The mask of slot bytes this ref may read and write (bit `b`: byte `b`).
    // @spec NC-CORE-RT-034
    pub fn owned(self) -> u64 {
        self.owned
    }

    /// Checks that the `N`-byte field at `offset` lies in the slot (every build) and, in debug
    /// builds, in the owned mask; `what` names the access for the panic message.
    // @spec NC-CORE-RT-037, NC-CORE-RT-038
    fn field_mask<const N: usize>(&self, offset: usize, what: &str) -> u64 {
        match offset.checked_add(N) {
            Some(end) if end <= 64 => {}
            _ => panic!("slot field of {N} bytes at offset {offset} ends past slot byte 63"),
        }
        let mask = (u64::MAX >> (64 - N)) << offset;
        debug_assert!(
            self.owned & mask == mask,
            "{what} of slot bytes {offset}..{} outside the owned mask {:#018x}",
            offset + N,
            self.owned
        );
        mask
    }

    /// Reads `N` bytes at `offset` through a raw pointer.
    fn read_field<const N: usize>(&self, offset: usize) -> [u8; N] {
        self.field_mask::<N>(offset, "read");
        let mut out = [0u8; N];
        // SAFETY: `field_mask` checked `offset + N <= 64`, so the bytes lie in this slot; the
        // operator owns them (the read rule), so no other thread writes them now.
        unsafe { std::ptr::copy_nonoverlapping(self.table.byte_ptr(self.domain_id, offset), out.as_mut_ptr(), N) };
        out
    }

    /// Writes `N` bytes at `offset` through a raw pointer, never through `&mut StateSlot`.
    fn write_field<const N: usize>(&self, offset: usize, bytes: [u8; N]) {
        self.field_mask::<N>(offset, "write");
        // SAFETY: as in `read_field`: in-bounds bytes of this slot that only this operator writes.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.table.byte_ptr(self.domain_id, offset), N) };
    }

    /// The slot copied into a `Pod` view of exactly 64 bytes (a different size does not
    /// compile): owned bytes from the slot, every other byte zero, so no unowned byte is read.
    // @spec NC-CORE-RT-035
    pub fn load<T: bytemuck::Pod>(self) -> T {
        const { assert!(std::mem::size_of::<T>() == 64, "a slot view must be exactly 64 bytes") };
        let mut bytes = [0u8; 64];
        let base = self.table.byte_ptr(self.domain_id, 0);
        for (i, b) in bytes.iter_mut().enumerate() {
            if self.owned >> i & 1 == 1 {
                // SAFETY: byte `i < 64` of this slot, owned by this ref, so no other thread writes it.
                *b = unsafe { base.add(i).read() };
            }
        }
        bytemuck::pod_read_unaligned(&bytes)
    }

    /// Writes the owned bytes of `view` (a `Pod` type of exactly 64 bytes) into the slot and no
    /// other byte; debug builds panic when a byte of `view` outside the owned mask is non-zero.
    // @spec NC-CORE-RT-039
    pub fn store<T: bytemuck::Pod>(self, view: &T) {
        const { assert!(std::mem::size_of::<T>() == 64, "a slot view must be exactly 64 bytes") };
        let bytes = bytemuck::bytes_of(view);
        let base = self.table.byte_ptr(self.domain_id, 0);
        for (i, &b) in bytes.iter().enumerate() {
            if self.owned >> i & 1 == 1 {
                // SAFETY: byte `i < 64` of this slot, owned by this ref; a raw-pointer store.
                unsafe { base.add(i).write(b) };
            } else {
                debug_assert!(b == 0, "store of slot byte {i} outside the owned mask {:#018x}", self.owned);
            }
        }
    }

    /// `load`, then `f` on the view, then `store`; returns what `f` returns.
    // @spec NC-CORE-RT-046
    pub fn update<T: bytemuck::Pod, R>(self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut view: T = self.load();
        let r = f(&mut view);
        self.store(&view);
        r
    }
}

/// Typed little-endian field accessors for any slot profile (runtime-design §6.1).
macro_rules! slot_accessors {
    ($($get:ident, $set:ident, $t:ty;)*) => {
        impl<'a> SlotRef<'a> {
            $(
                #[doc = concat!("The little-endian `", stringify!($t), "` that starts at slot byte `offset` (any alignment). Panics if it would end past byte 63; debug builds also panic when a byte lies outside the owned mask.")]
                // @spec NC-CORE-RT-034
                pub fn $get(self, offset: usize) -> $t {
                    <$t>::from_le_bytes(self.read_field(offset))
                }
                #[doc = concat!("Writes `v` as a little-endian `", stringify!($t), "` at slot byte `offset` (any alignment), through a raw pointer. Panics if it would end past byte 63; debug builds also panic when a byte lies outside the owned mask.")]
                // @spec NC-CORE-RT-034
                pub fn $set(self, offset: usize, v: $t) {
                    self.write_field(offset, v.to_le_bytes())
                }
            )*
        }
    };
}

slot_accessors! {
    get_u8, set_u8, u8;
    get_i8, set_i8, i8;
    get_u16, set_u16, u16;
    get_i16, set_i16, i16;
    get_u32, set_u32, u32;
    get_i32, set_i32, i32;
    get_u64, set_u64, u64;
    get_i64, set_i64, i64;
}

/// Profile 1 field accessors.
#[derive(Clone, Copy)]
pub struct AccountRef<'a> {
    slot: SlotRef<'a>,
}

/// Byte offsets of the profile-1 fields, taken from the `nc-abi` struct whose layout is
/// compile-time asserted against the copybook (`fields.txt` rows `SSA-*`).
mod account_off {
    use core::mem::offset_of;
    use nc_abi::AccountState;
    pub const TOTAL_SPEND_CENTS: usize = offset_of!(AccountState, total_spend_cents);
    pub const TX_COUNT: usize = offset_of!(AccountState, tx_count);
    pub const LAST_TIMESTAMP_NS: usize = offset_of!(AccountState, last_timestamp_ns);
    pub const LAST_GEO_HASH: usize = offset_of!(AccountState, last_geo_hash);
    pub const RISK_FLAGS: usize = offset_of!(AccountState, risk_flags);
}

impl<'a> AccountRef<'a> {
    /// Reads `total_spend_cents` (slot offset 0).
    pub fn total_spend_cents(&self) -> i64 {
        self.slot.read_u64(account_off::TOTAL_SPEND_CENTS) as i64
    }
    /// Writes `total_spend_cents`; debug builds assert the bytes are owned.
    pub fn set_total_spend_cents(&self, v: i64) {
        self.slot.write_u64(account_off::TOTAL_SPEND_CENTS, v as u64)
    }
    /// Reads `tx_count` (slot offset 8).
    pub fn tx_count(&self) -> u64 {
        self.slot.read_u64(account_off::TX_COUNT)
    }
    /// Writes `tx_count`; debug builds assert the bytes are owned.
    pub fn set_tx_count(&self, v: u64) {
        self.slot.write_u64(account_off::TX_COUNT, v)
    }
    /// Reads `last_timestamp_ns` (slot offset 16; 0 = never seen).
    pub fn last_timestamp_ns(&self) -> u64 {
        self.slot.read_u64(account_off::LAST_TIMESTAMP_NS)
    }
    /// Writes `last_timestamp_ns`; debug builds assert the bytes are owned.
    pub fn set_last_timestamp_ns(&self, v: u64) {
        self.slot.write_u64(account_off::LAST_TIMESTAMP_NS, v)
    }
    /// Reads `last_geo_hash` (slot offset 24).
    pub fn last_geo_hash(&self) -> u64 {
        self.slot.read_u64(account_off::LAST_GEO_HASH)
    }
    /// Writes `last_geo_hash`; debug builds assert the bytes are owned.
    pub fn set_last_geo_hash(&self, v: u64) {
        self.slot.write_u64(account_off::LAST_GEO_HASH, v)
    }
    /// Reads risk flag `rule` (0 spend, 1 velocity, 2 geo); panics when `rule >= 3`.
    pub fn risk_flag(&self, rule: usize) -> u8 {
        assert!(rule < 3, "risk rule {rule}");
        self.slot.read_u8(account_off::RISK_FLAGS + rule)
    }
    /// Writes risk flag `rule`; panics when `rule >= 3`, and debug builds assert the byte is owned.
    pub fn set_risk_flag(&self, rule: usize, v: u8) {
        assert!(rule < 3, "risk rule {rule}");
        self.slot.write_u8(account_off::RISK_FLAGS + rule, v)
    }
}

/// An operator of the chain: a pure function of a record, its slot and its owned bytes (abi-design §9).
pub trait Operator: Send + 'static {
    /// The operator's declaration.
    fn info(&self) -> OpInfo;
    /// Applies the operator to one record and its slot and returns the verdict.
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict;
    /// In-order loop over `recs` (`n >= 1`): when `ctx.op_index > 0`, records whose
    /// incoming verdict is not `PASS` are skipped and keep their verdict; stops at the
    /// first `REJECT` or protocol failure and returns `m` (`1..=n`) including it.
    // @spec NC-CORE-ABI-055
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        let n = recs.len();
        let owned = self.info().owned_slot_bytes;
        for i in 0..n {
            if ctx.op_index > 0 && verdicts[i] != PASS {
                continue;
            }
            set_current_record(i);
            let slot = state.slot(recs[i].domain_id).with_owned(owned);
            let v = self.apply(ctx, &mut recs[i], slot);
            verdicts[i] = v;
            if v == REJECT || violation_of(ctx, v).is_some() {
                return i + 1;
            }
        }
        n
    }
}

/// A tick handler (runtime-design §4 TICK): called once per valid TICK, on the terminal stage,
/// after every earlier record has passed every operator and before any later record enters one.
/// It may read and write any slot byte. Its writes must be a function only of the TICK's
/// `sequence_id` and `timestamp_ns`, the table's bytes at the call and the bytes of snapshots of the
/// table it took itself in earlier calls (NC-CORE-RT-083): it may keep scratch memory it rebuilds
/// from the table on every call, copy the table, and `load` a snapshot back, but no clock, I/O,
/// floating point or state carried between calls otherwise.
pub trait TickHandler: Send + 'static {
    /// Handles one TICK: `tick_id` is the TICK record's `sequence_id`, `timestamp_ns` its timestamp.
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable);
}

impl<F> TickHandler for F
where
    F: FnMut(u64, u64, &StateTable) + Send + 'static,
{
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        self(tick_id, timestamp_ns, state)
    }
}

/// A tick handler that writes the table through a [`MarkingTable`] (runtime-design §4 TICK, *Two
/// kinds of handler*). It is called as a [`TickHandler`] is and owes the same determinism.
pub trait MarkingTickHandler: Send + 'static {
    /// Handles one TICK: `tick_id` is the TICK record's `sequence_id`, `timestamp_ns` its timestamp.
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, table: &MarkingTable<'_>);
}

// @spec NC-CORE-RT-098
impl<F> MarkingTickHandler for F
where
    F: FnMut(u64, u64, &MarkingTable<'_>) + Send + 'static,
{
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, table: &MarkingTable<'_>) {
        self(tick_id, timestamp_ns, table)
    }
}

/// The state table as a [`MarkingTickHandler`] sees it: every way to a writable slot marks the
/// slot's page before it returns, and nothing leads to the [`StateTable`] behind it.
///
/// A pointer from [`SlotRef::as_ptr`] is good for that slot alone and until `on_tick` returns; a
/// write through it to any other slot is unmarked and missing from the savepoint.
// @spec NC-CORE-RT-087, NC-CORE-RT-093, NC-CORE-RT-099
pub struct MarkingTable<'a> {
    table: &'a StateTable,
    /// A `RefCell` also keeps the view on one thread.
    pages: RefCell<&'a mut DirtyBitmap>,
}

impl<'a> MarkingTable<'a> {
    /// A view of `table` whose marks go to `pages`. Panics when `pages` was made for another page
    /// count than the table's.
    // @spec NC-CORE-RT-094
    pub fn new(table: &'a StateTable, pages: &'a mut DirtyBitmap) -> MarkingTable<'a> {
        let (want, got) = (page_count(table.slot_count()), pages.page_count());
        assert!(want == got, "a bitmap of {got} pages for a table of {want}");
        MarkingTable { table, pages: RefCell::new(pages) }
    }
    /// The number of logical slots.
    // @spec NC-CORE-RT-091, NC-CORE-RT-097
    pub fn slot_count(&self) -> u64 {
        self.table.slot_count()
    }
    /// Copies out one slot's 64 bytes and marks nothing. Panics when `domain_id` is not below
    /// `slot_count`.
    // @spec NC-CORE-RT-091, NC-CORE-RT-092, NC-CORE-RT-097
    pub fn read_slot(&self, domain_id: u32) -> [u8; 64] {
        self.table.read_slot(domain_id)
    }
    /// The slot, for writing, every byte owned; marks its page whether or not a byte then changes.
    /// Panics when `domain_id` is not below `slot_count`.
    // @spec NC-CORE-RT-088, NC-CORE-RT-092, NC-CORE-RT-097
    pub fn slot(&self, domain_id: u32) -> SlotRef<'_> {
        // The range check comes first: an id past the table can lie on its last page.
        let slot = self.table.slot(domain_id);
        self.pages.borrow_mut().mark(domain_id);
        slot
    }
    /// Writes one slot's 64 bytes and marks its page. Panics when `domain_id` is not below
    /// `slot_count`.
    // @spec NC-CORE-RT-089, NC-CORE-RT-092
    pub fn write_slot(&self, domain_id: u32, bytes: &[u8; 64]) {
        self.slot(domain_id);
        self.table.write_slot(domain_id, bytes)
    }
    /// Replaces the whole table, as [`StateTable::load`] does, and marks every page. Panics, with
    /// the table unchanged, when `slots` is not `slot_count * 64` bytes.
    // @spec NC-CORE-RT-090, NC-CORE-RT-100
    pub fn load(&self, slots: &[u8]) {
        self.table.load(slots);
        self.pages.borrow_mut().set_all();
    }
}

/// What must not build in a marking handler, each beside the same function that does.
///
/// ```
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { table.write_slot(0, &[0; 64]) }
/// ```
/// ```compile_fail
/// # use nc_core::{pipeline::MarkingTable, state::StateTable};
/// fn f(table: &MarkingTable<'_>) { StateTable::write_slot(table, 0, &[0; 64]) }
/// ```
/// ```compile_fail
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { table.as_bytes(); }
/// ```
/// ```compile_fail
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { table.mark_all_dirty() }
/// ```
/// ```
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { let _ = (table.slot(0).get_u64(0), table.slot(0).account().tx_count()); }
/// ```
/// ```compile_fail
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { let _: &nc_core::state::StateTable = &table.slot(0); }
/// ```
/// ```compile_fail
/// # use nc_core::pipeline::MarkingTable;
/// fn f(table: &MarkingTable<'_>) { let _: &nc_core::state::StateTable = &table.slot(0).account(); }
/// ```
///
/// A view stays on the thread that made it; a slot taken from it need not.
///
/// ```
/// # use nc_core::pipeline::SlotRef;
/// fn send(_: impl Send) {}
/// fn f(slot: SlotRef<'_>) { send(slot) }
/// ```
/// ```compile_fail
/// # use nc_core::pipeline::MarkingTable;
/// fn send(_: impl Send) {}
/// fn f(table: &MarkingTable<'_>) { send(table) }
/// ```
// @spec NC-CORE-RT-093, NC-CORE-RT-099
#[cfg(doctest)]
pub struct MarkingTableProbes;

/// The tick handler of a pipeline, of either kind.
enum Tick {
    /// A `TickHandler`: the whole table is dirty after each call.
    Whole(Box<dyn TickHandler>),
    /// A `MarkingTickHandler`: its view marks the pages.
    Marking(Box<dyn MarkingTickHandler>),
}

/// A source of ingress records, with an optional sidecar: an append-only file the source writes
/// while it produces records (such as an ingress adapter's coat-check slab), cut back with the
/// sinks at a restore (runtime-design §5). A source without a sidecar keeps the two defaulted
/// methods.
// @spec NC-CORE-RT-069
pub trait Source: Send {
    /// Fills the front of `buf` with the next records and returns how many; `0` when none are left.
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError>;
    /// Makes the next `pull` start at the absolute record `record_index`.
    fn seek(&mut self, record_index: u64) -> Result<(), NcError>;
    /// The total number of complete records, when known.
    fn len_records(&self) -> Option<u64>;
    /// The byte length of the source's sidecar covering every record `pull` has returned so far.
    /// Stage 0 calls it once per valid CHECKPOINT, before its next `pull`, and the committer writes
    /// the value into that barrier's savepoint header (`slab_write_offset`). A source that
    /// overrides it returns no record after a CHECKPOINT within the same `pull`
    /// (NC-CORE-RT-074), so the value covers exactly the records up to the barrier. The default,
    /// for a source without a sidecar, returns 0.
    fn sidecar_offset(&self) -> u64 {
        0
    }
    /// Cuts the source's sidecar back to `committed` bytes: called once by restore, after the
    /// egress and DLQ sinks are truncated and before the first `pull` of the run, with the
    /// selected savepoint's `slab_write_offset` (0 on a fresh start). An error fails the run with
    /// it before any record is processed. The default does nothing.
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        let _ = committed;
        Ok(())
    }
}

/// A destination for egress or DLQ records.
pub trait Sink: Send {
    /// Appends `recs`.
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError>;
    /// Makes the pushed records durable and returns the sink's record count.
    fn sync(&mut self) -> Result<u64, NcError>;
    /// Cuts the sink to its first `record_count` records.
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError>;
    /// The number of records the sink holds.
    fn len_records(&self) -> Result<u64, NcError>;
}

/// Why a run stopped (runtime-design §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// Clean end of the input, with no `END_OF_STREAM` record.
    EndOfInput,
    /// A valid `END_OF_STREAM` record was reached.
    EndOfStream,
    /// The configured `stop_at_epoch` was reached; carries the committed epoch.
    StopAtEpoch(u64),
    /// The run failed.
    Error,
}

/// Counters of one run (this run only) and why it stopped.
#[derive(Clone, Debug)]
pub struct RunReport {
    /// Records consumed in this run, control records included.
    pub records_in: u64,
    /// Records written to egress.
    pub records_out: u64,
    /// Records written to the DLQ.
    pub records_dlq: u64,
    /// Records that ended the chain with `DROP`.
    pub records_dropped: u64,
    /// Control records consumed (TICK, CHECKPOINT, END_OF_STREAM).
    pub records_control: u64,
    /// Savepoint commits made in this run.
    pub epochs_committed: u64,
    /// The last epoch committed in this run, else the restored epoch (0 for a fresh start).
    pub last_epoch: u64,
    /// Why the run stopped.
    pub stop: StopReason,
}

/// Validated pipeline configuration.
pub(crate) struct Config {
    pub slot_count: u64,
    pub layout_id: u8,
    pub profile_id: u16,
    pub partition: Vec<usize>,
    pub batch_size: usize,
    pub ring_capacity: usize,
    pub stop_at_epoch: Option<u64>,
    pub verify_ownership: bool,
    pub savepoint: PathBuf,
}

/// Opens the pipeline's A/B store over the storage chosen at build time.
pub(crate) type OpenStore = Box<dyn FnOnce(&Path, &Expect, &StateTable) -> Result<(Box<dyn Committer>, Option<Restored>), NcError> + Send>;

/// The store over `FsStorage`, used when `PipelineBuilder::storage` is not called.
// @spec NC-CORE-RT-081
fn fs_store() -> OpenStore {
    open_store(FsStorage)
}

/// The store over `storage`.
fn open_store<S: Storage + Send + 'static>(storage: S) -> OpenStore {
    Box::new(move |base: &Path, expect: &Expect, state: &StateTable| {
        Store::open_with(storage, base, expect, state).map(|(store, r)| (Box::new(store) as Box<dyn Committer>, r))
    })
}

/// A validated pipeline, ready to `run`; made by `Pipeline::builder().build()`.
pub struct Pipeline {
    cfg: Config,
    store: OpenStore,
    source: Box<dyn Source>,
    sink: Box<dyn Sink>,
    dlq: Box<dyn Sink>,
    ops: Vec<Box<dyn Operator>>,
    infos: Vec<OpInfo>,
    tick: Option<Tick>,
}

impl Pipeline {
    /// A builder with the defaults documented on each `PipelineBuilder` method.
    pub fn builder() -> PipelineBuilder {
        PipelineBuilder::default()
    }
    /// Restores from the savepoint pair when present, then processes the source until a stop condition; returns the run's report, or the first error (which carries a report once the pipeline had started).
    // @spec NC-CORE-RT-010, NC-CORE-RT-020, NC-CORE-RT-022, NC-CORE-RT-023, NC-CORE-RT-025, NC-CORE-RT-026, NC-CORE-RT-027, NC-CORE-RT-070, NC-CORE-RT-082
    pub fn run(self) -> Result<RunReport, NcError> {
        exec::run(self.cfg, self.store, self.source, self.sink, self.dlq, self.ops, self.infos, self.tick)
    }
}

/// Collects pipeline configuration; `build()` validates it.
pub struct PipelineBuilder {
    source: Option<Box<dyn Source>>,
    sink: Option<Box<dyn Sink>>,
    dlq: Option<Box<dyn Sink>>,
    savepoint: Option<PathBuf>,
    store: Option<OpenStore>,
    ops: Vec<Box<dyn Operator>>,
    partition: Option<Vec<usize>>,
    profile_id: Option<u16>,
    layout_id: Option<u8>,
    slot_count: Option<u64>,
    batch_size: usize,
    ring_capacity: usize,
    stop_at_epoch: Option<u64>,
    verify_ownership: bool,
    tick: Option<Box<dyn TickHandler>>,
    marking_tick: Option<Box<dyn MarkingTickHandler>>,
}

impl Default for PipelineBuilder {
    fn default() -> Self {
        PipelineBuilder {
            source: None,
            sink: None,
            dlq: None,
            savepoint: None,
            store: None,
            ops: Vec::new(),
            partition: None,
            profile_id: None,
            layout_id: None,
            slot_count: None,
            batch_size: 4096,
            ring_capacity: 1024,
            stop_at_epoch: None,
            verify_ownership: false,
            tick: None,
            marking_tick: None,
        }
    }
}

fn usage(detail: impl Into<String>) -> NcError {
    NcError::new("NC-E-USAGE", detail)
}

impl PipelineBuilder {
    /// Sets the ingress source. Required: `build()` reports `NC-E-USAGE` when missing.
    pub fn source(mut self, s: impl Source + 'static) -> Self {
        self.source = Some(Box::new(s));
        self
    }
    /// Sets the egress sink. Required: `build()` reports `NC-E-USAGE` when missing.
    pub fn sink(mut self, s: impl Sink + 'static) -> Self {
        self.sink = Some(Box::new(s));
        self
    }
    /// Sets the DLQ sink. Required: `build()` reports `NC-E-USAGE` when missing.
    pub fn dlq(mut self, s: impl Sink + 'static) -> Self {
        self.dlq = Some(Box::new(s));
        self
    }
    /// Sets the savepoint base path `B` (files `B.a` and `B.b`). Required: `build()` reports `NC-E-USAGE` when missing.
    pub fn savepoint(mut self, base: impl AsRef<Path>) -> Self {
        self.savepoint = Some(base.as_ref().to_path_buf());
        self
    }
    /// Sets the operator chain, in order. Default empty, which `build()` reports as `NC-E-USAGE`; a chain longer than 16 is `NC-E-OWNERSHIP-OVERLAP`.
    pub fn operators(mut self, ops: Vec<Box<dyn Operator>>) -> Self {
        self.ops = ops;
        self
    }
    /// Splits the chain into stages of `sizes` operators each. Default: one stage holding the whole chain; `build()` reports `NC-E-PARTITION` unless every size is at least 1 and they sum to the chain length.
    pub fn partition(mut self, sizes: &[usize]) -> Self {
        self.partition = Some(sizes.to_vec());
        self
    }
    /// Sets the state profile id. Required: `build()` reports `NC-E-USAGE` when missing, and `NC-E-PROFILE-MISMATCH` when an operator declares another profile.
    pub fn profile(mut self, profile_id: u16) -> Self {
        self.profile_id = Some(profile_id);
        self
    }
    /// Sets the record layout id. Required: `build()` reports `NC-E-USAGE` when missing, and `NC-E-PROFILE-MISMATCH` when an operator declares another layout.
    pub fn layout(mut self, layout_id: u8) -> Self {
        self.layout_id = Some(layout_id);
        self
    }
    /// Sets the number of state slots. Required; `build()` reports `NC-E-USAGE` unless it is in `1..=2^32`.
    pub fn slot_count(mut self, n: u64) -> Self {
        self.slot_count = Some(n);
        self
    }
    /// Sets the batch size. Default 4096; `build()` reports `NC-E-USAGE` unless it is in `1..=2^20`.
    pub fn batch_size(mut self, n: usize) -> Self {
        self.batch_size = n;
        self
    }
    /// Sets the capacity of each stage ring. Default 1024; `build()` reports `NC-E-USAGE` unless it is a power of two in `1..=2^20`.
    pub fn ring_capacity(mut self, n: usize) -> Self {
        self.ring_capacity = n;
        self
    }
    /// Stops after the first committed epoch `>= epoch`. Default none; `build()` reports `NC-E-USAGE` for 0, and `run` for a value not after the restored epoch.
    pub fn stop_at_epoch(mut self, epoch: u64) -> Self {
        self.stop_at_epoch = Some(epoch);
        self
    }
    /// Turns on the ownership debug assertion (operators then run on one record at a time). Default off.
    pub fn verify_ownership(mut self, on: bool) -> Self {
        self.verify_ownership = on;
        self
    }
    /// Sets the `Storage` through which the pipeline's A/B store performs every savepoint file
    /// operation of the run, restore and commits alike. Default `FsStorage`. The source, the
    /// sinks and their files are not affected.
    // @spec NC-CORE-RT-080
    pub fn storage<S>(mut self, s: S) -> Self
    where
        S: Storage + Send + 'static,
    {
        self.store = Some(open_store(s));
        self
    }
    /// Registers the tick handler: every valid TICK then drains the stages and calls it, and the
    /// next commit to each savepoint file writes the whole table. The last call wins.
    // @spec NC-CORE-RT-101, NC-CORE-RT-102
    pub fn tick_handler(mut self, h: impl TickHandler) -> Self {
        self.tick = Some(Box::new(h));
        self
    }
    /// Registers a tick handler that marks the pages it takes for writing, so that a commit writes
    /// those and the records' pages. The last call wins; `build` refuses a builder that was also
    /// given a [`TickHandler`].
    // @spec NC-CORE-RT-102
    pub fn marking_tick_handler(mut self, h: impl MarkingTickHandler) -> Self {
        self.marking_tick = Some(Box::new(h));
        self
    }
    /// Usage checks (64), the last of them the layout and profile id ranges, then build-time
    /// configuration checks (78) in the order partition, ABI, profile/layout, ownership.
    // @spec NC-CORE-RT-001, NC-CORE-RT-003, NC-CORE-RT-004, NC-CORE-RT-005, NC-CORE-RT-095, NC-CORE-ABI-051, NC-CORE-ABI-052
    pub fn build(self) -> Result<Pipeline, NcError> {
        let slot_count = self.slot_count.ok_or_else(|| usage("slot_count is required"))?;
        if slot_count == 0 || slot_count > 1u64 << 32 {
            return Err(usage(format!("slot_count {slot_count} is outside 1..=2^32")));
        }
        if self.batch_size == 0 || self.batch_size > 1 << 20 {
            return Err(usage(format!("batch_size {} is outside 1..=2^20", self.batch_size)));
        }
        if !self.ring_capacity.is_power_of_two() || self.ring_capacity > 1 << 20 {
            return Err(usage(format!("ring_capacity {} is not a power of two in 1..=2^20", self.ring_capacity)));
        }
        if self.stop_at_epoch == Some(0) {
            return Err(usage("stop_at_epoch must be > 0"));
        }
        let layout_id = self.layout_id.ok_or_else(|| usage("layout is required"))?;
        let profile_id = self.profile_id.ok_or_else(|| usage("profile is required"))?;
        let source = self.source.ok_or_else(|| usage("source is required"))?;
        let sink = self.sink.ok_or_else(|| usage("egress sink is required"))?;
        let dlq = self.dlq.ok_or_else(|| usage("DLQ sink is required"))?;
        let savepoint = self.savepoint.ok_or_else(|| usage("savepoint base is required"))?;
        if self.ops.is_empty() {
            return Err(usage("the operator chain is empty"));
        }
        let tick = match (self.tick, self.marking_tick) {
            (Some(_), Some(_)) => return Err(usage("tick_handler and marking_tick_handler are both set; a pipeline has one tick handler")),
            (Some(h), None) => Some(Tick::Whole(h)),
            (None, Some(h)) => Some(Tick::Marking(h)),
            (None, None) => None,
        };
        // A catalogue data layout or an application layout, a catalogue or an application profile
        // (abi-design §7.1, §8.1); anything else would dead-letter every record or name nothing.
        let catalogue_layout = (nc_abi::layout::FRAUD_AUTH..=nc_abi::layout::CLEARING_SETTLE).contains(&layout_id);
        if !catalogue_layout && !nc_abi::layout::is_application(layout_id) {
            return Err(usage(format!("layout {layout_id} is neither a catalogue data layout (1..=5) nor an application layout (128..=255)")));
        }
        let catalogue_profile = (nc_abi::profile::ACCOUNT..=nc_abi::profile::TUBULIN_DIMER).contains(&profile_id);
        if !catalogue_profile && !nc_abi::profile::is_application(profile_id) {
            return Err(usage(format!("profile {profile_id} is neither a catalogue profile (1..=4) nor an application profile (32768..=65535)")));
        }
        let n = self.ops.len();
        let partition = self.partition.unwrap_or_else(|| vec![n]);
        // Overflow-free: every entry in 1..=n and a checked sum equal to n (runtime-design §3).
        let sum = partition.iter().try_fold(0usize, |acc, &x| acc.checked_add(x));
        if partition.iter().any(|&x| x == 0 || x > n) || sum != Some(n) {
            return Err(NcError::new("NC-E-PARTITION", format!("partition {partition:?} does not split a chain of {n} operators")));
        }
        let infos: Vec<OpInfo> = self.ops.iter().map(|o| o.info()).collect();
        for (k, i) in infos.iter().enumerate() {
            if i.abi_version != nc_abi::NC_ABI_VERSION {
                return Err(NcError::new("NC-E-ABI-MISMATCH", format!("operator {k} ({}) reports ABI version {}", i.name, i.abi_version)));
            }
        }
        for (k, i) in infos.iter().enumerate() {
            if i.layout_id != layout_id || i.profile_id != profile_id {
                return Err(NcError::new(
                    "NC-E-PROFILE-MISMATCH",
                    format!("operator {k} ({}) declares layout {} profile {}; pipeline is layout {layout_id} profile {profile_id}", i.name, i.layout_id, i.profile_id),
                ));
            }
        }
        let overlap = |d: String| Err(NcError::new("NC-E-OWNERSHIP-OVERLAP", d));
        if n > 16 {
            return overlap(format!("chain of {n} operators exceeds the 16 op_scratch bytes"));
        }
        for (k, a) in infos.iter().enumerate() {
            if a.owned_scratch_bytes & !(1u32 << k) != 0 {
                return overlap(format!("operator {k} ({}) claims scratch bytes {:#x}, only byte {k} is allowed", a.name, a.owned_scratch_bytes));
            }
            for (j, b) in infos.iter().enumerate().skip(k + 1) {
                if a.owned_slot_bytes & b.owned_slot_bytes != 0 {
                    return overlap(format!("operators {k} and {j} both own slot bytes {:#x}", a.owned_slot_bytes & b.owned_slot_bytes));
                }
            }
        }
        Ok(Pipeline {
            store: self.store.unwrap_or_else(fs_store),
            cfg: Config {
                slot_count,
                layout_id,
                profile_id,
                partition,
                batch_size: self.batch_size,
                ring_capacity: self.ring_capacity,
                stop_at_epoch: self.stop_at_epoch,
                verify_ownership: self.verify_ownership,
                savepoint,
            },
            source,
            sink,
            dlq,
            ops: self.ops,
            infos,
            tick,
        })
    }
}
