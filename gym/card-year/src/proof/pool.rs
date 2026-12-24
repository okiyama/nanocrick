// lane: proof-core
//! The thread pool a suite runs its cases on (`proof-design.md` §15).

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Mutex, PoisonError};

/// Runs every case, one thread per available core, and returns the results in the order of the cases.
/// A panic in a case is resumed on the caller after the others have ended.
pub fn run_cases<C, R, F>(cases: Vec<C>, run: F) -> Vec<R>
where
    C: Send,
    R: Send,
    F: Fn(C) -> R + Sync,
{
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(cases.len());
    let done: Vec<Mutex<Option<std::thread::Result<R>>>> = cases.iter().map(|_| Mutex::new(None)).collect();
    let waiting = Mutex::new(cases.into_iter().enumerate());
    // No case runs under a lock, so a poisoned one is as good as new.
    let next = || waiting.lock().unwrap_or_else(PoisonError::into_inner).next();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((at, case)) = next() {
                    let result = catch_unwind(AssertUnwindSafe(|| run(case)));
                    *done[at].lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
                }
            });
        }
    });
    done.into_iter()
        .map(|cell| match cell.into_inner().unwrap_or_else(PoisonError::into_inner) {
            Some(Ok(result)) => result,
            Some(Err(panic)) => resume_unwind(panic),
            None => unreachable!("every case was taken from the queue"),
        })
        .collect()
}
