//! nanocrick ABI v1: Rust binding of `libraries/abi/copybooks/NC*.cpy` and
//! `libraries/abi/nanocrick_abi.h`. Layouts are little-endian and fixed-width.
#![no_std]

pub use bytemuck;
use bytemuck::{Pod, Zeroable};

pub const NC_ABI_VERSION: u32 = 1;
pub const NC_SAVEPOINT_LAYOUT_VERSION: u16 = 1;
pub const NC_WIRE_RECORD_SIZE: usize = 128;
pub const NC_STATE_SLOT_SIZE: usize = 64;
pub const NC_SAVEPOINT_HEADER_SIZE: usize = 128;
pub const NC_SAVEPOINT_HEADER_PAGE: usize = 4096;
pub const NC_SAVEPOINT_CHUNK_SIZE: usize = 65536;
pub const NC_SAVEPOINT_HASH_SIZE: usize = 32;
pub const NC_SAVEPOINT_MAGIC: [u8; 8] = *b"NCRKSVPT";
pub const NC_RING_MAGIC: [u8; 8] = *b"NCRKRING";
pub const NC_MERKLE_LEAF_PREFIX: u8 = 0x00;
pub const NC_MERKLE_NODE_PREFIX: u8 = 0x01;
pub const NC_RECFLAG_CRC_PRESENT: u8 = 0x01;

/// `dlq_op_index` of records dead-lettered by host validation.
pub const NC_DLQ_OP_HOST: u8 = 0xFF;

pub mod status {
    pub const INVALID: u8 = 0x00;
    pub const NORMAL: u8 = 0x01;
    pub const ALERT: u8 = 0x02;
    pub const POISON: u8 = 0xEE;
    pub const TICK: u8 = 0xFC;
    pub const END_OF_STREAM: u8 = 0xFE;
    pub const CHECKPOINT: u8 = 0xFF;
}

pub mod layout {
    pub const CONTROL: u8 = 0;
    pub const FRAUD_AUTH: u8 = 1;
    pub const LOB_ORDER: u8 = 2;
    pub const ECS_COMMAND: u8 = 3;
    pub const CLEARING_AUTH: u8 = 4;
    pub const CLEARING_SETTLE: u8 = 5;
}

pub mod profile {
    pub const NONE: u16 = 0;
    pub const ACCOUNT: u16 = 1;
    pub const ENTITY: u16 = 2;
    pub const ACCOUNT_WINDOWED: u16 = 3;
    pub const TUBULIN_DIMER: u16 = 4;
}

pub mod dlq {
    pub const NONE: u16 = 0;
    pub const POISON_MARKED: u16 = 1;
    pub const UNKNOWN_STATUS: u16 = 2;
    pub const UNEXPECTED_STATUS: u16 = 3;
    pub const CRC_MISMATCH: u16 = 4;
    pub const RESERVED_NONZERO: u16 = 5;
    pub const UNKNOWN_LAYOUT: u16 = 6;
    pub const LAYOUT_MISMATCH: u16 = 7;
    pub const DOMAIN_OUT_OF_RANGE: u16 = 8;
    pub const BARRIER_REGRESSION: u16 = 9;
    pub const MALFORMED_CONTROL: u16 = 10;
    pub const OPERATOR_REJECT: u16 = 11;
    pub const OPERATOR_TRAP: u16 = 12;
    pub const OPERATOR_PROTOCOL: u16 = 13;
    /// `[D]` sparse external keys: the key directory has no free entry (NC-LIB-STATE-041).
    pub const KEYDIR_FULL: u16 = 14;
}

/// NCWIRE.cpy — 128 bytes, two cache lines.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct WireRecord {
    pub sequence_id: u64,
    pub timestamp_ns: u64,
    pub domain_id: u32,
    pub category_code: u16,
    pub status_flag: u8,
    pub layout_id: u8,
    pub primary_value: i64,
    pub secondary_value: u64,
    pub record_crc32: u32,
    pub record_flags: u8,
    pub dlq_op_index: u8,
    pub dlq_reason: u16,
    pub op_scratch: [u8; 16],
    pub payload: [u8; 64],
}

