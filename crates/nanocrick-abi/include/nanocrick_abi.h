/*
 * nanocrick_abi.h — Canonical binary contract, ABI version 1.
 *
 * Normative source:   docs/intent/core/abi/abi-design.md
 * Canonical layouts:  crates/nanocrick-abi/copybooks/ (NC*.cpy; copybooks win any disagreement)
 *
 * Rules that hold for every type in this file:
 *   - All multi-byte integers are little-endian two's complement.
 *   - Every byte is named; there is no implicit compiler padding anywhere.
 *   - Envelope and header "_reserved" bytes must be zero when written and are
 *     host-validated when read; data-record payload bytes (64..127) are opaque
 *     to host validation.
 *   - No floating-point fields exist anywhere in the ABI.
 */
#ifndef NANOCRICK_ABI_H
#define NANOCRICK_ABI_H

#include <stdint.h>
#include <stddef.h>

#if defined(__cplusplus)
extern "C" {
#define NC_ALIGN(n) alignas(n)
#else
#define NC_ALIGN(n) _Alignas(n)
#endif

#if (defined(__BYTE_ORDER__) && (__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__)) || \
    defined(_M_X64) || defined(_M_IX86) || defined(_M_ARM64) || defined(__LITTLE_ENDIAN__)
/* Little-endian target verified. */
#else
#error "nanocrick ABI v1 is defined for little-endian targets only"
#endif

/* ------------------------------------------------------------------ */
/* Versions and sizes                                                  */
/* ------------------------------------------------------------------ */
#define NC_ABI_VERSION               1u
#define NC_SAVEPOINT_LAYOUT_VERSION  1u
#define NC_RING_LAYOUT_VERSION       1u

#define NC_WIRE_RECORD_SIZE          128u
#define NC_STATE_SLOT_SIZE           64u
#define NC_SAVEPOINT_HEADER_SIZE     128u
#define NC_SAVEPOINT_HEADER_PAGE     4096u   /* slot region starts here      */
#define NC_SAVEPOINT_CHUNK_SIZE      65536u  /* Merkle leaf = 1024 slots     */
#define NC_SAVEPOINT_SLOTS_PER_CHUNK 1024u
#define NC_SAVEPOINT_HASH_SIZE       32u     /* SHA-256                       */
#define NC_AUDIO_EVENT_SIZE          32u
#define NC_RING_HEADER_SIZE          384u
#define NC_RING_DATA_OFFSET          4096u
#define NC_KEYDIR_ENTRY_SIZE         16u
#define NC_OP_INFO_SIZE              64u
#define NC_OP_CTX_SIZE               24u

/* Magics are defined as on-disk byte sequences. Compare with memcmp(..., 8). */
#define NC_SAVEPOINT_MAGIC  "NCRKSVPT"
#define NC_RING_MAGIC       "NCRKRING"

/* Merkle domain-separation prefixes (one byte, prepended before hashing). */
#define NC_MERKLE_LEAF_PREFIX  0x00u
#define NC_MERKLE_NODE_PREFIX  0x01u

/* ------------------------------------------------------------------ */
/* Control plane: status_flag (wire byte 22)                           */
/* ------------------------------------------------------------------ */
enum nc_status {
    NC_STATUS_INVALID       = 0x00, /* never valid; all-zero memory is poison   */
    NC_STATUS_NORMAL        = 0x01, /* data record                              */
    NC_STATUS_ALERT         = 0x02, /* egress only; rejected on ingress         */
    NC_STATUS_POISON        = 0xEE, /* producer-marked poison                   */
    NC_STATUS_TICK          = 0xFC, /* simulation clock advance, not durable    */
    NC_STATUS_END_OF_STREAM = 0xFE, /* flush, sync, stop reading                */
    NC_STATUS_CHECKPOINT    = 0xFF  /* durable barrier; sequence_id = epoch_id  */
};

/* Data plane: layout_id (wire byte 23) selects the payload REDEFINES. */
enum nc_layout {
    NC_LAYOUT_CONTROL         = 0x00, /* required for TICK / EOS / CHECKPOINT  */
    NC_LAYOUT_FRAUD_AUTH      = 0x01,
    NC_LAYOUT_LOB_ORDER       = 0x02, /* draft — NC-GYM-LOB                    */
    NC_LAYOUT_ECS_COMMAND     = 0x03, /* NC-ZOO                                */
    NC_LAYOUT_CLEARING_AUTH   = 0x04, /* draft — NC-GYM-JOIN                   */
    NC_LAYOUT_CLEARING_SETTLE = 0x05  /* draft — NC-GYM-JOIN                   */
};

/* layout_id 0x80..0xFF: application layouts with an opaque payload (abi-design §7.1). */
#define NC_LAYOUT_APP_FIRST  0x80u
#define NC_LAYOUT_APP_LAST   0xFFu

/* record_flags (wire byte 44) */
#define NC_RECFLAG_CRC_PRESENT   0x01u
#define NC_RECFLAG_DEFINED_MASK  0x01u

/* Dead-letter reason codes (wire bytes 46..47). Validation order is normative
 * (abi-design.md §5): CRC(4) -> status(2,3,1) -> reserved(5) ->
 * control(10,9) | data(6,7,8) -> operators(11,12,13). First failure wins. */
enum nc_dlq_reason {
    NC_DLQ_NONE                = 0,
    NC_DLQ_POISON_MARKED       = 1,
    NC_DLQ_UNKNOWN_STATUS      = 2,
    NC_DLQ_UNEXPECTED_STATUS   = 3,
    NC_DLQ_CRC_MISMATCH        = 4,
    NC_DLQ_RESERVED_NONZERO    = 5,
    NC_DLQ_UNKNOWN_LAYOUT      = 6,
    NC_DLQ_LAYOUT_MISMATCH     = 7,
    NC_DLQ_DOMAIN_OUT_OF_RANGE = 8,
    NC_DLQ_BARRIER_REGRESSION  = 9,
    NC_DLQ_MALFORMED_CONTROL   = 10,
    NC_DLQ_OPERATOR_REJECT     = 11,
    NC_DLQ_OPERATOR_TRAP       = 12,
    NC_DLQ_OPERATOR_PROTOCOL   = 13,
    NC_DLQ_KEYDIR_FULL         = 14  /* [D] key directory (NCKEYDIR.cpy) has no free entry */
};

/* dlq_op_index value for records dead-lettered by host validation. */
#define NC_DLQ_OP_HOST 0xFFu

/* State profiles (savepoint header profile_id). */
enum nc_profile {
    NC_PROFILE_NONE             = 0,
    NC_PROFILE_ACCOUNT          = 1,
    NC_PROFILE_ENTITY           = 2, /* NC-ZOO                               */
    NC_PROFILE_ACCOUNT_WINDOWED = 3, /* draft — rolling 12x u16 time buckets */
    NC_PROFILE_TUBULIN_DIMER    = 4  /* NC-GYM-QUGB dimer configuration      */
};

/* profile_id 0x8000..0xFFFF: application profiles with opaque slot bytes (abi-design §8.1). */
#define NC_PROFILE_APP_FIRST 0x8000u
#define NC_PROFILE_APP_LAST  0xFFFFu

/* ------------------------------------------------------------------ */
/* WireRecord — 128 bytes, two cache lines.  Copybook: NCWIRE.cpy      */
/* Line 0 = envelope (everything the host and hot loops read).         */
/* Line 1 = payload, interpreted by layout_id.                         */
/* ------------------------------------------------------------------ */
typedef struct nc_wire_record {
    NC_ALIGN(64) uint64_t sequence_id; /*   0 data: monotonic seq; CHECKPOINT: epoch_id; TICK: tick_no */
    uint64_t timestamp_ns;             /*   8 event time                                  */
    uint32_t domain_id;                /*  16 dense slot index, < slot_count              */
    uint16_t category_code;            /*  20 layout-specific (MCC, command, msg type)    */
    uint8_t  status_flag;              /*  22 enum nc_status                              */
    uint8_t  layout_id;                /*  23 enum nc_layout                              */
    int64_t  primary_value;            /*  24 layout-specific signed fixed-point          */
    uint64_t secondary_value;          /*  32 layout-specific                             */
    uint32_t record_crc32;             /*  40 CRC-32/ISO-HDLC, bytes 40..43 taken as zero */
    uint8_t  record_flags;             /*  44 NC_RECFLAG_*                                */
    uint8_t  dlq_op_index;             /*  45 zero on ingress; 0xFF host or op index on DLQ */
    uint16_t dlq_reason;               /*  46 zero on ingress; set on DLQ write           */
    uint8_t  op_scratch[16];           /*  48 byte k owned by operator k; zero on ingress */
                                       /*     and zeroed by the host before egress        */
    uint8_t  payload[64];              /*  64 see nc_*_payload_t                          */
} nc_wire_record_t;

/* Payload for NC_LAYOUT_FRAUD_AUTH.
 * Envelope mapping: domain_id = account index, category_code = MCC,
 * primary_value = amount_cents (i64), secondary_value = geo_hash (u64). */
typedef struct nc_fraud_auth_payload {
    uint64_t merchant_id;       /*  0 */
    uint32_t terminal_id;       /*  8 */
    uint16_t currency_numeric;  /* 12 ISO 4217 numeric */
    uint8_t  entry_mode;        /* 14 */
    uint8_t  card_present;      /* 15 0 or 1 */
    uint8_t  _reserved[48];     /* 16 */
} nc_fraud_auth_payload_t;

/* Payload for NC_LAYOUT_LOB_ORDER (draft).
 * Envelope mapping: domain_id = symbol index, category_code = msg type
 * (1 NEW, 2 CANCEL, 3 MODIFY, 4 EXEC_REPORT), primary_value = price_ticks,
 * secondary_value = quantity. */
typedef struct nc_lob_order_payload {
    uint64_t order_id;          /*  0 */
    uint64_t orig_order_id;     /*  8 MODIFY/CANCEL target */
    uint32_t trader_id;         /* 16 */
    uint8_t  side;              /* 20 1 BUY, 2 SELL */
    uint8_t  time_in_force;     /* 21 1 DAY, 2 IOC, 3 FOK */
    uint8_t  order_type;        /* 22 1 LIMIT, 2 MARKET */
    uint8_t  _pad0;             /* 23 */
    uint64_t exec_qty;          /* 24 EXEC_REPORT only */
    int64_t  exec_price_ticks;  /* 32 EXEC_REPORT only */
    uint8_t  _reserved[24];     /* 40 */
} nc_lob_order_payload_t;

/* Payload for NC_LAYOUT_ECS_COMMAND (draft).
 * Envelope mapping: domain_id = entity_id, category_code = command
 * (1 SPAWN, 2 SET_VELOCITY, 3 DAMAGE, 4 DESPAWN, 5 ABILITY, 6 SET_ROTATION),
 * primary_value bytes 24..31 = (i32 a, i32 b), secondary_value = (i32 c, i32 d).
 * The third axis travels in the payload (pos_z_um, vel_z_mm_s). */
enum nc_ecs_command {
    NC_ECS_CMD_SPAWN        = 1,
    NC_ECS_CMD_SET_VELOCITY = 2,
    NC_ECS_CMD_DAMAGE       = 3,
    NC_ECS_CMD_DESPAWN      = 4,
    NC_ECS_CMD_ABILITY      = 5,
    NC_ECS_CMD_SET_ROTATION = 6
};

typedef struct nc_ecs_command_payload {
    uint64_t target_tick;       /*  0 */
    uint32_t player_id;         /*  8 */
    uint32_t target_entity;     /* 12 */
    int32_t  amount;            /* 16 spawn health (SPAWN), damage (DAMAGE), or rotation in
                                 *    mrad (SET_ROTATION); 0 for SET_VELOCITY, DESPAWN, ABILITY */
    uint16_t entity_type;       /* 20 SPAWN only */
    uint16_t anim_state;        /* 22 */
    int32_t  pos_z_um;          /* 24 SPAWN only (altitude, micrometers) */
    int32_t  vel_z_mm_s;        /* 28 SPAWN, SET_VELOCITY */
    uint8_t  _reserved[32];     /* 32 */
} nc_ecs_command_payload_t;

/* Payload for NC_LAYOUT_CLEARING_AUTH / NC_LAYOUT_CLEARING_SETTLE (draft).
 * Envelope mapping: domain_id = merchant index, primary_value = amount_cents,
 * secondary_value = match_key. */
typedef struct nc_clearing_payload {
    uint64_t auth_sequence_id;  /*  0 SETTLE: referenced auth seq, AUTH: 0 */
    uint32_t window_id;         /*  8 */
    uint16_t currency_numeric;  /* 12 */
    uint8_t  _reserved[50];     /* 14 */
} nc_clearing_payload_t;

/* ------------------------------------------------------------------ */
/* StateSlot — 64 bytes, one cache line.  Copybook: NCSTATE.cpy        */
/* ------------------------------------------------------------------ */
typedef struct nc_account_state {         /* NC_PROFILE_ACCOUNT */
    int64_t  total_spend_cents;           /*  0 owner: fraud.spend    */
    uint64_t tx_count;                    /*  8 owner: fraud.velocity */
    uint64_t last_timestamp_ns;           /* 16 owner: fraud.geo      */
    uint64_t last_geo_hash;               /* 24 owner: fraud.geo      */
    uint8_t  risk_flags[3];               /* 32 byte k = rule k, 0|1, sticky */
                                          /*    [0] spend [1] velocity [2] geo */
    uint8_t  _reserved0[5];               /* 35..39 reserved, zero */
    uint8_t  _reserved[24];               /* 40 */
} nc_account_state_t;

typedef struct nc_entity_state {          /* NC_PROFILE_ENTITY (draft) */
    int32_t  pos_x_um;                    /*  0 */
    int32_t  pos_y_um;                    /*  4 */
    int32_t  vel_x_mm_s;                  /*  8 */
    int32_t  vel_y_mm_s;                  /* 12 */
    int32_t  rotation_mrad;               /* 16 */
    int32_t  health;                      /* 20 */
    uint16_t entity_type;                 /* 24 WGSL reads 24..27 as one u32 */
    uint16_t anim_state;                  /* 26 */
    uint32_t state_flags;                 /* 28 bit0 ALIVE, bit1 SHIELDED, bit2 HIT_FLASH */
    uint32_t owner_player_id;             /* 32 */
    uint32_t last_ability_tick;           /* 36 */
    int32_t  pos_z_um;                    /* 40 altitude, micrometers */
    int32_t  vel_z_mm_s;                  /* 44 */
    uint8_t  _reserved[16];               /* 48 */
} nc_entity_state_t;

typedef struct nc_account_windowed_state { /* NC_PROFILE_ACCOUNT_WINDOWED (draft) */
    int64_t  total_spend_cents;           /*  0 owner: fraud.spend               */
    uint64_t tx_count;                    /*  8 owner: fraud.velocity            */
    uint64_t last_timestamp_ns;           /* 16 owner: fraud.geo                 */
    uint64_t last_geo_hash;               /* 24 owner: fraud.geo                 */
    uint8_t  risk_flags[3];               /* 32..34 [0] spend [1] velocity [2] geo */
    uint8_t  window_head[2];              /* 35..36 u16 LE ring head index       */
    uint8_t  _reserved0[3];               /* 37..39 reserved, zero               */
    uint16_t window_buckets[12];          /* 40..63 12 x u16 rolling buckets     */
} nc_account_windowed_state_t;

typedef struct nc_tubulin_dimer_state { /* NC_PROFILE_TUBULIN_DIMER (NC-GYM-QUGB) */
    uint64_t disorder_seed;               /*  0 static-disorder seed              */
    uint32_t frame_index;                 /*  8 MD frame 0..3099, 0xFFFFFFFF = 1JFF */
    uint8_t  site_present[8];             /* 12 Trp1..Trp8: 1 present, 0 removed  */
    uint8_t  dimer_flags;                 /* 20 bit0 added pocket Trp; bits1-7 0  */
    uint8_t  _reserved[43];               /* 21 reserved, zero                    */
} nc_tubulin_dimer_state_t;

typedef union nc_state_slot {
    NC_ALIGN(64) uint8_t bytes[64];
    nc_account_state_t          account;
    nc_entity_state_t           entity;
    nc_account_windowed_state_t account_windowed;
    nc_tubulin_dimer_state_t    tubulin_dimer;
} nc_state_slot_t;

/* ------------------------------------------------------------------ */
/* SavepointHeader — 128 bytes at file offset 0.  Copybook: NCSVPT.cpy */
/* Only deterministic fields: no wall clock, host, pid or runtime id.   */
/* ------------------------------------------------------------------ */
typedef struct nc_savepoint_header {
    NC_ALIGN(64) uint8_t magic[8];        /*   0 "NCRKSVPT"                 */
    uint16_t layout_version;              /*   8 = 1                        */
    uint16_t header_size;                 /*  10 = 128                      */
    uint16_t slot_size;                   /*  12 = 64                       */
    uint16_t profile_id;                  /*  14 enum nc_profile            */
    uint32_t chunk_size;                  /*  16 = 65536                    */
    uint32_t chunk_count;                 /*  20 = ceil(slot_count*64/65536)*/
    uint64_t slot_count;                  /*  24                            */
    uint64_t epoch_id;                    /*  32 last committed epoch       */
    uint64_t ingress_record_offset;       /*  40 records consumed           */
    uint64_t egress_record_offset;        /*  48 records durable in egress  */
    uint64_t dlq_record_offset;           /*  56 records durable in DLQ     */
    uint8_t  state_root[32];              /*  64 Merkle root (SHA-256)      */
    uint64_t barrier_timestamp_ns;        /*  96 timestamp_ns of barrier    */
    uint64_t slab_write_offset;           /* 104 committed sidecar slab len */
    uint8_t  _reserved[12];               /* 112                            */
    uint32_t header_crc32;                /* 124 CRC-32/ISO-HDLC of 0..123  */
} nc_savepoint_header_t;

/* Merkle trailer entry — 32 bytes.  Copybook: NCSVPT.cpy (NC-SAVEPOINT-MERKLE-LEAF) */
typedef struct nc_merkle_leaf {
    uint8_t  chunk_hash[32];              /*  0 SHA-256(0x00 || chunk bytes) */
} nc_merkle_leaf_t;

/* ------------------------------------------------------------------ */
/* AudioEventRecord — 32 bytes (draft, NC-ZOO).  Copybook: NCAUDIO.cpy */
/* ------------------------------------------------------------------ */
typedef struct nc_audio_event {
    NC_ALIGN(32) uint64_t tick_id;        /*  0 */
    int32_t  pos_x_mm;                    /*  8 */
    int32_t  pos_y_mm;                    /* 12 */
    uint16_t sound_patch_id;              /* 16 */
    int16_t  pitch_offset_cents;          /* 18 -1200..+1200 */
    int16_t  gain_milli_db;               /* 20 */
    uint16_t flags;                       /* 22 bit0 LOOP, bit1 SPATIAL, bit2 INTERRUPT */
    uint32_t source_entity_id;            /* 24 */
    int32_t  pos_z_mm;                    /* 28 */
} nc_audio_event_t;

/* ------------------------------------------------------------------ */
/* RingHeader — 384 bytes at offset 0 of a cross-process shared-memory */
/* SPSC ring (in-process stage rings do not use this header).          */
/* Records start at NC_RING_DATA_OFFSET. Copybook: NCRING.cpy          */
/* Cursors are separated by 128 bytes so the adjacent-line prefetcher  */
/* never pairs them. Access cursors with acquire/release atomics only. */
/* ------------------------------------------------------------------ */
typedef struct nc_ring_header {
    NC_ALIGN(128) uint8_t magic[8];       /*   0 "NCRKRING"                 */
    uint16_t layout_version;              /*   8 = 1                        */
    uint16_t record_size;                 /*  10 128 (wire) or 32 (audio)   */
    uint32_t _reserved0;                  /*  12                            */
    uint64_t capacity;                    /*  16 records, power of two      */
    uint8_t  _reserved1[104];             /*  24                            */
    uint64_t producer_cursor;             /* 128 total records published    */
    uint8_t  _pad_producer[120];          /* 136                            */
    uint64_t consumer_cursor;             /* 256 total records consumed     */
    uint8_t  _pad_consumer[120];          /* 264                            */
} nc_ring_header_t;

/* ------------------------------------------------------------------ */
/* KeyDirEntry — 16 bytes (draft): sparse external key -> dense slot.  */
/* ------------------------------------------------------------------ */
typedef struct nc_keydir_entry {
    uint64_t external_key;                /*  0 */
    uint32_t slot_index;                  /*  8 */
    uint32_t state;                       /* 12 0 EMPTY, 1 OCCUPIED */
} nc_keydir_entry_t;

/* ------------------------------------------------------------------ */
/* Operator ABI (Tier 1 native; Tier 2 wasm guests mirror it)          */
/* ------------------------------------------------------------------ */
enum nc_verdict {
    NC_VERDICT_PASS   = 0, /* continue to next operator; at chain end: not emitted */
    NC_VERDICT_EMIT   = 1, /* last operator only: write to egress                  */
    NC_VERDICT_DROP   = 2, /* stop processing; not emitted; state changes kept     */
    NC_VERDICT_REJECT = 3  /* first operator only, before any slot/scratch write   */
};

/* Algebra flags declared by an operator (nc_op_info_t.algebra_flags). */
#define NC_ALG_ASSOCIATIVE  0x01u /* per-key fold is associative (GPU replay eligible) */
#define NC_ALG_COMMUTATIVE  0x02u /* per-key order does not matter                     */
#define NC_ALG_STICKY_ONLY  0x04u /* every byte this operator owns that shares an 8-byte
                                   * word with another operator's owned byte is a sticky
                                   * 0->1 flag                                         */

typedef struct nc_op_info {
    uint32_t abi_version;          /*  0 = NC_ABI_VERSION                         */
    uint8_t  layout_id;            /*  4 accepted wire layout                     */
    uint8_t  _pad0;                /*  5                                          */
    uint16_t profile_id;           /*  6 required state profile                   */
    uint64_t owned_slot_bytes;     /*  8 bit i = may write slot byte i            */
    uint32_t algebra_flags;        /* 16 NC_ALG_*                                  */
    uint32_t owned_scratch_bytes;  /* 20 bit i = may write op_scratch[i]          */
    char     name[32];             /* 24 NUL-padded ASCII, e.g. "fraud.spend"     */
    uint8_t  _reserved[8];         /* 56                                          */
} nc_op_info_t;

typedef struct nc_op_ctx {
    uint64_t epoch_id;             /*  0 last committed epoch                     */
    uint32_t op_index;             /*  8 position in the operator chain           */
    uint32_t op_count;             /* 12 chain length                             */
    uint32_t abi_version;          /* 16                                          */
    uint32_t _reserved;            /* 20                                          */
} nc_op_ctx_t;

/*
 * Exports required of every Tier-1 operator library (one operator per library,
 * or prefixed exports nc_op_<name>_* when several share a library):
 *
 *   uint32_t            nc_op_abi_version(void);
 *   const nc_op_info_t* nc_op_info(void);
 *   uint8_t             nc_op_apply(const nc_op_ctx_t* ctx,
 *                                   nc_wire_record_t*  rec,
 *                                   nc_state_slot_t*   slot);
 *   uint32_t            nc_op_apply_batch(const nc_op_ctx_t*      ctx,
 *                                         nc_wire_record_t*       recs,
 *                                         nc_state_slot_t* const* slots,
 *                                         uint8_t*                verdicts,
 *                                         uint32_t                n);
 *
 * Batch contract: n must be >= 1. Records are processed strictly in index
 * order; slots[i] may equal slots[j] for i != j and later records must observe
 * earlier writes. verdicts is in/out: operator j > 0 skips any record whose
 * incoming verdicts[i] != NC_VERDICT_PASS and leaves verdicts[i] unchanged.
 * nc_op_apply_batch writes verdicts[0..m-1], stops immediately at the first
 * REJECT or protocol failure, and returns m (1..n) INCLUDING the failing
 * record at verdicts[m-1] (m == n does not imply success, so the host always
 * checks verdicts[m-1] and resumes at recs + m).
 * NC_VERDICT_REJECT is valid only at op_index == 0 and must be returned before
 * any write to slot or op_scratch (the host performs no restore on REJECT).
 * Any Tier-1 protocol violation is fatal (exit 70, NC-E-OPERATOR-PROTOCOL);
 * a panic or trap inside a Tier-1 operator is fatal (exit 70, NC-E-OPERATOR-TRAP).
 * Verdicts are uint8_t everywhere; a value outside 0..3 is a protocol violation.
 * Operators must not allocate, block, perform I/O, read clocks, use floating
 * point, keep mutable global state, or touch memory outside rec, slot and
 * their own read-only constants.
 */
uint32_t            nc_op_abi_version(void);
const nc_op_info_t* nc_op_info(void);
uint8_t             nc_op_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot);
uint32_t            nc_op_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                      nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n);

