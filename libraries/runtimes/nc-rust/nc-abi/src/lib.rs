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

/// NCSTATE.cpy SS-ENTITY — 64 bytes (profile 2, draft).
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
    pub _reserved: [u8; 24],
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

/// NCAUDIO.cpy — 32 bytes (draft).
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
    pub _reserved: u32,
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

/// CRC-32/ISO-HDLC (reflected polynomial 0xEDB88320, init and xorout 0xFFFFFFFF).
pub fn crc32_iso_hdlc(_bytes: &[u8]) -> u32 {
    todo!("NC-LIB-ABI-012")
}

/// `record_crc32` of a record: CRC-32/ISO-HDLC over all 128 bytes with bytes 40..43 taken as zero.
pub fn record_crc32(_rec: &WireRecord) -> u32 {
    todo!("NC-LIB-ABI-012")
}

/// One `fields.txt` row as dumped by a layout checker: (record, field, offset, size).
pub type LayoutRow = (&'static str, &'static str, usize, usize);

/// Every row of `libraries/conformance/layout/fields.txt`, computed from this binding.
pub fn layout_listing() -> &'static [LayoutRow] {
    todo!("NC-LIB-ABI-009, NC-LIB-ABI-010")
}
