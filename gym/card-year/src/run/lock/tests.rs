// lane: run-start
use super::*;
use std::path::PathBuf;

/// A process this one is starting holds copies of all its handles until it runs its own program, and a `flock`
/// lasts as long as any copy. So dropping the lock must release both locks, not merely close two handles.
// @spec NC-GYM-CARD-ENGINE-RUN-104
#[test]
fn dropping_the_lock_releases_it_while_copies_of_its_handles_are_still_open() {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/run-start-unit/lock-copy"));
    std::fs::create_dir_all(&dir).unwrap();
    let lock = lock_dir(&dir).unwrap();
    let copies = [&lock._file, &lock._dir].map(|locked| locked.0.try_clone().unwrap());
    drop(lock);
    drop(lock_dir(&dir).expect("released by the drop"));
    drop(copies);
}
