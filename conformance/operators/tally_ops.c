/*
 * Tier-1 C ABI implementation of the conformance application chain (conformance-design §3.4):
 * tally.count and tally.limit over the application layout 0x80 and the application profile
 * 0x8000, exported as nc_op_tally_<op>_{abi_version,info,apply,apply_batch}.
 *
 * @spec NC-DST-CONF-030, NC-DST-CONF-031, NC-DST-CONF-032, NC-CORE-ABI-050, NC-CORE-ABI-055
 *
 * The slot and payload fields are the application's own (no copybook defines them), so they are
 * read and written with memcpy at their byte offsets: two of them are unaligned (payload offset 5,
 * slot offset 21). Wrapping arithmetic is done in uint64_t, so no signed overflow occurs; the
 * signed `sum` is stored as its two's-complement bytes. Little-endian only (nanocrick_abi.h
 * refuses big-endian targets). No allocation, I/O, clocks, floating point or mutable global state.
 */
#include <string.h>

#include "nanocrick_abi.h"

#define NC_DECLARE_OP(p)                                                                       \
    uint32_t            nc_op_##p##_abi_version(void);                                         \
    const nc_op_info_t* nc_op_##p##_info(void);                                                \
    uint8_t             nc_op_##p##_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec,       \
                                          nc_state_slot_t* slot);                              \
    uint32_t            nc_op_##p##_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs, \
                                                nc_state_slot_t* const* slots, uint8_t* verdicts, \
                                                uint32_t n);
NC_DECLARE_OP(tally_count)
NC_DECLARE_OP(tally_limit)

#define TALLY_LAYOUT   0x80u   /* application layout TALLY_EVENT */
#define TALLY_PROFILE  0x8000u /* application profile TALLY     */
#define SUM_THRESHOLD  10000LL /* op_scratch[0] = 1 strictly above */
#define UNITS_ALERT    65000u  /* EMIT at or above              */

/* Slot offsets (profile 0x8000). */
#define S_COUNT     0
#define S_SUM       8
#define S_MAX_UNITS 16
#define S_OVER      20
#define S_LAST_TAG  21
/* Payload offsets (layout 0x80). */
#define P_UNITS     0
#define P_TAG       5

/* ---------------------------------------------------------------- batch loop */

typedef uint8_t (*nc_apply_fn)(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot);

/* 1 if verdict v returned by operator ctx->op_index is a protocol failure. */
static int protocol_failure(const nc_op_ctx_t* ctx, uint8_t v) {
    switch (v) {
    case NC_VERDICT_PASS:
    case NC_VERDICT_DROP:
        return 0;
    case NC_VERDICT_EMIT:
        return ctx->op_index + 1u != ctx->op_count;
    case NC_VERDICT_REJECT:
        return ctx->op_index != 0u;
    default:
        return 1;
    }
}

/* The batch contract of nanocrick_abi.h, as in fraud_ops.c. */
static uint32_t apply_batch(nc_apply_fn apply, const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                            nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    for (uint32_t i = 0; i < n; i++) {
        if (ctx->op_index > 0u && verdicts[i] != NC_VERDICT_PASS) {
            continue;
        }
        uint8_t v = apply(ctx, &recs[i], slots[i]);
        verdicts[i] = v;
        if (v == NC_VERDICT_REJECT || protocol_failure(ctx, v)) {
            return i + 1u;
        }
    }
    return n;
}

#define NC_INFO(sym, op_name, slot_mask, scratch_mask, alg)                          \
    static const nc_op_info_t sym = {                                               \
        NC_ABI_VERSION, TALLY_LAYOUT, 0, TALLY_PROFILE, (slot_mask), (alg), (scratch_mask), \
        op_name, {0}}

static uint64_t get_u64(const uint8_t* b, size_t off) {
    uint64_t v;
    memcpy(&v, b + off, sizeof v);
    return v;
}
static void put_u64(uint8_t* b, size_t off, uint64_t v) { memcpy(b + off, &v, sizeof v); }

/* -------------------------------------------------- operator 0: tally.count */

NC_INFO(COUNT_INFO, "tally.count", 0x000000000000FFFFull, 0x1u, NC_ALG_ASSOCIATIVE | NC_ALG_COMMUTATIVE);

uint32_t nc_op_tally_count_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_tally_count_info(void) { return &COUNT_INFO; }

uint8_t nc_op_tally_count_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) {
    (void)ctx;
    if (rec->category_code == 0) {
        return NC_VERDICT_REJECT; /* before any write */
    }
    uint8_t* s = slot->bytes;
    put_u64(s, S_COUNT, get_u64(s, S_COUNT) + 1u);
    uint64_t sum = get_u64(s, S_SUM) + (uint64_t)rec->primary_value; /* wrapping i64 add */
    put_u64(s, S_SUM, sum);
    /* Two's-complement comparison without converting an out-of-range value to int64_t. */
    int over = (sum >> 63) == 0 && sum > (uint64_t)SUM_THRESHOLD;
    rec->op_scratch[0] = over ? 1u : 0u;
    return rec->category_code == 2 ? NC_VERDICT_DROP : NC_VERDICT_PASS;
}

uint32_t nc_op_tally_count_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                       nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    return apply_batch(nc_op_tally_count_apply, ctx, recs, slots, verdicts, n);
}

/* -------------------------------------------------- operator 1: tally.limit */

NC_INFO(LIMIT_INFO, "tally.limit", 0x00000000007F0000ull, 0x0u, 0u);

uint32_t nc_op_tally_limit_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_tally_limit_info(void) { return &LIMIT_INFO; }

uint8_t nc_op_tally_limit_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) {
    (void)ctx;
    uint8_t* s = slot->bytes;
    uint32_t units, max_units;
    memcpy(&units, rec->payload + P_UNITS, sizeof units);
    memcpy(&max_units, s + S_MAX_UNITS, sizeof max_units);
    if (units > max_units) {
        memcpy(s + S_MAX_UNITS, &units, sizeof units);
    }
    memcpy(s + S_LAST_TAG, rec->payload + P_TAG, 2); /* u16, copied as its two bytes */
    if (rec->op_scratch[0] == 1u && s[S_OVER] == 0u) {
        s[S_OVER] = 1u;
        return NC_VERDICT_EMIT;
    }
    return units >= UNITS_ALERT ? NC_VERDICT_EMIT : NC_VERDICT_PASS;
}

uint32_t nc_op_tally_limit_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                       nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    return apply_batch(nc_op_tally_limit_apply, ctx, recs, slots, verdicts, n);
}