/* ------------------------------------------------------------------ */
/* Static layout checks                                                */
/* ------------------------------------------------------------------ */
#if !defined(__cplusplus)
#define NC_ASSERT_SIZE(T, n)      _Static_assert(sizeof(T) == (n), #T " size")
#define NC_ASSERT_OFF(T, f, n)    _Static_assert(offsetof(T, f) == (n), #T "." #f " offset")
#else
#define NC_ASSERT_SIZE(T, n)      static_assert(sizeof(T) == (n), #T " size")
#define NC_ASSERT_OFF(T, f, n)    static_assert(offsetof(T, f) == (n), #T "." #f " offset")
#endif

NC_ASSERT_SIZE(nc_wire_record_t, 128);
NC_ASSERT_OFF(nc_wire_record_t, timestamp_ns, 8);
NC_ASSERT_OFF(nc_wire_record_t, domain_id, 16);
NC_ASSERT_OFF(nc_wire_record_t, category_code, 20);
NC_ASSERT_OFF(nc_wire_record_t, status_flag, 22);
NC_ASSERT_OFF(nc_wire_record_t, layout_id, 23);
NC_ASSERT_OFF(nc_wire_record_t, primary_value, 24);
NC_ASSERT_OFF(nc_wire_record_t, secondary_value, 32);
NC_ASSERT_OFF(nc_wire_record_t, record_crc32, 40);
NC_ASSERT_OFF(nc_wire_record_t, record_flags, 44);
NC_ASSERT_OFF(nc_wire_record_t, dlq_op_index, 45);
NC_ASSERT_OFF(nc_wire_record_t, dlq_reason, 46);
NC_ASSERT_OFF(nc_wire_record_t, op_scratch, 48);
NC_ASSERT_OFF(nc_wire_record_t, payload, 64);
NC_ASSERT_SIZE(nc_fraud_auth_payload_t, 64);
NC_ASSERT_SIZE(nc_lob_order_payload_t, 64);
NC_ASSERT_OFF(nc_lob_order_payload_t, exec_qty, 24);
NC_ASSERT_SIZE(nc_ecs_command_payload_t, 64);
NC_ASSERT_OFF(nc_ecs_command_payload_t, pos_z_um, 24);
NC_ASSERT_OFF(nc_ecs_command_payload_t, vel_z_mm_s, 28);
NC_ASSERT_SIZE(nc_clearing_payload_t, 64);
NC_ASSERT_SIZE(nc_account_state_t, 64);
NC_ASSERT_OFF(nc_account_state_t, risk_flags, 32);
NC_ASSERT_OFF(nc_account_state_t, _reserved0, 35);
NC_ASSERT_SIZE(nc_tubulin_dimer_state_t, 64);
NC_ASSERT_OFF(nc_tubulin_dimer_state_t, frame_index, 8);
NC_ASSERT_OFF(nc_tubulin_dimer_state_t, site_present, 12);
NC_ASSERT_OFF(nc_tubulin_dimer_state_t, dimer_flags, 20);
NC_ASSERT_SIZE(nc_entity_state_t, 64);
NC_ASSERT_OFF(nc_entity_state_t, state_flags, 28);
NC_ASSERT_OFF(nc_entity_state_t, last_ability_tick, 36);
NC_ASSERT_OFF(nc_entity_state_t, pos_z_um, 40);
NC_ASSERT_OFF(nc_entity_state_t, vel_z_mm_s, 44);
NC_ASSERT_SIZE(nc_account_windowed_state_t, 64);
NC_ASSERT_OFF(nc_account_windowed_state_t, window_head, 35);
NC_ASSERT_OFF(nc_account_windowed_state_t, _reserved0, 37);
NC_ASSERT_OFF(nc_account_windowed_state_t, window_buckets, 40);
NC_ASSERT_SIZE(nc_state_slot_t, 64);
NC_ASSERT_SIZE(nc_savepoint_header_t, 128);
NC_ASSERT_OFF(nc_savepoint_header_t, chunk_count, 20);
NC_ASSERT_OFF(nc_savepoint_header_t, slot_count, 24);
NC_ASSERT_OFF(nc_savepoint_header_t, dlq_record_offset, 56);
NC_ASSERT_OFF(nc_savepoint_header_t, state_root, 64);
NC_ASSERT_OFF(nc_savepoint_header_t, barrier_timestamp_ns, 96);
NC_ASSERT_OFF(nc_savepoint_header_t, slab_write_offset, 104);
NC_ASSERT_OFF(nc_savepoint_header_t, header_crc32, 124);
NC_ASSERT_SIZE(nc_audio_event_t, 32);
NC_ASSERT_OFF(nc_audio_event_t, source_entity_id, 24);
NC_ASSERT_OFF(nc_audio_event_t, pos_z_mm, 28);
NC_ASSERT_SIZE(nc_ring_header_t, 384);
NC_ASSERT_OFF(nc_ring_header_t, producer_cursor, 128);
NC_ASSERT_OFF(nc_ring_header_t, consumer_cursor, 256);
NC_ASSERT_SIZE(nc_keydir_entry_t, 16);
NC_ASSERT_SIZE(nc_op_info_t, 64);
NC_ASSERT_OFF(nc_op_info_t, owned_slot_bytes, 8);
NC_ASSERT_OFF(nc_op_info_t, name, 24);
NC_ASSERT_SIZE(nc_op_ctx_t, 24);

#if defined(__cplusplus)
}
#endif
#endif /* NANOCRICK_ABI_H */
