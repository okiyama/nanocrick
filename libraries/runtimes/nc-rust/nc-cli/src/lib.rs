//! The `nc-rust` host runtime CLI and the native Rust reference fraud operators.

/// Native Rust implementations of the `NC-LIB-CONF` reference fraud chain.
pub mod fraud {
    use nc_core::pipeline::Operator;

    /// `fraud.spend` (operator 0).
    pub fn spend() -> Box<dyn Operator> {
        todo!("NC-LIB-CONF-002..004")
    }
    /// `fraud.velocity` (operator 1).
    pub fn velocity() -> Box<dyn Operator> {
        todo!("NC-LIB-CONF-002, NC-LIB-CONF-005")
    }
    /// `fraud.geo` (operator 2).
    pub fn geo() -> Box<dyn Operator> {
        todo!("NC-LIB-CONF-002, NC-LIB-CONF-006..008")
    }
    /// Looks up a reference operator by its `--operators` name.
    pub fn by_name(_name: &str) -> Option<Box<dyn Operator>> {
        todo!("NC-LIB-RT-040")
    }
}

/// Runs the CLI with `args` (without the program name) and returns the process exit code.
pub fn main_with_args(_args: &[String]) -> i32 {
    todo!("NC-LIB-RT-040, NC-LIB-RT-041")
}
