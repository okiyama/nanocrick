//! nanocrick ABI v1: Rust binding of `crates/nanocrick-abi/copybooks/NC*.cpy` and
//! `crates/nanocrick-abi/include/nanocrick_abi.h`. Layouts are little-endian and fixed-width.
#![no_std]
#![warn(missing_docs)]

/// Re-export of `bytemuck`, so users can cast these `Pod` structs without a separate dependency.
pub use bytemuck;
use bytemuck::{Pod, Zeroable};

/// ABI version this binding implements (`NC-ABI-VERSION`).
pub const NC_ABI_VERSION: u32 = 1;
/// Savepoint header `layout_version` (`SH-LAYOUT-VERSION`), always 1 in layout v1.
pub const NC_SAVEPOINT_LAYOUT_VERSION: u16 = 1;
/// Size in bytes of a `WireRecord` (two cache lines).
pub const NC_WIRE_RECORD_SIZE: usize = 128;
/// Size in bytes of one `StateSlot`.
pub const NC_STATE_SLOT_SIZE: usize = 64;
/// Size in bytes of the savepoint header record.
pub const NC_SAVEPOINT_HEADER_SIZE: usize = 128;
/// Size in bytes of the savepoint header page; slot 0 starts at this file offset.
pub const NC_SAVEPOINT_HEADER_PAGE: usize = 4096;
/// Size in bytes of one savepoint Merkle chunk.
pub const NC_SAVEPOINT_CHUNK_SIZE: usize = 65536;
/// Size in bytes of a savepoint chunk hash (SHA-256).
pub const NC_SAVEPOINT_HASH_SIZE: usize = 32;
/// Savepoint header magic, `"NCRKSVPT"` as bytes.
pub const NC_SAVEPOINT_MAGIC: [u8; 8] = *b"NCRKSVPT";
/// Ring header magic, `"NCRKRING"` as bytes.
pub const NC_RING_MAGIC: [u8; 8] = *b"NCRKRING";
/// Prefix byte hashed before a chunk's bytes to form a Merkle leaf: `SHA-256(0x00 || chunk bytes)`.
pub const NC_MERKLE_LEAF_PREFIX: u8 = 0x00;
/// Prefix byte hashed before the concatenated leaf hashes to form the root: `SHA-256(0x01 || leaf[0] || ... || leaf[n-1])`.
pub const NC_MERKLE_NODE_PREFIX: u8 = 0x01;
/// `record_flags` bit 0: `record_crc32` is meaningful.
pub const NC_RECFLAG_CRC_PRESENT: u8 = 0x01;

/// `dlq_op_index` of records dead-lettered by host validation.
pub const NC_DLQ_OP_HOST: u8 = 0xFF;

/// `status_flag` values (control plane, byte 22 of a `WireRecord`).
pub mod status {
    /// Zeroed memory is never a valid record; dead-lettered as `UNKNOWN_STATUS`.
    pub const INVALID: u8 = 0x00;
    /// Data record.
    pub const NORMAL: u8 = 0x01;
    /// Written only by the host on egress; on ingress it is dead-lettered as `UNEXPECTED_STATUS`.
    pub const ALERT: u8 = 0x02;
    /// Producer-marked poison; dead-lettered as `POISON_MARKED`.
    pub const POISON: u8 = 0xEE;
    /// Control record that advances a simulation clock; never durable.
    pub const TICK: u8 = 0xFC;
    /// Control record: flush, sync, stop reading.
    pub const END_OF_STREAM: u8 = 0xFE;
    /// Control record: durable barrier whose `sequence_id` is the epoch id and must exceed the last committed epoch.
    pub const CHECKPOINT: u8 = 0xFF;
}