/// NCWIRE.cpy WR-PAYLOAD-FRAUD — 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct FraudAuthPayload {
    pub merchant_id: u64,
    pub terminal_id: u32,
    pub currency_numeric: u16,
    pub entry_mode: u8,
    pub card_present: u8,
    pub _reserved: [u8; 48],
}

/// NCWIRE.cpy WR-PAYLOAD-LOB — 64 bytes (draft, NC-GYM-LOB).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct LobOrderPayload {
    pub order_id: u64,
    pub orig_order_id: u64,
    pub trader_id: u32,
    pub side: u8,
    pub time_in_force: u8,
    pub order_type: u8,
    pub _pad0: u8,
    pub exec_qty: u64,
    pub exec_price_ticks: i64,
    pub _reserved: [u8; 24],
}

/// NCWIRE.cpy WR-PAYLOAD-ECS — 64 bytes (NC-ZOO).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct EcsCommandPayload {
    pub target_tick: u64,
    pub player_id: u32,
    pub target_entity: u32,
    pub amount: i32,
    pub entity_type: u16,
    pub anim_state: u16,
    pub pos_z_um: i32,
    pub vel_z_mm_s: i32,
    pub _reserved: [u8; 32],
}

/// NCWIRE.cpy WR-PAYLOAD-CLEARING — 64 bytes (draft, NC-GYM-JOIN).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct ClearingPayload {
    pub auth_sequence_id: u64,
    pub window_id: u32,
    pub currency_numeric: u16,
    pub _reserved: [u8; 50],
}

/// NCSTATE.cpy SS-ACCOUNT — 64 bytes (profile 1).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AccountState {
    pub total_spend_cents: i64,
    pub tx_count: u64,
    pub last_timestamp_ns: u64,
    pub last_geo_hash: u64,
    pub risk_flags: [u8; 3],
    pub _reserved0: [u8; 5],
    pub _reserved: [u8; 24],
}

/// NCSTATE.cpy SS-ENTITY — 64 bytes (profile 2, NC-ZOO).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct EntityState {
    pub pos_x_um: i32,
    pub pos_y_um: i32,
    pub vel_x_mm_s: i32,
    pub vel_y_mm_s: i32,
    pub rotation_mrad: i32,
    pub health: i32,
    pub entity_type: u16,
    pub anim_state: u16,
    pub state_flags: u32,
    pub owner_player_id: u32,
    pub last_ability_tick: u32,
    pub pos_z_um: i32,
    pub vel_z_mm_s: i32,
    pub _reserved: [u8; 16],
}

/// NCSTATE.cpy SS-ACCOUNT-WINDOWED — 64 bytes (profile 3, draft).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AccountWindowedState {
    pub total_spend_cents: i64,
    pub tx_count: u64,
    pub last_timestamp_ns: u64,
    pub last_geo_hash: u64,
    pub risk_flags: [u8; 3],
    pub window_head: [u8; 2],
    pub _reserved0: [u8; 3],
    pub window_buckets: [u16; 12],
}

/// `window_head` is a `u16` at the unaligned bytes `35..36`, so the struct stores its two
/// little-endian bytes; these accessors read and write it as a `u16`.
// @spec NC-LIB-ABI-014
impl AccountWindowedState {
    pub fn window_head(&self) -> u16 {
        u16::from_le_bytes(self.window_head)
    }
    pub fn set_window_head(&mut self, v: u16) {
        self.window_head = v.to_le_bytes();
    }
}

/// NCSTATE.cpy SS-TUBULIN-DIMER — 64 bytes (profile 4, NC-GYM-QUGB dimer configuration).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct TubulinDimerState {
    pub disorder_seed: u64,
    pub frame_index: u32,
    pub site_present: [u8; 8],
    pub dimer_flags: u8,
    pub _reserved: [u8; 43],
}

/// NCSTATE.cpy NC-STATE-SLOT — 64 bytes; interpret with `bytemuck::cast`.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct StateSlot {
    pub bytes: [u8; 64],
}

