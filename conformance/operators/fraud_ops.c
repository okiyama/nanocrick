/*
 * Tier-1 C ABI reference implementation of the NC-DST-CONF fraud chain
 * (conformance-design §3): fraud.spend, fraud.velocity, fraud.geo, exported
 * with the prefixed names nc_op_fraud_<op>_{abi_version,info,apply,apply_batch}.
 *
 * @spec NC-DST-CONF-002, NC-DST-CONF-003, NC-DST-CONF-004, NC-DST-CONF-005, NC-DST-CONF-006, NC-DST-CONF-007, NC-DST-CONF-008, NC-CORE-ABI-050, NC-CORE-ABI-055
 *
 * Integer semantics: additions are done in unsigned arithmetic and converted back,
 * giving two's-complement wrapping without signed-overflow UB. Little-endian only
 * (nanocrick_abi.h refuses big-endian targets). No allocation, I/O, clocks,
 * floating point or mutable global state.
 */
#include "nanocrick_abi.h"

/* Prefixed Tier-1 exports (abi-design §9): nc_op_<name>_* with '.' replaced by '_'. */
#define NC_DECLARE_OP(p)                                                                       \
    uint32_t            nc_op_##p##_abi_version(void);                                         \
    const nc_op_info_t* nc_op_##p##_info(void);                                                \
    uint8_t             nc_op_##p##_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec,       \
                                          nc_state_slot_t* slot);                              \
    uint32_t            nc_op_##p##_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs, \
                                                nc_state_slot_t* const* slots, uint8_t* verdicts, \
                                                uint32_t n);
NC_DECLARE_OP(fraud_spend)
NC_DECLARE_OP(fraud_velocity)
NC_DECLARE_OP(fraud_geo)

#define SPEND_LIMIT     500000LL            /* cents; flag strictly above      */
#define VELOCITY_LIMIT  25ull               /* transactions; flag strictly above */
#define GEO_WINDOW_NS   60000000000ull      /* flag strictly below             */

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

/* The batch contract of nanocrick_abi.h: in index order; operator j > 0 skips
 * records whose incoming verdict is not PASS and leaves it unchanged; stops at the
 * first REJECT or protocol failure and returns m (1..n) including it. */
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
    return n; /* n == 0 violates the contract; the host treats m == 0 as a failure */
}

#define NC_INFO(sym, op_name, slot_mask, scratch_mask, alg)                        \
    static const nc_op_info_t sym = {                                             \
        NC_ABI_VERSION, NC_LAYOUT_FRAUD_AUTH, 0, NC_PROFILE_ACCOUNT, (slot_mask), \
        (alg), (scratch_mask), op_name, {0}}

/* ------------------------------------------------------- operator 0: spend */

NC_INFO(SPEND_INFO, "fraud.spend", 0x00000001000000FFull, 0x1u,
        NC_ALG_ASSOCIATIVE | NC_ALG_COMMUTATIVE | NC_ALG_STICKY_ONLY);

uint32_t nc_op_fraud_spend_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_fraud_spend_info(void) { return &SPEND_INFO; }

uint8_t nc_op_fraud_spend_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) {
    (void)ctx;
    nc_account_state_t* a = &slot->account;
    if (rec->timestamp_ns == 0u) {
        return NC_VERDICT_REJECT; /* before any slot or scratch write */
    }
    a->total_spend_cents = (int64_t)((uint64_t)a->total_spend_cents + (uint64_t)rec->primary_value);
    if (rec->primary_value > SPEND_LIMIT) {
        a->risk_flags[0] = 1u;
    }
    rec->op_scratch[0] = a->risk_flags[0];
    return NC_VERDICT_PASS;
}

uint32_t nc_op_fraud_spend_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                       nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    return apply_batch(nc_op_fraud_spend_apply, ctx, recs, slots, verdicts, n);
}

/* ---------------------------------------------------- operator 1: velocity */

NC_INFO(VELOCITY_INFO, "fraud.velocity", 0x000000020000FF00ull, 0x2u,
        NC_ALG_ASSOCIATIVE | NC_ALG_COMMUTATIVE | NC_ALG_STICKY_ONLY);

uint32_t nc_op_fraud_velocity_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_fraud_velocity_info(void) { return &VELOCITY_INFO; }

uint8_t nc_op_fraud_velocity_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) {
    (void)ctx;
    nc_account_state_t* a = &slot->account;
    a->tx_count = a->tx_count + 1u; /* unsigned: wraps */
    if (a->tx_count > VELOCITY_LIMIT) {
        a->risk_flags[1] = 1u;
    }
    rec->op_scratch[1] = a->risk_flags[1];
    return NC_VERDICT_PASS;
}

uint32_t nc_op_fraud_velocity_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                          nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    return apply_batch(nc_op_fraud_velocity_apply, ctx, recs, slots, verdicts, n);
}

/* --------------------------------------------------------- operator 2: geo */

NC_INFO(GEO_INFO, "fraud.geo", 0x00000004FFFF0000ull, 0x0u, NC_ALG_STICKY_ONLY);

uint32_t nc_op_fraud_geo_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_fraud_geo_info(void) { return &GEO_INFO; }

uint8_t nc_op_fraud_geo_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) {
    (void)ctx;
    nc_account_state_t* a = &slot->account;
    uint64_t last_ts = a->last_timestamp_ns;
    int seen = last_ts != 0u;
    int late = seen && rec->timestamp_ns < last_ts;
    if (seen && !late && rec->secondary_value != a->last_geo_hash &&
        rec->timestamp_ns - last_ts < GEO_WINDOW_NS) {
        a->risk_flags[2] = 1u;
    }
    if (!late) {
        a->last_timestamp_ns = rec->timestamp_ns;
        a->last_geo_hash = rec->secondary_value;
    }
    if ((rec->op_scratch[0] | rec->op_scratch[1] | a->risk_flags[2]) != 0u) {
        return NC_VERDICT_EMIT;
    }
    return NC_VERDICT_PASS;
}

uint32_t nc_op_fraud_geo_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                     nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) {
    return apply_batch(nc_op_fraud_geo_apply, ctx, recs, slots, verdicts, n);
}