/// `layout_id` values (data plane, byte 23 of a `WireRecord`); each selects the payload interpretation.
pub mod layout {
    /// Control records (`TICK`, `END_OF_STREAM`, `CHECKPOINT`); the payload is all zero.
    pub const CONTROL: u8 = 0;
    /// Fraud authorization (frozen); payload is `FraudAuthPayload`.
    pub const FRAUD_AUTH: u8 = 1;
    /// Limit-order-book order (draft, NC-GYM-LOB); payload is `LobOrderPayload`.
    pub const LOB_ORDER: u8 = 2;
    /// ECS command (frozen, owned by NC-ZOO); payload is `EcsCommandPayload`.
    pub const ECS_COMMAND: u8 = 3;
    /// Clearing authorization (draft, NC-GYM-JOIN); payload is `ClearingPayload`.
    pub const CLEARING_AUTH: u8 = 4;
    /// Clearing settlement (draft, NC-GYM-JOIN); payload is `ClearingPayload`.
    pub const CLEARING_SETTLE: u8 = 5;
    /// First application layout id (abi-design §7.1): `0x80..=0xFF` are layouts a program
    /// defines for itself, with a payload the host treats as opaque.
    pub const APP_FIRST: u8 = 0x80;
    /// Last application layout id.
    pub const APP_LAST: u8 = 0xFF;

    /// True for an application layout id (`0x80..=0xFF`); the constants above name catalogue ids.
    // @spec NC-CORE-ABI-077
    pub const fn is_application(layout_id: u8) -> bool {
        layout_id >= APP_FIRST
    }
}

/// State profile ids (`SavepointHeader::profile_id`); each selects how a `StateSlot` is interpreted.
pub mod profile {
    /// No profile.
    pub const NONE: u16 = 0;
    /// Fraud-velocity account state; slot is `AccountState`.
    pub const ACCOUNT: u16 = 1;
    /// Entity state (owned by NC-ZOO); slot is `EntityState`.
    pub const ENTITY: u16 = 2;
    /// Account state with a rolling velocity window (draft); slot is `AccountWindowedState`.
    pub const ACCOUNT_WINDOWED: u16 = 3;
    /// Tubulin dimer configuration (owned by NC-GYM-QUGB); slot is `TubulinDimerState`.
    pub const TUBULIN_DIMER: u16 = 4;
    /// First application profile id (abi-design §8.1): `0x8000..=0xFFFF` are slot layouts a
    /// program defines for itself, with slot bytes the library treats as opaque.
    pub const APP_FIRST: u16 = 0x8000;
    /// Last application profile id.
    pub const APP_LAST: u16 = 0xFFFF;

    /// True for an application profile id (`0x8000..=0xFFFF`); the constants above name
    /// catalogue ids.
    // @spec NC-CORE-ABI-077
    pub const fn is_application(profile_id: u16) -> bool {
        profile_id >= APP_FIRST
    }
}

/// `dlq_reason` codes written to a dead-letter record (first failing check decides the reason).
pub mod dlq {
    /// No reason; the value on ingress.
    pub const NONE: u16 = 0;
    /// `status_flag` is `POISON` (`0xEE`).
    pub const POISON_MARKED: u16 = 1;
    /// `status_flag` is `0x00` or any value that is not a defined status.
    pub const UNKNOWN_STATUS: u16 = 2;
    /// `status_flag` is `ALERT` (`0x02`), which only the host writes on egress.
    pub const UNEXPECTED_STATUS: u16 = 3;
    /// `CRC_PRESENT` is set and `record_crc32` does not match the record.
    pub const CRC_MISMATCH: u16 = 4;
    /// `record_flags` bits 1..7, `dlq_op_index`, `dlq_reason` or an `op_scratch` byte is non-zero on ingress.
    pub const RESERVED_NONZERO: u16 = 5;
    /// A data record's `layout_id` is outside 1..5.
    pub const UNKNOWN_LAYOUT: u16 = 6;
    /// A data record's `layout_id` differs from the pipeline's layout.
    pub const LAYOUT_MISMATCH: u16 = 7;
    /// A data record's `domain_id` is not below `slot_count`.
    pub const DOMAIN_OUT_OF_RANGE: u16 = 8;
    /// A `CHECKPOINT` has a `sequence_id` not above the last committed epoch.
    pub const BARRIER_REGRESSION: u16 = 9;
    /// A control record has a field that must be zero but is not, or fails a host-specific control check.
    pub const MALFORMED_CONTROL: u16 = 10;
    /// The first operator returned `REJECT` before any slot or scratch write.
    pub const OPERATOR_REJECT: u16 = 11;
    /// Operator trap; reserved for the `[D]` Tier-2 Wasm sandbox (a Tier-1 trap exits 70 instead).
    pub const OPERATOR_TRAP: u16 = 12;
    /// Operator protocol violation; reserved for the `[D]` Tier-2 Wasm sandbox (a Tier-1 violation exits 70 instead).
    pub const OPERATOR_PROTOCOL: u16 = 13;
    /// `[D]` sparse external keys: the key directory has no free entry (NC-CORE-STATE-041).
    pub const KEYDIR_FULL: u16 = 14;
}

