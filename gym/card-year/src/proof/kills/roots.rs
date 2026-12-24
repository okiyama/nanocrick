// lane: proof-kill
//! The `epoch` lines of a killed run against the oracle at every barrier (`proof-design.md` §5.5, *Every barrier of a killed run*).

use super::super::epochs::Epochs;
use super::super::parent::Checked;
use super::super::predict::{model, PaymentModel};
use super::super::ProofError;
use crate::run::files;
use crate::world::Manifest;
use sha2::{Digest, Sha256};
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;

/// Each `epoch` line has the oracle's root and offsets.
pub(crate) const EVERY_BARRIER: &str = "every epoch line equals the oracle";

/// Bytes of a chunk: 1,024 slots.
const CHUNK: usize = 65_536;

/// The `state_root` of a slot region, from the text of the state leaf.
// @spec NC-GYM-CARD-PROOF-911, NC-GYM-CARD-PROOF-1102
pub(crate) fn state_root(slots: &[u8]) -> [u8; 32] {
    let mut root = Sha256::new_with_prefix([1]);
    for chunk in slots.chunks(CHUNK) {
        root.update(Sha256::new_with_prefix([0]).chain_update(chunk).finalize());
    }
    root.finalize().into()
}

/// Holds the `epoch` lines of a run directory against the oracle at every barrier of its stream.
// @spec NC-GYM-CARD-PROOF-910
pub(crate) fn every_barrier(dir: &Path) -> Result<Checked, ProofError> {
    let lines = Epochs::read(dir)?;
    let mut model = model(&Manifest::read(&dir.join(files::MANIFEST))?)?;
    let path = dir.join(files::INGRESS);
    let failed = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", path.display()));
    let mut ingress = BufReader::with_capacity(1 << 16, std::fs::File::open(&path).map_err(failed)?);
    let checked = |failure| Ok(Checked { assertion: EVERY_BARRIER, failure });
    let (mut records, mut egress, mut dlq) = (0u64, 0u64, 0u64);
    let mut record = [0; 128];
    loop {
        match ingress.read_exact(&mut record) {
            Ok(()) => {}
            // The end, or the bytes after it that are no record.
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return checked(None),
            Err(e) => return Err(failed(e)),
        }
        let outcome = PaymentModel::push(&mut model, &record);
        records += 1;
        egress += u64::from(outcome.egress);
        dlq += u64::from(outcome.dead_letter.is_some());
        if !outcome.checkpoint {
            continue;
        }
        let id = u64::from_le_bytes(record[..8].try_into().expect("8 bytes"));
        let want = (records, egress, dlq, state_root(&PaymentModel::slots(&model)));
        let mut found = lines.epochs.iter().filter(|line| line.epoch_id == id).map(|line| (line.ingress, line.egress, line.dlq, line.state_root)).peekable();
        if found.peek().is_none() {
            return checked(Some(format!("epoch {id} has no line")));
        }
        if let Some(other) = found.find(|found| *found != want) {
            let show = |(i, e, d, root): (u64, u64, u64, [u8; 32])| format!("ingress {i}, egress {e}, dlq {d}, root {root:02x?}");
            return checked(Some(format!("epoch {id} must have {}, found {}", show(want), show(other))));
        }
    }
}
