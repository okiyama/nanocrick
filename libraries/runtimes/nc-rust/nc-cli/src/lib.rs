//! The `nc-rust` host runtime CLI and the native Rust reference fraud operators.

/// Native Rust implementations of the `NC-LIB-CONF` reference fraud chain.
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
        // @spec NC-LIB-CONF-003, NC-LIB-CONF-004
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
        // @spec NC-LIB-CONF-005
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
        // @spec NC-LIB-CONF-006, NC-LIB-CONF-007, NC-LIB-CONF-008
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
    // @spec NC-LIB-CONF-002
    pub fn spend() -> Box<dyn Operator> {
        Box::new(Spend)
    }
    /// `fraud.velocity` (operator 1).
    // @spec NC-LIB-CONF-002
    pub fn velocity() -> Box<dyn Operator> {
        Box::new(Velocity)
    }
    /// `fraud.geo` (operator 2).
    // @spec NC-LIB-CONF-002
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

mod cli;
mod ffi;

/// Runs the CLI with `args` (without the program name) and returns the process exit code.
// @spec NC-LIB-RT-040, NC-LIB-RT-041, NC-LIB-RT-043
pub fn main_with_args(args: &[String]) -> i32 {
    cli::main_with_args(args)
}

/// Runs the CLI with the arguments as the OS passed them (without the program name); an argument
/// that is not valid UTF-8 is a usage error (exit 64). Returns the process exit code.
// @spec NC-LIB-RT-041
pub fn main_with_os_args(args: &[std::ffi::OsString]) -> i32 {
    cli::main_with_os_args(args)
}