/// NCWIRE.cpy — 128 bytes, two cache lines. Bytes 0..63 are the envelope, bytes 64..127 the payload selected by `layout_id`.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct WireRecord {
    /// Byte 0: monotonic sequence for data records; the epoch id for `CHECKPOINT`; the tick number for `TICK`.
    pub sequence_id: u64,
    /// Byte 8: event time in nanoseconds.
    pub timestamp_ns: u64,
    /// Byte 16: dense slot index; must be below `slot_count` for data records.
    pub domain_id: u32,
    /// Byte 20: layout-specific code (for example MCC, command or message type).
    pub category_code: u16,
    /// Byte 22: control-plane status (`status::*`).
    pub status_flag: u8,
    /// Byte 23: data-plane layout id selecting the payload interpretation (`layout::*`).
    pub layout_id: u8,
    /// Byte 24: layout-specific signed value (fraud `amount_cents`, LOB `price_ticks`), or two `i32` for ECS.
    pub primary_value: i64,
    /// Byte 32: layout-specific value (fraud `geo_hash`, LOB quantity, clearing `match_key`), or two `i32` for ECS.
    pub secondary_value: u64,
    /// Byte 40: CRC-32/ISO-HDLC of all 128 bytes with bytes 40..43 taken as zero; meaningful only when `CRC_PRESENT` is set.
    pub record_crc32: u32,
    /// Byte 44: bit 0 is `CRC_PRESENT`; all other bits must be zero.
    pub record_flags: u8,
    /// Byte 45: zero on ingress; on a DLQ write, `0xFF` for host validation or the operator index.
    pub dlq_op_index: u8,
    /// Byte 46: zero on ingress; on a DLQ write, the reason code (`dlq::*`).
    pub dlq_reason: u16,
    /// Byte 48: byte k is writable only by the operator at chain index k; zero on ingress and egress.
    pub op_scratch: [u8; 16],
    /// Byte 64: layout-specific payload, opaque unless a payload struct applies.
    pub payload: [u8; 64],
}

/// One little-endian integer of `$width` bytes at payload offset `offset`.
macro_rules! payload_accessors {
    ($($get:ident, $set:ident, $t:ty;)*) => {
        $(
            #[doc = concat!("The little-endian `", stringify!($t), "` that starts at payload byte `offset` (any alignment). Panics if it would end past payload byte 63.")]
            pub fn $get(&self, offset: usize) -> $t {
                <$t>::from_le_bytes(*self.payload_field(offset))
            }
            #[doc = concat!("Writes `v` as a little-endian `", stringify!($t), "` at payload byte `offset` (any alignment). Panics if it would end past payload byte 63. For building records: an operator writes only its owned `op_scratch` bytes.")]
            pub fn $set(&mut self, offset: usize, v: $t) {
                *self.payload_field_mut(offset) = v.to_le_bytes();
            }
        )*
    };
}

