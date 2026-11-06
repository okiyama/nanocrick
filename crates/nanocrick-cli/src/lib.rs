//! The `nc-rust` host runtime CLI and the native Rust reference fraud operators.

/// Native Rust implementations of the `NC-DST-CONF` reference fraud chain.
pub mod fraud {
    use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
    use nc_core::pipeline::{Algebra, OpInfo, Operator, SlotRef, Verdict, EMIT, PASS, REJECT};

    /// Amount in cents above which the spend rule flags (strictly greater).
    const SPEND_LIMIT: i64 = 500_000;
    /// Transaction count above which the velocity rule flags (strictly greater).
    const VELOCITY_LIMIT: u64 = 25;
    /// Geo-jump window in nanoseconds (strictly less).
    const GEO_WINDOW_NS: u64 = 60_000_000_000;

    fn info(name: &'static str, owned_slot_bytes: u64, owned_scratch_bytes: u32, algebra: Algebra) -> OpInfo {
        OpInfo { name, abi_version: NC_ABI_VERSION, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, owned_slot_bytes, owned_scratch_bytes, algebra }
    }

    const COMMUTATIVE_STICKY: Algebra = Algebra { associative: true, commutative: true, sticky_only: true };

    struct Spend;
    impl Operator for Spend {
        fn info(&self) -> OpInfo {
            info("fraud.spend", 0x0000_0001_0000_00FF, 0x1, COMMUTATIVE_STICKY)
        }
        // @spec NC-DST-CONF-003, NC-DST-CONF-004
        fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            if rec.timestamp_ns == 0 {
                return REJECT;
            }
            let a = slot.account();
            a.set_total_spend_cents(a.total_spend_cents().wrapping_add(rec.primary_value));
            if rec.primary_value > SPEND_LIMIT {
                a.set_risk_flag(0, 1);
            }
            rec.op_scratch[0] = a.risk_flag(0);
            PASS
        }
    }

    struct Velocity;
    impl Operator for Velocity {
        fn info(&self) -> OpInfo {
            info("fraud.velocity", 0x0000_0002_0000_FF00, 0x2, COMMUTATIVE_STICKY)
        }
        // @spec NC-DST-CONF-005
        fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            let a = slot.account();
            let n = a.tx_count().wrapping_add(1);
            a.set_tx_count(n);
            if n > VELOCITY_LIMIT {
                a.set_risk_flag(1, 1);
            }
            rec.op_scratch[1] = a.risk_flag(1);
            PASS
        }
    }

    struct Geo;
    impl Operator for Geo {
        fn info(&self) -> OpInfo {
            info("fraud.geo", 0x0000_0004_FFFF_0000, 0x0, Algebra { associative: false, commutative: false, sticky_only: true })
        }
        // @spec NC-DST-CONF-006, NC-DST-CONF-007, NC-DST-CONF-008
        fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            let a = slot.account();
            let last_ts = a.last_timestamp_ns();
            let seen = last_ts != 0;
            let late = seen && rec.timestamp_ns < last_ts;
            if seen && !late && rec.secondary_value != a.last_geo_hash() && rec.timestamp_ns.wrapping_sub(last_ts) < GEO_WINDOW_NS {
                a.set_risk_flag(2, 1);
            }
            if !late {
                a.set_last_timestamp_ns(rec.timestamp_ns);
                a.set_last_geo_hash(rec.secondary_value);
            }
            if rec.op_scratch[0] | rec.op_scratch[1] | a.risk_flag(2) != 0 {
                EMIT
            } else {
                PASS
            }
        }
    }

    /// `fraud.spend` (operator 0).
    // @spec NC-DST-CONF-002
    pub fn spend() -> Box<dyn Operator> {
        Box::new(Spend)
    }
    /// `fraud.velocity` (operator 1).
    // @spec NC-DST-CONF-002
    pub fn velocity() -> Box<dyn Operator> {
        Box::new(Velocity)
    }
    /// `fraud.geo` (operator 2).
    // @spec NC-DST-CONF-002
    pub fn geo() -> Box<dyn Operator> {
        Box::new(Geo)
    }
    /// Looks up a reference operator by its `--operators` name.
    pub fn by_name(name: &str) -> Option<Box<dyn Operator>> {
        match name {
            "fraud.spend" => Some(spend()),
            "fraud.velocity" => Some(velocity()),
            "fraud.geo" => Some(geo()),
            _ => None,
        }
    }
}

