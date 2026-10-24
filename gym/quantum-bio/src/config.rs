use nc_abi::TubulinDimerState;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotError {
    FrameIndex,
    SitePresent,
    DimerFlags,
    Reserved,
}

pub fn validate_slot(_s: &TubulinDimerState) -> Result<(), SlotError> {
    todo!("NC-GYM-QUGB-014")
}
/// `(frame_index, disorder_seed)` for realization `r`, dimer `d`.
pub fn derive(_master: u64, _r: u64, _d: u64) -> (u32, u64) {
    todo!("NC-GYM-QUGB-015")
}
/// Which of the `13·s` dimers carry the added tryptophan, for fraction `f`.
pub fn modified(_master: u64, _r: u64, _spirals: usize, _f: f64) -> Vec<bool> {
    todo!("NC-GYM-QUGB-018")
}
/// Master seed for a target key from `reference/seeds.toml`.
pub fn master_seed(_seeds_toml: &Path, _key: &str) -> Result<u64, String> {
    todo!("NC-GYM-QUGB-015")
}
/// Writes the slots as a profile-4 savepoint at base path `base` with `epoch_id`.
pub fn write_savepoint(_base: &Path, _slots: &[TubulinDimerState], _epoch_id: u64) -> Result<(), String> {
    todo!("NC-GYM-QUGB-015")
}
/// Reads slots back from a `savepoint export` file.
pub fn read_export(_file: &Path) -> Result<Vec<TubulinDimerState>, String> {
    todo!("NC-GYM-QUGB-015")
}