/// Payload accessors (abi-design §10): an application's own payload fields by offset, and the
/// whole payload as a 64-byte `Pod` view.
// @spec NC-CORE-ABI-074, NC-CORE-ABI-078, NC-CORE-ABI-079
impl WireRecord {
    /// The `N` payload bytes at `offset`; panics if `offset + N` (computed without overflow) is
    /// past 64.
    fn payload_field<const N: usize>(&self, offset: usize) -> &[u8; N] {
        match offset.checked_add(N) {
            Some(end) if end <= 64 => self.payload[offset..end].try_into().expect("N bytes"),
            _ => panic!("payload field of {N} bytes at offset {offset} ends past payload byte 63"),
        }
    }
    fn payload_field_mut<const N: usize>(&mut self, offset: usize) -> &mut [u8; N] {
        match offset.checked_add(N) {
            Some(end) if end <= 64 => (&mut self.payload[offset..end]).try_into().expect("N bytes"),
            _ => panic!("payload field of {N} bytes at offset {offset} ends past payload byte 63"),
        }
    }
    payload_accessors! {
        payload_u8, set_payload_u8, u8;
        payload_i8, set_payload_i8, i8;
        payload_u16, set_payload_u16, u16;
        payload_i16, set_payload_i16, i16;
        payload_u32, set_payload_u32, u32;
        payload_i32, set_payload_i32, i32;
        payload_u64, set_payload_u64, u64;
        payload_i64, set_payload_i64, i64;
    }
    /// The 64 payload bytes copied into `T`, any `Pod` type of exactly 64 bytes (a different
    /// size does not compile); the copy is unaligned, so `T` may have any alignment.
    pub fn payload_view<T: Pod>(&self) -> T {
        const { assert!(core::mem::size_of::<T>() == 64, "a payload view must be exactly 64 bytes") };
        bytemuck::pod_read_unaligned(&self.payload)
    }
    /// Copies `view`, any `Pod` type of exactly 64 bytes, into the payload. For building records.
    pub fn set_payload_view<T: Pod>(&mut self, view: &T) {
        const { assert!(core::mem::size_of::<T>() == 64, "a payload view must be exactly 64 bytes") };
        self.payload.copy_from_slice(bytemuck::bytes_of(view));
    }
}

/// NCWIRE.cpy WR-PAYLOAD-FRAUD — 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct FraudAuthPayload {
    /// Payload offset 0: merchant id.
    pub merchant_id: u64,
    /// Payload offset 8: terminal id.
    pub terminal_id: u32,
    /// Payload offset 12: ISO 4217 numeric currency code.
    pub currency_numeric: u16,
    /// Payload offset 14: entry mode.
    pub entry_mode: u8,
    /// Payload offset 15: 0 or 1.
    pub card_present: u8,
    /// Payload offset 16: reserved, must be zero.
    pub _reserved: [u8; 48],
}

/// NCWIRE.cpy WR-PAYLOAD-LOB — 64 bytes (draft, NC-GYM-LOB).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct LobOrderPayload {
    /// Payload offset 0: order id.
    pub order_id: u64,
    /// Payload offset 8: target order id of a MODIFY or CANCEL.
    pub orig_order_id: u64,
    /// Payload offset 16: trader id.
    pub trader_id: u32,
    /// Payload offset 20: 1 BUY, 2 SELL.
    pub side: u8,
    /// Payload offset 21: 1 DAY, 2 IOC, 3 FOK.
    pub time_in_force: u8,
    /// Payload offset 22: 1 LIMIT, 2 MARKET.
    pub order_type: u8,
    /// Payload offset 23: padding, must be zero.
    pub _pad0: u8,
    /// Payload offset 24: executed quantity (EXEC-REPORT only).
    pub exec_qty: u64,
    /// Payload offset 32: executed price in ticks (EXEC-REPORT only).
    pub exec_price_ticks: i64,
    /// Payload offset 40: reserved, must be zero.
    pub _reserved: [u8; 24],
}

/// NCWIRE.cpy WR-PAYLOAD-ECS — 64 bytes (NC-ZOO).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct EcsCommandPayload {
    /// Payload offset 0: target tick.
    pub target_tick: u64,
    /// Payload offset 8: player id.
    pub player_id: u32,
    /// Payload offset 12: target entity.
    pub target_entity: u32,
    /// Payload offset 16: spawn health (SPAWN), damage (DAMAGE) or rotation in mrad (SET-ROTATION); 0 for other commands.
    pub amount: i32,
    /// Payload offset 20: entity type (SPAWN only).
    pub entity_type: u16,
    /// Payload offset 22: animation state.
    pub anim_state: u16,
    /// Payload offset 24: z position in micrometers (SPAWN only; 0 for other commands).
    pub pos_z_um: i32,
    /// Payload offset 28: z velocity in mm/s (SPAWN and SET-VELOCITY; 0 for other commands).
    pub vel_z_mm_s: i32,
    /// Payload offset 32: reserved, must be zero.
    pub _reserved: [u8; 32],
}