/// Native Rust implementations of the `NC-DST-CONF` application chain (conformance-design §3.4):
/// `tally.count` and `tally.limit` over the application layout `0x80` and the application profile
/// `0x8000`, written as a program would write its own operators.
pub mod tally {
    use nc_core::nc_abi::{OpCtx, WireRecord, NC_ABI_VERSION};
    use nc_core::pipeline::{Algebra, OpInfo, Operator, SlotRef, Verdict, DROP, EMIT, PASS, REJECT};

    /// The application layout of the tally records (`TALLY_EVENT`).
    pub const LAYOUT: u8 = 0x80;
    /// The application profile of the tally slots (`TALLY`).
    pub const PROFILE: u16 = 0x8000;
    /// `op_scratch[0]` is set when the key's `sum` is strictly above this.
    const SUM_THRESHOLD: i64 = 10_000;
    /// `tally.limit` emits a record whose `units` are at or above this.
    const UNITS_ALERT: u32 = 65_000;

    // Slot offsets (profile 0x8000) and payload offsets (layout 0x80).
    const COUNT: usize = 0;
    const SUM: usize = 8;
    const MAX_UNITS: usize = 16;
    const OVER: usize = 20;
    const LAST_TAG: usize = 21;
    const UNITS: usize = 0;
    const TAG: usize = 5;

    fn info(name: &'static str, owned_slot_bytes: u64, owned_scratch_bytes: u32, algebra: Algebra) -> OpInfo {
        OpInfo { name, abi_version: NC_ABI_VERSION, layout_id: LAYOUT, profile_id: PROFILE, owned_slot_bytes, owned_scratch_bytes, algebra }
    }

    struct Count;
    impl Operator for Count {
        fn info(&self) -> OpInfo {
            info("tally.count", 0x0000_0000_0000_FFFF, 0x1, Algebra { associative: true, commutative: true, sticky_only: false })
        }
        // @spec NC-DST-CONF-031
        fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            if rec.category_code == 0 {
                return REJECT;
            }
            slot.set_u64(COUNT, slot.get_u64(COUNT).wrapping_add(1));
            let sum = slot.get_i64(SUM).wrapping_add(rec.primary_value);
            slot.set_i64(SUM, sum);
            rec.op_scratch[0] = u8::from(sum > SUM_THRESHOLD);
            if rec.category_code == 2 {
                DROP
            } else {
                PASS
            }
        }
    }

    struct Limit;
    impl Operator for Limit {
        fn info(&self) -> OpInfo {
            info("tally.limit", 0x0000_0000_007F_0000, 0x0, Algebra::default())
        }
        // @spec NC-DST-CONF-032
        fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            let units = rec.payload_u32(UNITS);
            if units > slot.get_u32(MAX_UNITS) {
                slot.set_u32(MAX_UNITS, units);
            }
            slot.set_u16(LAST_TAG, rec.payload_u16(TAG));
            if rec.op_scratch[0] == 1 && slot.get_u8(OVER) == 0 {
                slot.set_u8(OVER, 1);
                EMIT
            } else if units >= UNITS_ALERT {
                EMIT
            } else {
                PASS
            }
        }
    }

    /// `tally.count` (operator 0).
    // @spec NC-DST-CONF-030
    pub fn count() -> Box<dyn Operator> {
        Box::new(Count)
    }
    /// `tally.limit` (operator 1).
    // @spec NC-DST-CONF-030
    pub fn limit() -> Box<dyn Operator> {
        Box::new(Limit)
    }
    /// Looks up a tally operator by its `--operators` name.
    pub fn by_name(name: &str) -> Option<Box<dyn Operator>> {
        match name {
            "tally.count" => Some(count()),
            "tally.limit" => Some(limit()),
            _ => None,
        }
    }
}

mod cli;
mod ffi;

/// The operator `name` (a reference fraud or tally operator) in its native form, or with `c_ffi`
/// its Tier-1 C form from the statically linked reference library; `None` for an unknown name.
pub fn operator_by_name(name: &str, c_ffi: bool) -> Option<Box<dyn nc_core::pipeline::Operator>> {
    if c_ffi {
        ffi::by_name(name)
    } else {
        fraud::by_name(name).or_else(|| tally::by_name(name))
    }
}

/// Runs the CLI with `args` (without the program name) and returns the process exit code.
// @spec NC-CORE-RT-040, NC-CORE-RT-041, NC-CORE-RT-043
pub fn main_with_args(args: &[String]) -> i32 {
    cli::main_with_args(args)
}

/// Runs the CLI with the arguments as the OS passed them (without the program name); an argument
/// that is not valid UTF-8 is a usage error (exit 64). Returns the process exit code.
// @spec NC-CORE-RT-041
pub fn main_with_os_args(args: &[std::ffi::OsString]) -> i32 {
    cli::main_with_os_args(args)
}
