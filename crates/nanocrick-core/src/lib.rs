//! nanocrick core for the Rust host runtime: host validation, DLQ and egress
//! record forms, live state and dirty tracking, A/B Merkle savepoints, and the
//! operator pipeline.

#![warn(missing_docs)]

pub use nc_abi;

/// The error type and the stable error-code to exit-code mapping.
pub mod error {
    /// A runtime error: a stable string code (`NC-E-...`) and its sysexits exit code.
    #[derive(Clone, Debug)]
    pub struct NcError {
        /// The stable error code, e.g. `NC-E-IO`.
        pub code: &'static str,
        /// The sysexits exit code of `code` (`exit_code_of`).
        pub exit_code: i32,
        /// Human-readable detail of the failure.
        pub detail: String,
        /// Set for `NC-E-OPERATOR-PROTOCOL` / `NC-E-OPERATOR-TRAP`.
        pub op_index: Option<u32>,
        /// `sequence_id` of the record involved, set together with `op_index` and `violation`.
        pub sequence_id: Option<u64>,
        /// One of `bad_verdict`, `misplaced_emit`, `misplaced_reject`, `ownership`,
        /// `write_before_reject`, `panic`.
        pub violation: Option<&'static str>,
        /// This run's counters up to the halt, when the pipeline had started.
        #[cfg(feature = "fs")]
        pub report: Option<Box<crate::pipeline::RunReport>>,
        /// The run's restore had completed when the error occurred.
        #[cfg(feature = "fs")]
        pub after_restore: bool,
    }

    /// The sysexits code of each stable error code (runtime-design §7).
    pub fn exit_code_of(code: &str) -> i32 {
        match code {
            "NC-OK" => 0,
            "NC-E-USAGE" => 64,
            "NC-E-INPUT-TRUNCATED" | "NC-E-INPUT-MISMATCH" | "NC-E-SINK-SHORT" | "NC-E-SAVEPOINT-INVALID" => 65,
            "NC-E-INPUT-MISSING" => 66,
            "NC-E-INVARIANT" | "NC-E-OPERATOR-PROTOCOL" | "NC-E-OPERATOR-TRAP" => 70,
            "NC-E-IO" => 74,
            "NC-E-SAVEPOINT-CONFIG" | "NC-E-ABI-MISMATCH" | "NC-E-PROFILE-MISMATCH" | "NC-E-OWNERSHIP-OVERLAP" | "NC-E-PARTITION" => 78,
            _ => 70,
        }
    }

    impl NcError {
        /// An error with `code`, its exit code from `exit_code_of`, `detail`, and no operator, record or report information.
        pub fn new(code: &'static str, detail: impl Into<String>) -> NcError {
            NcError {
                code,
                exit_code: exit_code_of(code),
                detail: detail.into(),
                op_index: None,
                sequence_id: None,
                violation: None,
                #[cfg(feature = "fs")]
                report: None,
                #[cfg(feature = "fs")]
                after_restore: false,
            }
        }

        /// `NC-E-IO` for an I/O failure on `what`.
        pub fn io(what: impl std::fmt::Display, e: std::io::Error) -> NcError {
            NcError::new("NC-E-IO", format!("{what}: {e}"))
        }
    }

    impl std::fmt::Display for NcError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{} (exit {}): {}", self.code, self.exit_code, self.detail)?;
            if let (Some(k), Some(s), Some(v)) = (self.op_index, self.sequence_id, self.violation) {
                write!(f, " [op_index {k}, sequence_id {s}, violation {v}]")?;
            }
            Ok(())
        }
    }

    impl std::error::Error for NcError {}
}

pub use error::NcError;

/// Production barrier cadence: the barrier injector and its write-budget window.
#[cfg(feature = "fs")]
pub mod cadence;
/// DLQ and egress record forms.
pub mod forms;
/// The operator pipeline: operators, sources and sinks, builder and run.
#[cfg(feature = "fs")]
pub mod pipeline;
/// Phase timers: where a pipeline run spends its time (off unless enabled).
#[cfg(feature = "fs")]
pub mod phases;
/// Restore of the ingress cursor and the sinks.
#[cfg(feature = "fs")]
pub mod restore;
/// A/B Merkle savepoint files: format, validation, commit and export.
pub mod savepoint;
/// The live state table and dirty-page tracking.
pub mod state;
/// Host validation of ingress records.
pub mod validate;