/// NCWIRE.cpy WR-PAYLOAD-CLEARING — 64 bytes (draft, NC-GYM-JOIN).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct ClearingPayload {
    /// Payload offset 0: referenced auth sequence id for SETTLE; 0 for AUTH.
    pub auth_sequence_id: u64,
    /// Payload offset 8: window id.
    pub window_id: u32,
    /// Payload offset 12: ISO 4217 numeric currency code.
    pub currency_numeric: u16,
    /// Payload offset 14: reserved, must be zero.
    pub _reserved: [u8; 50],
}

/// NCSTATE.cpy SS-ACCOUNT — 64 bytes (profile 1).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AccountState {
    /// Slot offset 0: total spend in cents, wrapping `i64` (owner `fraud.spend`).
    pub total_spend_cents: i64,
    /// Slot offset 8: transaction count, wrapping `u64` (owner `fraud.velocity`).
    pub tx_count: u64,
    /// Slot offset 16: timestamp of the last transaction in nanoseconds, 0 = never seen (owner `fraud.geo`).
    pub last_timestamp_ns: u64,
    /// Slot offset 24: last geo hash (owner `fraud.geo`).
    pub last_geo_hash: u64,
    /// Slot offset 32: one sticky 0/1 byte per rule: spend (`fraud.spend`), velocity (`fraud.velocity`), geo (`fraud.geo`).
    pub risk_flags: [u8; 3],
    /// Slot offset 35: reserved, must be zero.
    pub _reserved0: [u8; 5],
    /// Slot offset 40: reserved, must be zero.
    pub _reserved: [u8; 24],
}

/// NCSTATE.cpy SS-ENTITY — 64 bytes (profile 2, NC-ZOO).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct EntityState {
    /// Slot offset 0: x position in micrometers.
    pub pos_x_um: i32,
    /// Slot offset 4: y position in micrometers.
    pub pos_y_um: i32,
    /// Slot offset 8: x velocity in mm/s.
    pub vel_x_mm_s: i32,
    /// Slot offset 12: y velocity in mm/s.
    pub vel_y_mm_s: i32,
    /// Slot offset 16: rotation in milliradians.
    pub rotation_mrad: i32,
    /// Slot offset 20: health.
    pub health: i32,
    /// Slot offset 24: entity type (WGSL reads bytes 24..27 as one `u32`).
    pub entity_type: u16,
    /// Slot offset 26: animation state.
    pub anim_state: u16,
    /// Slot offset 28: bit 0 ALIVE, bit 1 SHIELDED, bit 2 HIT-FLASH.
    pub state_flags: u32,
    /// Slot offset 32: owning player id.
    pub owner_player_id: u32,
    /// Slot offset 36: tick of the last ability use.
    pub last_ability_tick: u32,
    /// Slot offset 40: altitude (z position) in micrometers.
    pub pos_z_um: i32,
    /// Slot offset 44: z velocity in mm/s.
    pub vel_z_mm_s: i32,
    /// Slot offset 48: reserved, must be zero.
    pub _reserved: [u8; 16],
}

/// NCSTATE.cpy SS-ACCOUNT-WINDOWED — 64 bytes (profile 3, draft).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AccountWindowedState {
    /// Slot offset 0: total spend in cents, wrapping `i64` (owner `fraud.spend`).
    pub total_spend_cents: i64,
    /// Slot offset 8: transaction count, wrapping `u64` (owner `fraud.velocity`).
    pub tx_count: u64,
    /// Slot offset 16: timestamp of the last transaction in nanoseconds, 0 = never seen (owner `fraud.geo`).
    pub last_timestamp_ns: u64,
    /// Slot offset 24: last geo hash (owner `fraud.geo`).
    pub last_geo_hash: u64,
    /// Slot offset 32: one sticky 0/1 byte per rule: spend (`fraud.spend`), velocity (`fraud.velocity`), geo (`fraud.geo`).
    pub risk_flags: [u8; 3],
    /// Slot offsets 35..36: little-endian `u16` ring head (owner `fraud.velocity`); use `window_head()` / `set_window_head()`.
    pub window_head: [u8; 2],
    /// Slot offset 37: reserved, must be zero (3 bytes).
    pub _reserved0: [u8; 3],
    /// Slot offset 40: twelve `u16` rolling time-bucket counters (owner `fraud.velocity`).
    pub window_buckets: [u16; 12],
}

