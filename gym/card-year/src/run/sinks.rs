// lane: run-start
//! `create_sinks` (`engine-design.md` §5.4, *The sinks*).

use super::files;
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::NcError;
use std::path::Path;

/// Creates the sink files that are missing and syncs `dir` (§5.1, §5.4; RUN-066, RUN-067, RUN-113 to RUN-116).
// @spec NC-GYM-CARD-ENGINE-RUN-066, NC-GYM-CARD-ENGINE-RUN-067, NC-GYM-CARD-ENGINE-RUN-113, NC-GYM-CARD-ENGINE-RUN-114, NC-GYM-CARD-ENGINE-RUN-115, NC-GYM-CARD-ENGINE-RUN-116
pub fn create_sinks<St: Storage>(storage: &mut St, dir: &Path) -> Result<(), NcError> {
    for sink in [files::EGRESS, files::DLQ] {
        let path = dir.join(sink);
        let io = |e| NcError::io(path.display(), e);
        if !storage.exists(&path).map_err(io)? {
            storage.open(&path, OpenMode::CreateTruncate).map_err(io)?;
        }
    }
    storage.sync_dir(dir).map_err(|e| NcError::io(dir.display(), e))
}