/// NCSVPT.cpy NC-SAVEPOINT-HEADER — 128 bytes at savepoint file offset 0.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct SavepointHeader {
    pub magic: [u8; 8],
    pub layout_version: u16,
    pub header_size: u16,
    pub slot_size: u16,
    pub profile_id: u16,
    pub chunk_size: u32,
    pub chunk_count: u32,
    pub slot_count: u64,
    pub epoch_id: u64,
    pub ingress_record_offset: u64,
    pub egress_record_offset: u64,
    pub dlq_record_offset: u64,
    pub state_root: [u8; 32],
    pub barrier_timestamp_ns: u64,
    pub _reserved: [u8; 20],
    pub header_crc32: u32,
}

/// NCSVPT.cpy NC-SAVEPOINT-MERKLE-LEAF — 32 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct MerkleLeaf {
    pub chunk_hash: [u8; 32],
}

/// NCAUDIO.cpy — 32 bytes (NC-ZOO).
#[repr(C, align(32))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AudioEvent {
    pub tick_id: u64,
    pub pos_x_mm: i32,
    pub pos_y_mm: i32,
    pub sound_patch_id: u16,
    pub pitch_offset_cents: i16,
    pub gain_milli_db: i16,
    pub flags: u16,
    pub source_entity_id: u32,
    pub pos_z_mm: i32,
}

/// NCRING.cpy — 384 bytes; cross-process shared-memory rings only.
#[repr(C, align(128))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct RingHeader {
    pub magic: [u8; 8],
    pub layout_version: u16,
    pub record_size: u16,
    pub _reserved0: u32,
    pub capacity: u64,
    pub _reserved1: [u8; 104],
    pub producer_cursor: u64,
    pub _pad_producer: [u8; 120],
    pub consumer_cursor: u64,
    pub _pad_consumer: [u8; 120],
}

/// NCKEYDIR.cpy — 16 bytes (draft).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct KeydirEntry {
    pub external_key: u64,
    pub slot_index: u32,
    pub state: u32,
}

/// NCOPABI.cpy NC-OP-INFO — 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct OpInfoRaw {
    pub abi_version: u32,
    pub layout_id: u8,
    pub _pad0: u8,
    pub profile_id: u16,
    pub owned_slot_bytes: u64,
    pub algebra_flags: u32,
    pub owned_scratch_bytes: u32,
    pub name: [u8; 32],
    pub _reserved: [u8; 8],
}

/// NCOPABI.cpy NC-OP-CTX — 24 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct OpCtx {
    pub epoch_id: u64,
    pub op_index: u32,
    pub op_count: u32,
    pub abi_version: u32,
    pub _reserved: u32,
}

/// Byte-at-a-time table for CRC-32/ISO-HDLC, built at compile time.
const CRC_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc = CRC_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

/// CRC-32/ISO-HDLC (reflected polynomial 0xEDB88320, init and xorout 0xFFFFFFFF).
// @spec NC-LIB-ABI-012, NC-LIB-ABI-013
pub fn crc32_iso_hdlc(bytes: &[u8]) -> u32 {
    !crc32_update(0xFFFF_FFFF, bytes)
}

/// `record_crc32` of a record: CRC-32/ISO-HDLC over all 128 bytes with bytes 40..43 taken as zero.
// @spec NC-LIB-ABI-012
pub fn record_crc32(rec: &WireRecord) -> u32 {
    let b = bytemuck::bytes_of(rec);
    let crc = crc32_update(0xFFFF_FFFF, &b[..40]);
    let crc = crc32_update(crc, &[0u8; 4]);
    !crc32_update(crc, &b[44..])
}

/// One `fields.txt` row as dumped by a layout checker: (record, field, offset, size).
pub type LayoutRow = (&'static str, &'static str, usize, usize);

/// Size of the field a projection closure selects (no value of `T` is needed).
const fn field_size<T, F>(_f: fn(&T) -> &F) -> usize {
    core::mem::size_of::<F>()
}