/// `window_head` is a `u16` at the unaligned bytes `35..36`, so the struct stores its two
/// little-endian bytes; these accessors read and write it as a `u16`.
// @spec NC-CORE-ABI-014
impl AccountWindowedState {
    /// Reads `window_head` as a `u16`.
    pub fn window_head(&self) -> u16 {
        u16::from_le_bytes(self.window_head)
    }
    /// Writes `v` into `window_head` as two little-endian bytes.
    pub fn set_window_head(&mut self, v: u16) {
        self.window_head = v.to_le_bytes();
    }
}

/// NCSTATE.cpy SS-TUBULIN-DIMER — 64 bytes (profile 4, NC-GYM-QUGB dimer configuration).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct TubulinDimerState {
    /// Slot offset 0: static-disorder seed.
    pub disorder_seed: u64,
    /// Slot offset 8: MD frame 0..3099, or `0xFFFF_FFFF` for the ordered 1JFF geometry.
    pub frame_index: u32,
    /// Slot offset 12: Trp1..Trp8, each 1 if present or 0 if removed.
    pub site_present: [u8; 8],
    /// Slot offset 20: bit 0 added pocket Trp; bits 1..7 must be zero.
    pub dimer_flags: u8,
    /// Slot offset 21: reserved, must be zero.
    pub _reserved: [u8; 43],
}

/// NCSTATE.cpy NC-STATE-SLOT — 64 bytes; interpret with `bytemuck::cast`.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct StateSlot {
    /// The raw slot bytes; the savepoint header `profile_id` selects the profile that interprets them.
    pub bytes: [u8; 64],
}

/// NCSVPT.cpy NC-SAVEPOINT-HEADER — 128 bytes at savepoint file offset 0.
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct SavepointHeader {
    /// Byte 0: `"NCRKSVPT"` (`NC_SAVEPOINT_MAGIC`).
    pub magic: [u8; 8],
    /// Byte 8: layout version, 1.
    pub layout_version: u16,
    /// Byte 10: header size, 128.
    pub header_size: u16,
    /// Byte 12: slot size, 64.
    pub slot_size: u16,
    /// Byte 14: state profile id (`profile::*`).
    pub profile_id: u16,
    /// Byte 16: chunk size in bytes, 65536.
    pub chunk_size: u32,
    /// Byte 20: number of chunks, `ceil(slot_count * 64 / 65536)`.
    pub chunk_count: u32,
    /// Byte 24: number of state slots.
    pub slot_count: u64,
    /// Byte 32: last committed epoch.
    pub epoch_id: u64,
    /// Byte 40: ingress records consumed, all kinds.
    pub ingress_record_offset: u64,
    /// Byte 48: egress records durable.
    pub egress_record_offset: u64,
    /// Byte 56: dead-letter records durable.
    pub dlq_record_offset: u64,
    /// Byte 64: Merkle root (SHA-256) over the chunk hashes.
    pub state_root: [u8; 32],
    /// Byte 96: `timestamp_ns` of the committing barrier.
    pub barrier_timestamp_ns: u64,
    /// Byte 104: committed byte length of the ingress sidecar slab (`SH-SLAB-WRITE-OFFSET`), 0 when
    /// the pipeline's source keeps none.
    pub slab_write_offset: u64,
    /// Byte 112: reserved, must be zero.
    pub _reserved: [u8; 12],
    /// Byte 124: CRC-32/ISO-HDLC of header bytes 0..123.
    pub header_crc32: u32,
}

/// NCSVPT.cpy NC-SAVEPOINT-MERKLE-LEAF — 32 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct MerkleLeaf {
    /// Byte 0: `SHA-256(0x00 || chunk bytes)`.
    pub chunk_hash: [u8; 32],
}

