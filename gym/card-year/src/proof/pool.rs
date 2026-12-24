// lane: proof-core
//! The thread pool a suite runs its cases on (`proof-design.md` §15).

/// Runs every case, one thread per available core, and returns the results in the order of the cases.
/// A panic in a case is resumed on the caller after the others have ended.
pub fn run_cases<C, R, F>(cases: Vec<C>, run: F) -> Vec<R>
where
    C: Send,
    R: Send,
    F: Fn(C) -> R + Sync,
{
    let _ = (cases, run);
    todo!()
}