/// A `fields.txt` row computed from this binding, with a compile-time assert that the
/// offset (and size) equal the copybook value (NC-LIB-ABI-010).
macro_rules! row {
    // Whole member: `T.f` (StateSlot profile rows use the profile struct: every
    // profile of the union starts at slot byte 0).
    ($rec:literal, $name:literal, $t:ty, $f:ident => $off:literal, $size:literal) => {{
        const O: usize = core::mem::offset_of!($t, $f);
        const S: usize = field_size(|r: &$t| &r.$f);
        const _: () = assert!(O == $off && S == $size);
        ($rec, $name, O, S)
    }};
    // One array element: `T.f[i]`.
    ($rec:literal, $name:literal, $t:ty, $f:ident [$i:literal] => $off:literal) => {{
        const O: usize = core::mem::offset_of!($t, $f) + $i;
        const _: () = assert!(O == $off);
        ($rec, $name, O, 1)
    }};
    // Byte sub-range `T.f+N:W` (REDEFINES of a packed pair).
    ($rec:literal, $name:literal, $t:ty, $f:ident + $n:literal : $w:literal => $off:literal) => {{
        const O: usize = core::mem::offset_of!($t, $f) + $n;
        const _: () = assert!(O == $off && $n + $w <= field_size(|r: &$t| &r.$f));
        ($rec, $name, O, $w)
    }};
    // Payload REDEFINES: `WireRecord.payload + offsetof(P, f)`.
    ($rec:literal, $name:literal, payload $p:ty, $f:ident => $off:literal, $size:literal) => {{
        const O: usize = core::mem::offset_of!(WireRecord, payload) + core::mem::offset_of!($p, $f);
        const S: usize = field_size(|r: &$p| &r.$f);
        const _: () = assert!(O == $off && S == $size);
        ($rec, $name, O, S)
    }};
    // Whole-record size.
    ($rec:literal, @SIZE $t:ty => $size:literal) => {{
        const S: usize = core::mem::size_of::<$t>();
        const _: () = assert!(S == $size);
        ($rec, "@SIZE", 0, S)
    }};
}