/// NCAUDIO.cpy — 32 bytes (NC-ZOO).
#[repr(C, align(32))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct AudioEvent {
    /// Byte 0: tick id.
    pub tick_id: u64,
    /// Byte 8: x position in millimeters.
    pub pos_x_mm: i32,
    /// Byte 12: y position in millimeters.
    pub pos_y_mm: i32,
    /// Byte 16: sound patch id.
    pub sound_patch_id: u16,
    /// Byte 18: pitch offset in cents, -1200..+1200.
    pub pitch_offset_cents: i16,
    /// Byte 20: gain in milli-dB.
    pub gain_milli_db: i16,
    /// Byte 22: bit 0 LOOP, bit 1 SPATIAL, bit 2 INTERRUPT.
    pub flags: u16,
    /// Byte 24: source entity id.
    pub source_entity_id: u32,
    /// Byte 28: z position in millimeters.
    pub pos_z_mm: i32,
}

/// NCRING.cpy — 384 bytes; cross-process shared-memory rings only.
#[repr(C, align(128))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct RingHeader {
    /// Byte 0: `"NCRKRING"` (`NC_RING_MAGIC`).
    pub magic: [u8; 8],
    /// Byte 8: layout version, 1.
    pub layout_version: u16,
    /// Byte 10: record size in bytes: 128 for wire rings, 32 for audio rings.
    pub record_size: u16,
    /// Byte 12: reserved, must be zero.
    pub _reserved0: u32,
    /// Byte 16: capacity in records, a power of two.
    pub capacity: u64,
    /// Byte 24: reserved, must be zero.
    pub _reserved1: [u8; 104],
    /// Byte 128: records published, monotonic.
    pub producer_cursor: u64,
    /// Byte 136: padding up to the consumer cursor.
    pub _pad_producer: [u8; 120],
    /// Byte 256: records consumed, monotonic.
    pub consumer_cursor: u64,
    /// Byte 264: padding to the end of the 384-byte header.
    pub _pad_consumer: [u8; 120],
}

/// NCKEYDIR.cpy — 16 bytes (draft).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct KeydirEntry {
    /// Byte 0: external (sparse) key.
    pub external_key: u64,
    /// Byte 8: dense slot index assigned to the key.
    pub slot_index: u32,
    /// Byte 12: 0 EMPTY, 1 OCCUPIED.
    pub state: u32,
}

/// NCOPABI.cpy NC-OP-INFO — 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct OpInfoRaw {
    /// Byte 0: ABI version the operator was built for; must equal 1.
    pub abi_version: u32,
    /// Byte 4: accepted wire layout (`layout::*`).
    pub layout_id: u8,
    /// Byte 5: padding, must be zero.
    pub _pad0: u8,
    /// Byte 6: required state profile (`profile::*`).
    pub profile_id: u16,
    /// Byte 8: bit i set means the operator may write slot byte i.
    pub owned_slot_bytes: u64,
    /// Byte 16: bit 0 ASSOC, bit 1 COMMUT, bit 2 STICKY-ONLY.
    pub algebra_flags: u32,
    /// Byte 20: bit i set means the operator may write `op_scratch` byte i.
    pub owned_scratch_bytes: u32,
    /// Byte 24: operator name, NUL-padded ASCII.
    pub name: [u8; 32],
    /// Byte 56: reserved, must be zero.
    pub _reserved: [u8; 8],
}

/// NCOPABI.cpy NC-OP-CTX — 24 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct OpCtx {
    /// Byte 0: last committed epoch.
    pub epoch_id: u64,
    /// Byte 8: position of the operator in the chain.
    pub op_index: u32,
    /// Byte 12: length of the operator chain.
    pub op_count: u32,
    /// Byte 16: ABI version.
    pub abi_version: u32,
    /// Byte 20: reserved, must be zero.
    pub _reserved: u32,
}

