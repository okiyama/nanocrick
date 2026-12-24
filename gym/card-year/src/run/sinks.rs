// lane: run-start
//! `create_sinks` (`engine-design.md` §5.4, *The sinks*).

use nanocrick::savepoint::Storage;
use nanocrick::NcError;
use std::path::Path;

/// Creates the sink files that are missing and syncs `dir` (§5.1, §5.4; RUN-066, RUN-067, RUN-113 to RUN-116).
pub fn create_sinks<St: Storage>(storage: &mut St, dir: &Path) -> Result<(), NcError> {
    let _ = (storage, dir);
    todo!()
}