static LAYOUT: [LayoutRow; 130] = [
    row!("NC-WIRE-RECORD", "WR-SEQUENCE-ID", WireRecord, sequence_id => 0, 8),
    row!("NC-WIRE-RECORD", "WR-TIMESTAMP-NS", WireRecord, timestamp_ns => 8, 8),
    row!("NC-WIRE-RECORD", "WR-DOMAIN-ID", WireRecord, domain_id => 16, 4),
    row!("NC-WIRE-RECORD", "WR-CATEGORY-CODE", WireRecord, category_code => 20, 2),
    row!("NC-WIRE-RECORD", "WR-STATUS-FLAG", WireRecord, status_flag => 22, 1),
    row!("NC-WIRE-RECORD", "WR-LAYOUT-ID", WireRecord, layout_id => 23, 1),
    row!("NC-WIRE-RECORD", "WR-PRIMARY-VALUE", WireRecord, primary_value => 24, 8),
    row!("NC-WIRE-RECORD", "WR-SECONDARY-VALUE", WireRecord, secondary_value => 32, 8),
    row!("NC-WIRE-RECORD", "WR-PRIMARY-A", WireRecord, primary_value + 0 : 4 => 24),
    row!("NC-WIRE-RECORD", "WR-PRIMARY-B", WireRecord, primary_value + 4 : 4 => 28),
    row!("NC-WIRE-RECORD", "WR-SECONDARY-C", WireRecord, secondary_value + 0 : 4 => 32),
    row!("NC-WIRE-RECORD", "WR-SECONDARY-D", WireRecord, secondary_value + 4 : 4 => 36),
    row!("NC-WIRE-RECORD", "WR-RECORD-CRC32", WireRecord, record_crc32 => 40, 4),
    row!("NC-WIRE-RECORD", "WR-RECORD-FLAGS", WireRecord, record_flags => 44, 1),
    row!("NC-WIRE-RECORD", "WR-DLQ-OP-INDEX", WireRecord, dlq_op_index => 45, 1),
    row!("NC-WIRE-RECORD", "WR-DLQ-REASON", WireRecord, dlq_reason => 46, 2),
    row!("NC-WIRE-RECORD", "WR-OP-SCRATCH", WireRecord, op_scratch => 48, 16),
    row!("NC-WIRE-RECORD", "WR-OP-SCRATCH-BYTE", WireRecord, op_scratch[0] => 48),
    row!("NC-WIRE-RECORD", "WR-PAYLOAD", WireRecord, payload => 64, 64),
    row!("NC-WIRE-RECORD", "WRF-MERCHANT-ID", payload FraudAuthPayload, merchant_id => 64, 8),
    row!("NC-WIRE-RECORD", "WRF-TERMINAL-ID", payload FraudAuthPayload, terminal_id => 72, 4),
    row!("NC-WIRE-RECORD", "WRF-CURRENCY-NUMERIC", payload FraudAuthPayload, currency_numeric => 76, 2),
    row!("NC-WIRE-RECORD", "WRF-ENTRY-MODE", payload FraudAuthPayload, entry_mode => 78, 1),
    row!("NC-WIRE-RECORD", "WRF-CARD-PRESENT", payload FraudAuthPayload, card_present => 79, 1),
    row!("NC-WIRE-RECORD", "WRL-ORDER-ID", payload LobOrderPayload, order_id => 64, 8),
    row!("NC-WIRE-RECORD", "WRL-ORIG-ORDER-ID", payload LobOrderPayload, orig_order_id => 72, 8),
    row!("NC-WIRE-RECORD", "WRL-TRADER-ID", payload LobOrderPayload, trader_id => 80, 4),
    row!("NC-WIRE-RECORD", "WRL-SIDE", payload LobOrderPayload, side => 84, 1),
    row!("NC-WIRE-RECORD", "WRL-TIME-IN-FORCE", payload LobOrderPayload, time_in_force => 85, 1),
    row!("NC-WIRE-RECORD", "WRL-ORDER-TYPE", payload LobOrderPayload, order_type => 86, 1),
    row!("NC-WIRE-RECORD", "WRL-EXEC-QTY", payload LobOrderPayload, exec_qty => 88, 8),
    row!("NC-WIRE-RECORD", "WRL-EXEC-PRICE-TICKS", payload LobOrderPayload, exec_price_ticks => 96, 8),
    row!("NC-WIRE-RECORD", "WRE-TARGET-TICK", payload EcsCommandPayload, target_tick => 64, 8),
    row!("NC-WIRE-RECORD", "WRE-PLAYER-ID", payload EcsCommandPayload, player_id => 72, 4),
    row!("NC-WIRE-RECORD", "WRE-TARGET-ENTITY", payload EcsCommandPayload, target_entity => 76, 4),
    row!("NC-WIRE-RECORD", "WRE-AMOUNT", payload EcsCommandPayload, amount => 80, 4),
    row!("NC-WIRE-RECORD", "WRE-ENTITY-TYPE", payload EcsCommandPayload, entity_type => 84, 2),
    row!("NC-WIRE-RECORD", "WRE-ANIM-STATE", payload EcsCommandPayload, anim_state => 86, 2),
    // @spec NC-LIB-ABI-015
    row!("NC-WIRE-RECORD", "WRE-POS-Z-UM", payload EcsCommandPayload, pos_z_um => 88, 4),
    // @spec NC-LIB-ABI-015
    row!("NC-WIRE-RECORD", "WRE-VEL-Z-MM-S", payload EcsCommandPayload, vel_z_mm_s => 92, 4),
    row!("NC-WIRE-RECORD", "WRC-AUTH-SEQUENCE-ID", payload ClearingPayload, auth_sequence_id => 64, 8),
    row!("NC-WIRE-RECORD", "WRC-WINDOW-ID", payload ClearingPayload, window_id => 72, 4),
    row!("NC-WIRE-RECORD", "WRC-CURRENCY-NUMERIC", payload ClearingPayload, currency_numeric => 76, 2),
    row!("NC-STATE-SLOT", "SSA-TOTAL-SPEND-CENTS", AccountState, total_spend_cents => 0, 8),
    row!("NC-STATE-SLOT", "SSA-TX-COUNT", AccountState, tx_count => 8, 8),
    row!("NC-STATE-SLOT", "SSA-LAST-TIMESTAMP-NS", AccountState, last_timestamp_ns => 16, 8),
    row!("NC-STATE-SLOT", "SSA-LAST-GEO-HASH", AccountState, last_geo_hash => 24, 8),
    row!("NC-STATE-SLOT", "SSA-RISK-SPEND", AccountState, risk_flags[0] => 32),
    row!("NC-STATE-SLOT", "SSA-RISK-VELOCITY", AccountState, risk_flags[1] => 33),
    row!("NC-STATE-SLOT", "SSA-RISK-GEO", AccountState, risk_flags[2] => 34),
    row!("NC-STATE-SLOT", "SSE-POS-X-UM", EntityState, pos_x_um => 0, 4),
    row!("NC-STATE-SLOT", "SSE-POS-Y-UM", EntityState, pos_y_um => 4, 4),
    row!("NC-STATE-SLOT", "SSE-VEL-X-MM-S", EntityState, vel_x_mm_s => 8, 4),
    row!("NC-STATE-SLOT", "SSE-VEL-Y-MM-S", EntityState, vel_y_mm_s => 12, 4),
    row!("NC-STATE-SLOT", "SSE-ROTATION-MRAD", EntityState, rotation_mrad => 16, 4),
    row!("NC-STATE-SLOT", "SSE-HEALTH", EntityState, health => 20, 4),
    row!("NC-STATE-SLOT", "SSE-ENTITY-TYPE", EntityState, entity_type => 24, 2),
    row!("NC-STATE-SLOT", "SSE-ANIM-STATE", EntityState, anim_state => 26, 2),
    row!("NC-STATE-SLOT", "SSE-STATE-FLAGS", EntityState, state_flags => 28, 4),
    row!("NC-STATE-SLOT", "SSE-OWNER-PLAYER-ID", EntityState, owner_player_id => 32, 4),
    row!("NC-STATE-SLOT", "SSE-LAST-ABILITY-TICK", EntityState, last_ability_tick => 36, 4),
    // @spec NC-LIB-ABI-015
    row!("NC-STATE-SLOT", "SSE-POS-Z-UM", EntityState, pos_z_um => 40, 4),
    // @spec NC-LIB-ABI-015
    row!("NC-STATE-SLOT", "SSE-VEL-Z-MM-S", EntityState, vel_z_mm_s => 44, 4),
    row!("NC-STATE-SLOT", "SSAW-TOTAL-SPEND-CENTS", AccountWindowedState, total_spend_cents => 0, 8),
    row!("NC-STATE-SLOT", "SSAW-TX-COUNT", AccountWindowedState, tx_count => 8, 8),
    row!("NC-STATE-SLOT", "SSAW-LAST-TIMESTAMP-NS", AccountWindowedState, last_timestamp_ns => 16, 8),
    row!("NC-STATE-SLOT", "SSAW-LAST-GEO-HASH", AccountWindowedState, last_geo_hash => 24, 8),
    row!("NC-STATE-SLOT", "SSAW-RISK-SPEND", AccountWindowedState, risk_flags[0] => 32),
    row!("NC-STATE-SLOT", "SSAW-RISK-VELOCITY", AccountWindowedState, risk_flags[1] => 33),
    row!("NC-STATE-SLOT", "SSAW-RISK-GEO", AccountWindowedState, risk_flags[2] => 34),
    row!("NC-STATE-SLOT", "SSAW-WINDOW-HEAD", AccountWindowedState, window_head => 35, 2),
    row!("NC-STATE-SLOT", "SSAW-WINDOW-BUCKETS", AccountWindowedState, window_buckets => 40, 24),
    row!("NC-STATE-SLOT", "SST-DISORDER-SEED", TubulinDimerState, disorder_seed => 0, 8),
    row!("NC-STATE-SLOT", "SST-FRAME-INDEX", TubulinDimerState, frame_index => 8, 4),
    row!("NC-STATE-SLOT", "SST-SITE-PRESENT", TubulinDimerState, site_present => 12, 8),
    row!("NC-STATE-SLOT", "SST-DIMER-FLAGS", TubulinDimerState, dimer_flags => 20, 1),
    row!("NC-SAVEPOINT-HEADER", "SH-MAGIC", SavepointHeader, magic => 0, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-LAYOUT-VERSION", SavepointHeader, layout_version => 8, 2),
    row!("NC-SAVEPOINT-HEADER", "SH-HEADER-SIZE", SavepointHeader, header_size => 10, 2),
    row!("NC-SAVEPOINT-HEADER", "SH-SLOT-SIZE", SavepointHeader, slot_size => 12, 2),
    row!("NC-SAVEPOINT-HEADER", "SH-PROFILE-ID", SavepointHeader, profile_id => 14, 2),
    row!("NC-SAVEPOINT-HEADER", "SH-CHUNK-SIZE", SavepointHeader, chunk_size => 16, 4),
    row!("NC-SAVEPOINT-HEADER", "SH-CHUNK-COUNT", SavepointHeader, chunk_count => 20, 4),
    row!("NC-SAVEPOINT-HEADER", "SH-SLOT-COUNT", SavepointHeader, slot_count => 24, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-EPOCH-ID", SavepointHeader, epoch_id => 32, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-INGRESS-REC-OFFSET", SavepointHeader, ingress_record_offset => 40, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-EGRESS-REC-OFFSET", SavepointHeader, egress_record_offset => 48, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-DLQ-REC-OFFSET", SavepointHeader, dlq_record_offset => 56, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-STATE-ROOT", SavepointHeader, state_root => 64, 32),
    row!("NC-SAVEPOINT-HEADER", "SH-BARRIER-TS-NS", SavepointHeader, barrier_timestamp_ns => 96, 8),
    row!("NC-SAVEPOINT-HEADER", "SH-HEADER-CRC32", SavepointHeader, header_crc32 => 124, 4),
    row!("NC-SAVEPOINT-MERKLE-LEAF", "SM-CHUNK-HASH", MerkleLeaf, chunk_hash => 0, 32),
    row!("NC-AUDIO-EVENT", "AE-TICK-ID", AudioEvent, tick_id => 0, 8),
    row!("NC-AUDIO-EVENT", "AE-POS-X-MM", AudioEvent, pos_x_mm => 8, 4),
    row!("NC-AUDIO-EVENT", "AE-POS-Y-MM", AudioEvent, pos_y_mm => 12, 4),
    row!("NC-AUDIO-EVENT", "AE-SOUND-PATCH-ID", AudioEvent, sound_patch_id => 16, 2),
    row!("NC-AUDIO-EVENT", "AE-PITCH-CENTS", AudioEvent, pitch_offset_cents => 18, 2),
    row!("NC-AUDIO-EVENT", "AE-GAIN-MILLI-DB", AudioEvent, gain_milli_db => 20, 2),
    row!("NC-AUDIO-EVENT", "AE-FLAGS", AudioEvent, flags => 22, 2),
    row!("NC-AUDIO-EVENT", "AE-SOURCE-ENTITY-ID", AudioEvent, source_entity_id => 24, 4),
    // @spec NC-LIB-ABI-015
    row!("NC-AUDIO-EVENT", "AE-POS-Z-MM", AudioEvent, pos_z_mm => 28, 4),
    row!("NC-RING-HEADER", "RH-MAGIC", RingHeader, magic => 0, 8),
    row!("NC-RING-HEADER", "RH-LAYOUT-VERSION", RingHeader, layout_version => 8, 2),
    row!("NC-RING-HEADER", "RH-RECORD-SIZE", RingHeader, record_size => 10, 2),
    row!("NC-RING-HEADER", "RH-CAPACITY", RingHeader, capacity => 16, 8),
    row!("NC-RING-HEADER", "RH-PRODUCER-CURSOR", RingHeader, producer_cursor => 128, 8),
    row!("NC-RING-HEADER", "RH-CONSUMER-CURSOR", RingHeader, consumer_cursor => 256, 8),
    row!("NC-KEYDIR-ENTRY", "KD-EXTERNAL-KEY", KeydirEntry, external_key => 0, 8),
    row!("NC-KEYDIR-ENTRY", "KD-SLOT-INDEX", KeydirEntry, slot_index => 8, 4),
    row!("NC-KEYDIR-ENTRY", "KD-STATE", KeydirEntry, state => 12, 4),
    row!("NC-OP-INFO", "OI-ABI-VERSION", OpInfoRaw, abi_version => 0, 4),
    row!("NC-OP-INFO", "OI-LAYOUT-ID", OpInfoRaw, layout_id => 4, 1),
    row!("NC-OP-INFO", "OI-PROFILE-ID", OpInfoRaw, profile_id => 6, 2),
    row!("NC-OP-INFO", "OI-OWNED-SLOT-BYTES", OpInfoRaw, owned_slot_bytes => 8, 8),
    row!("NC-OP-INFO", "OI-ALGEBRA-FLAGS", OpInfoRaw, algebra_flags => 16, 4),
    row!("NC-OP-INFO", "OI-OWNED-SCRATCH", OpInfoRaw, owned_scratch_bytes => 20, 4),
    row!("NC-OP-INFO", "OI-NAME", OpInfoRaw, name => 24, 32),
    row!("NC-OP-CTX", "OC-EPOCH-ID", OpCtx, epoch_id => 0, 8),
    row!("NC-OP-CTX", "OC-OP-INDEX", OpCtx, op_index => 8, 4),
    row!("NC-OP-CTX", "OC-OP-COUNT", OpCtx, op_count => 12, 4),
    row!("NC-OP-CTX", "OC-ABI-VERSION", OpCtx, abi_version => 16, 4),
    row!("NC-WIRE-RECORD", @SIZE WireRecord => 128),
    row!("NC-STATE-SLOT", @SIZE StateSlot => 64),
    row!("NC-SAVEPOINT-HEADER", @SIZE SavepointHeader => 128),
    row!("NC-SAVEPOINT-MERKLE-LEAF", @SIZE MerkleLeaf => 32),
    row!("NC-AUDIO-EVENT", @SIZE AudioEvent => 32),
    row!("NC-RING-HEADER", @SIZE RingHeader => 384),
    row!("NC-KEYDIR-ENTRY", @SIZE KeydirEntry => 16),
    row!("NC-OP-INFO", @SIZE OpInfoRaw => 64),
    row!("NC-OP-CTX", @SIZE OpCtx => 24),
];

// Profile and payload structs are all 64 bytes, the size of the slot / payload they redefine.
const _: () = assert!(core::mem::size_of::<AccountState>() == 64);
const _: () = assert!(core::mem::size_of::<EntityState>() == 64);
const _: () = assert!(core::mem::size_of::<AccountWindowedState>() == 64);
const _: () = assert!(core::mem::size_of::<TubulinDimerState>() == 64);
const _: () = assert!(core::mem::size_of::<FraudAuthPayload>() == 64);
const _: () = assert!(core::mem::size_of::<LobOrderPayload>() == 64);
const _: () = assert!(core::mem::size_of::<EcsCommandPayload>() == 64);
const _: () = assert!(core::mem::size_of::<ClearingPayload>() == 64);
const _: () = assert!(core::mem::offset_of!(AccountState, _reserved0) == 35);
const _: () = assert!(core::mem::offset_of!(AccountState, _reserved) == 40);
const _: () = assert!(core::mem::offset_of!(AccountWindowedState, _reserved0) == 37);
const _: () = assert!(core::mem::offset_of!(SavepointHeader, _reserved) == 104);

/// Every row of `libraries/conformance/layout/fields.txt`, computed from this binding.
// @spec NC-LIB-ABI-009, NC-LIB-ABI-010
pub fn layout_listing() -> &'static [LayoutRow] {
    &LAYOUT
}
