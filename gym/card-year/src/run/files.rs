// lane: run-start
//! The files of a run directory that the pipeline uses (`engine-design.md` §5.3). The proof leaf's own
//! files are in `proof::rundir`.

/// Bytes of a record in the ingress and in both sinks.
pub(super) const RECORD_BYTES: u64 = 128;

/// The stream.
pub const INGRESS: &str = "ingress.bin";
/// Its manifest.
pub const MANIFEST: &str = "ingress.manifest";
/// The savepoint base; the images are this name with `.a` and `.b` (RUN-064).
pub const SAVEPOINT_BASE: &str = "sp";
/// The first savepoint image.
pub const IMAGE_A: &str = "sp.a";
/// The second savepoint image.
pub const IMAGE_B: &str = "sp.b";
/// The first savepoint image while the engine writes it for the first time.
pub const IMAGE_A_TMP: &str = "sp.a.tmp";
/// The second one likewise.
pub const IMAGE_B_TMP: &str = "sp.b.tmp";
/// The egress sink (RUN-065).
pub const EGRESS: &str = "egress.bin";
/// The dead-letter sink (RUN-065).
pub const DLQ: &str = "dlq.bin";
/// The lock file (§5.4; RUN-102).
pub const LOCK: &str = "lock";