/// Slicing-by-8 tables for CRC-32/ISO-HDLC (reflected polynomial `0xEDB88320`), built at compile
/// time: `CRC_TABLES[0]` is the byte-at-a-time table and `CRC_TABLES[k][i]` the CRC of byte `i`
/// followed by `k` zero bytes, so one step folds eight input bytes with eight lookups (8 KiB).
const CRC_TABLES: [[u32; 256]; 8] = {
    let mut t = [[0u32; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut k = 1;
    while k < 8 {
        let mut i = 0;
        while i < 256 {
            let prev = t[k - 1][i];
            t[k][i] = (prev >> 8) ^ t[0][(prev & 0xFF) as usize];
            i += 1;
        }
        k += 1;
    }
    t
};

/// Folds one little-endian 8-byte word into `crc`.
#[inline(always)]
fn crc32_word(crc: u32, word: u64) -> u32 {
    let t = &CRC_TABLES;
    let lo = (word as u32) ^ crc;
    let hi = (word >> 32) as u32;
    t[7][(lo & 0xFF) as usize]
        ^ t[6][((lo >> 8) & 0xFF) as usize]
        ^ t[5][((lo >> 16) & 0xFF) as usize]
        ^ t[4][(lo >> 24) as usize]
        ^ t[3][(hi & 0xFF) as usize]
        ^ t[2][((hi >> 8) & 0xFF) as usize]
        ^ t[1][((hi >> 16) & 0xFF) as usize]
        ^ t[0][(hi >> 24) as usize]
}

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    let mut words = bytes.chunks_exact(8);
    for w in &mut words {
        crc = crc32_word(crc, u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]));
    }
    for &b in words.remainder() {
        crc = CRC_TABLES[0][((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

/// CRC-32/ISO-HDLC (reflected polynomial 0xEDB88320, init and xorout 0xFFFFFFFF).
// @spec NC-CORE-ABI-012, NC-CORE-ABI-013
pub fn crc32_iso_hdlc(bytes: &[u8]) -> u32 {
    !crc32_update(0xFFFF_FFFF, bytes)
}

/// `record_crc32` of a record: CRC-32/ISO-HDLC over all 128 bytes with bytes 40..43 taken as zero.
/// The record is folded as sixteen 8-byte words; word 5 (bytes 40..47) enters with its low four
/// bytes cleared.
// @spec NC-CORE-ABI-012
pub fn record_crc32(rec: &WireRecord) -> u32 {
    let b = bytemuck::bytes_of(rec);
    let mut crc = 0xFFFF_FFFFu32;
    for (i, w) in b.chunks_exact(8).enumerate() {
        let mut word = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
        if i == 5 {
            word &= !0xFFFF_FFFF;
        }
        crc = crc32_word(crc, word);
    }
    !crc
}

/// One `fields.txt` row as dumped by a layout checker: (record, field, offset, size).
pub type LayoutRow = (&'static str, &'static str, usize, usize);

/// Size of the field a projection closure selects (no value of `T` is needed).
const fn field_size<T, F>(_f: fn(&T) -> &F) -> usize {
    core::mem::size_of::<F>()
}

/// A `fields.txt` row computed from this binding, with a compile-time assert that the
/// offset (and size) equal the copybook value (NC-CORE-ABI-010).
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

static LAYOUT: [LayoutRow; 131] = [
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
    // @spec NC-CORE-ABI-015
    row!("NC-WIRE-RECORD", "WRE-POS-Z-UM", payload EcsCommandPayload, pos_z_um => 88, 4),
    // @spec NC-CORE-ABI-015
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
    // @spec NC-CORE-ABI-015
    row!("NC-STATE-SLOT", "SSE-POS-Z-UM", EntityState, pos_z_um => 40, 4),
    // @spec NC-CORE-ABI-015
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
    row!("NC-SAVEPOINT-HEADER", "SH-SLAB-WRITE-OFFSET", SavepointHeader, slab_write_offset => 104, 8),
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
    // @spec NC-CORE-ABI-015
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
const _: () = assert!(core::mem::offset_of!(SavepointHeader, _reserved) == 112);

/// Every row of `conformance/layout/fields.txt`, computed from this binding.
// @spec NC-CORE-ABI-009, NC-CORE-ABI-010
pub fn layout_listing() -> &'static [LayoutRow] {
    &LAYOUT
}
