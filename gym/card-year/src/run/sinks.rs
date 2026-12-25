// lane: run-start
//! `create_sinks` (`engine-design.md` §5.4, *The sinks*).

use super::{files, Images};
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::NcError;
use std::path::Path;

/// Creates the sink files that are missing and syncs `dir` (§5.1, §5.4; RUN-066, RUN-067, RUN-113 to RUN-116, RUN-193, RUN-194).
/// Without an image file nothing counts what the sinks hold, and both get new names: those of an earlier start whose
/// sync of the directory failed may never reach the disk by another sync.
// @spec NC-GYM-CARD-ENGINE-RUN-066, NC-GYM-CARD-ENGINE-RUN-067, NC-GYM-CARD-ENGINE-RUN-113, NC-GYM-CARD-ENGINE-RUN-114, NC-GYM-CARD-ENGINE-RUN-115, NC-GYM-CARD-ENGINE-RUN-116, NC-GYM-CARD-ENGINE-RUN-193, NC-GYM-CARD-ENGINE-RUN-194
pub fn create_sinks<St: Storage>(storage: &mut St, dir: &Path, images: Images) -> Result<(), NcError> {
    for sink in [files::EGRESS, files::DLQ] {
        let path = dir.join(sink);
        let io = |e| NcError::io(path.display(), e);
        let mut present = storage.exists(&path).map_err(io)?;
        if present && images == Images::Absent {
            storage.remove(&path).map_err(io)?;
            present = false;
        }
        if !present {
            storage.open(&path, OpenMode::CreateTruncate).map_err(io)?;
        }
    }
    storage.sync_dir(dir).map_err(|e| NcError::io(dir.display(), e))
}
