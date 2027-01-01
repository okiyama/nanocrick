// lane: proof-matrix
//! The fixtures table, their streams and the committed goldens (`proof-design.md` §3).

use super::digest::{digest, sha256};
use super::ProofError;
use crate::run::files::{INGRESS, MANIFEST};
use crate::wire::record;
use crate::world::{files::inspect_target, generate, generate::stream_sha256, mutate, mutation_kinds, Derivation, Manifest, MutationRequest, WorldParams, GENERATOR_VERSION};
use nanocrick::WireRecord;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The streams of §3 that have a name of their own. `hostile-<kind>` and
/// `hostile-payments-<kind>` and `hostile-limits-<kind>` are one name per mutation kind.
pub const NAMES: [&str; 16] = [
    "golden",
    "hostile",
    "short",
    "hostile-short",
    "dense",
    "dense-hostile",
    "slice",
    "payments",
    "hostile-payments",
    "fees",
    "hostile-fees",
    "expiry",
    "hostile-expiry",
    LATE_CLEARINGS,
    "limits",
    "hostile-limits",
];

/// The fixture of the one mutation kind that only rules version 4 has.
pub const LATE_CLEARINGS: &str = "hostile-expiry-clearing_after_expiry";

/// One fixture (§3; PROOF-247 to PROOF-256, PROOF-624 to PROOF-626, PROOF-1084, PROOF-1085, PROOF-1216 to PROOF-1218, PROOF-1259 to PROOF-1261).
#[derive(Clone, Debug, PartialEq)]
pub struct Fixture {
    /// Its name.
    pub name: String,
    /// The parameters of the stream, or of the base when it is mutated.
    pub params: WorldParams,
    /// The one mutate request.
    pub mutations: Option<MutationRequest>,
}

/// The directory of a mutated fixture's base, inside the fixture's own (§2.1).
pub const BASE_DIR: &str = "base";

/// The fixture of a name, `hostile-<kind>`, `hostile-payments-<kind>` and `hostile-limits-<kind>` included; `None` for an
/// unknown name.
pub fn fixture(name: &str) -> Option<Fixture> {
    limits_over(&WorldParams::limits(), name)
        .or_else(|| expiry_over(&WorldParams::expiry(), name))
        .or_else(|| fees_over(&WorldParams::fees(), name))
        .or_else(|| payments_over(&WorldParams::payments(), name))
        .or_else(|| fixture_over(&WorldParams::slice(), name))
}

/// The fixture of a rules version 1 name over the given set in the place of `WorldParams::slice()`; `None` for any other
/// name.
// @spec NC-GYM-CARD-PROOF-247, NC-GYM-CARD-PROOF-248, NC-GYM-CARD-PROOF-249, NC-GYM-CARD-PROOF-250, NC-GYM-CARD-PROOF-251, NC-GYM-CARD-PROOF-252, NC-GYM-CARD-PROOF-253
pub fn fixture_over(slice: &WorldParams, name: &str) -> Option<Fixture> {
    let slice = slice.clone();
    let golden = |slice| WorldParams { accounts: 24, burst_permille: 50, ..slice };
    let short = |slice| WorldParams {
        accounts: 24,
        // 2028-01-08.
        end_date: 21_191,
        settlement_period_s: 14_400,
        approvals_per_account: 64,
        burst_permille: 100,
        cycle_day_min: 5,
        cycle_day_max: 7,
        ..slice
    };
    let dense = |slice: WorldParams| WorldParams {
        accounts: 200,
        approvals_per_account: 128,
        // Three days; the end date is inclusive.
        end_date: slice.start_date.wrapping_add(2),
        settlement_period_s: 86_400,
        burst_permille: 1_000,
        ..slice
    };
    let every_kind = |count| mutation_kinds(1).iter().map(|k| (k.to_string(), count)).collect();
    let (params, kinds): (WorldParams, Vec<(String, u32)>) = match name {
        "slice" => (slice, vec![]),
        "golden" => (golden(slice), vec![]),
        "short" => (short(slice), vec![]),
        "dense" => (dense(slice), vec![]),
        "hostile" => (golden(slice), every_kind(2)),
        "hostile-short" => (short(slice), every_kind(1)),
        "dense-hostile" => (dense(slice), vec![("corrupt_record".to_owned(), 200)]),
        _ => {
            let kind = name.strip_prefix("hostile-").filter(|k| mutation_kinds(1).contains(k))?;
            (golden(slice), vec![(kind.to_owned(), 3)])
        }
    };
    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params, mutations })
}

/// The kinds and counts of a rules version 2 name, empty for a well-formed stream; `None` for any other name.
fn payments_kinds(name: &str) -> Option<Vec<(String, u32)>> {
    match name {
        "payments" => Some(vec![]),
        "hostile-payments" => Some(mutation_kinds(2).iter().map(|k| (k.to_string(), 1)).collect()),
        _ => {
            let kind = name.strip_prefix("hostile-payments-")?;
            kinds_of_two_alone().any(|k| k == kind).then(|| vec![(kind.to_owned(), 3)])
        }
    }
}

/// The mutation kinds of rules version 2 that version 1 does not have, in table order.
fn kinds_of_two_alone() -> impl Iterator<Item = &'static str> {
    mutation_kinds(2).iter().copied().filter(|k| !mutation_kinds(1).contains(k))
}

/// The fixture of a rules version 2 name over the given set in the place of `WorldParams::payments()`; `None` for any
/// other name.
// @spec NC-GYM-CARD-PROOF-624, NC-GYM-CARD-PROOF-625, NC-GYM-CARD-PROOF-626
pub fn payments_over(payments: &WorldParams, name: &str) -> Option<Fixture> {
    let kinds = payments_kinds(name)?;
    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params: payments.clone(), mutations })
}

/// The fixture of a rules version 3 name over the given set in the place of `WorldParams::fees()`; `None` for any other
/// name.
// @spec NC-GYM-CARD-PROOF-1084, NC-GYM-CARD-PROOF-1085
pub fn fees_over(fees: &WorldParams, name: &str) -> Option<Fixture> {
    let mutations = match name {
        "fees" => None,
        "hostile-fees" => Some(MutationRequest { seed: 3, kinds: mutation_kinds(3).iter().map(|k| (k.to_string(), 1)).collect() }),
        _ => return None,
    };
    Some(Fixture { name: name.to_owned(), params: fees.clone(), mutations })
}

/// The fixture of a rules version 4 name over the given set in the place of `WorldParams::expiry()`; `None` for any other
/// name.
// @spec NC-GYM-CARD-PROOF-1216, NC-GYM-CARD-PROOF-1217, NC-GYM-CARD-PROOF-1218
pub fn expiry_over(expiry: &WorldParams, name: &str) -> Option<Fixture> {
    let kinds = match name {
        "expiry" => vec![],
        "hostile-expiry" => mutation_kinds(4).iter().map(|k| (k.to_string(), 1)).collect(),
        LATE_CLEARINGS => vec![("clearing_after_expiry".to_owned(), 3)],
        _ => return None,
    };
    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params: expiry.clone(), mutations })
}

/// The mutation kinds that only rules version 5 has, in table order.
fn kinds_of_five_alone() -> impl Iterator<Item = &'static str> {
    mutation_kinds(5).iter().copied().filter(|k| !mutation_kinds(4).contains(k))
}

/// The fixture of a rules version 5 name over the given set in the place of `WorldParams::limits()`; `None` for any other
/// name.
// @spec NC-GYM-CARD-PROOF-1259, NC-GYM-CARD-PROOF-1260, NC-GYM-CARD-PROOF-1261
pub fn limits_over(limits: &WorldParams, name: &str) -> Option<Fixture> {
    let kinds = match name {
        "limits" => vec![],
        "hostile-limits" => mutation_kinds(5).iter().map(|k| (k.to_string(), 1)).collect(),
        _ => {
            let kind = name.strip_prefix("hostile-limits-")?;
            vec![(kinds_of_five_alone().find(|k| *k == kind)?.to_owned(), 3)]
        }
    };
    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params: limits.clone(), mutations })
}

/// The names `hostile-limits-<kind>`, one for each kind that exists only for rules version 5, in table order.
// @spec NC-GYM-CARD-PROOF-1261
pub fn hostile_limits_kinds() -> Vec<String> {
    kinds_of_five_alone().map(|k| format!("hostile-limits-{k}")).collect()
}

/// The names `hostile-payments-<kind>`, one for each kind that exists only for rules version 2, in table order.
// @spec NC-GYM-CARD-PROOF-626
pub fn hostile_payments_kinds() -> Vec<String> {
    kinds_of_two_alone().map(|k| format!("hostile-payments-{k}")).collect()
}

/// The names `hostile-<kind>`, in table order of the kinds.
// @spec NC-GYM-CARD-PROOF-252
pub fn hostile_kinds() -> Vec<String> {
    mutation_kinds(1).iter().map(|k| format!("hostile-{k}")).collect()
}

/// Makes the stream of a fixture in `dir`, or finds it there. The base of a mutated one is made in `dir/base` and
/// kept (PROOF-531); `dir` itself is judged before that (WORLD-335). Nothing outside `dir` is written and no lock is taken: the caller holds `command.lock` (PROOF-532).
// @spec NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532, NC-GYM-CARD-WORLD-335
pub fn make(fixture: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
    match &fixture.mutations {
        None => Ok(generate(&fixture.params, dir)?),
        Some(request) => {
            let lines = request.lines()?;
            let base = dir.join(BASE_DIR);
            let agrees = |found: &Manifest| {
                found.generator_version == GENERATOR_VERSION
                    && found.params == fixture.params
                    && matches!(&found.derivation, Derivation::Mutated { request, .. } if request.lines().as_ref() == Ok(&lines))
            };
            // The hash of the base may cost a whole generation, so it is asked for only where a manifest needs it.
            let of_base = match Manifest::read(&dir.join(MANIFEST)) {
                Ok(found) if agrees(&found) => Some(stream_sha256(&fixture.params, &base)?),
                _ => None,
            };
            inspect_target(dir, &|found| {
                agrees(found) && matches!(&found.derivation, Derivation::Mutated { base_ingress_sha256, .. } if Some(*base_ingress_sha256) == of_base)
            })?;
            generate(&fixture.params, &base)?;
            Ok(mutate(&base, dir, request)?)
        }
    }
}

/// The stream of a fixture, in its directory and in memory.
#[derive(Clone)]
pub struct Stream {
    /// The fixture's name.
    pub name: String,
    /// The directory that holds it.
    pub dir: PathBuf,
    /// Its manifest.
    pub manifest: Manifest,
    /// SHA-256 of the bytes of `ingress.bin` as read, whatever the manifest says of them.
    pub ingress_sha256: [u8; 32],
    /// Its records.
    pub records: Arc<[WireRecord]>,
}

impl Stream {
    /// Makes the stream of the fixture `name` in `dir` and reads it.
    pub fn load(name: &str, dir: &Path) -> Result<Stream, ProofError> {
        let fixture = fixture(name).ok_or_else(|| ProofError::usage(format!("no fixture is named {name:?}")))?;
        let manifest = make(&fixture, dir)?;
        let bytes = read(&dir.join(INGRESS))?;
        let records = bytes.chunks_exact(128).map(|r| record::from_bytes(r.try_into().expect("a chunk of 128 bytes"))).collect();
        Ok(Stream { name: name.to_owned(), dir: dir.to_owned(), manifest, ingress_sha256: sha256(&bytes), records })
    }
    /// The two files as they stand on disk.
    pub fn files(dir: &Path) -> Result<super::determinism::StreamFiles, ProofError> {
        Ok(super::determinism::StreamFiles { ingress: read(&dir.join(INGRESS))?, manifest: read(&dir.join(MANIFEST))? })
    }
}

/// Reads a file: 66 when it does not exist, 74 when it cannot be read.
pub(super) fn read(path: &Path) -> Result<Vec<u8>, ProofError> {
    std::fs::read(path).map_err(|e| {
        let exit = if e.kind() == std::io::ErrorKind::NotFound { 66 } else { 74 };
        ProofError::new(exit, format!("{}: {e}", path.display()))
    })
}

/// The committed goldens of `golden` and `hostile` (§3, *Goldens*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Golden {
    /// `ingress.sha256`.
    pub ingress: [u8; 32],
    /// `egress.sha256`.
    pub egress: [u8; 32],
    /// `dlq.sha256`.
    pub dlq: [u8; 32],
    /// `export.sha256`.
    pub export: [u8; 32],
    /// `digest`.
    pub digest: [u8; 32],
}

/// The files of a golden, in the order of its fields.
const GOLDEN_FILES: [&str; 5] = ["ingress.sha256", "egress.sha256", "dlq.sha256", "export.sha256", "digest"];

impl Golden {
    /// The hashes of a run's outputs over an ingress with the given hash.
    pub fn of(ingress: [u8; 32], egress: &[u8], dlq: &[u8], export: &[u8]) -> Golden {
        Golden { ingress, egress: sha256(egress), dlq: sha256(dlq), export: sha256(export), digest: digest(egress, dlq, export) }
    }
    /// `gym/card-year/fixtures/`.
    pub fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
    }
    /// `gym/card-year/fixtures/<name>/`.
    // @spec NC-GYM-CARD-PROOF-265
    pub fn dir(name: &str) -> PathBuf {
        Golden::root().join(name)
    }
    /// Reads the five files of a committed fixture.
    pub fn read(name: &str) -> Result<Golden, ProofError> {
        Golden::read_from(&Golden::dir(name))
    }
    /// Reads the five files of `dir`. 66 for a missing file, 65 for one that is not 64 lowercase hexadecimal digits and an LF.
    // @spec NC-GYM-CARD-PROOF-265
    pub fn read_from(dir: &Path) -> Result<Golden, ProofError> {
        let value = |file: &str| {
            let path = dir.join(file);
            let bytes = read(&path)?;
            bytes
                .strip_suffix(b"\n")
                .and_then(hash_of_hex)
                .ok_or_else(|| ProofError::new(65, format!("{}: not 64 lowercase hexadecimal digits and a line feed", path.display())))
        };
        let [ingress, egress, dlq, export, digest] = GOLDEN_FILES;
        Ok(Golden { ingress: value(ingress)?, egress: value(egress)?, dlq: value(dlq)?, export: value(export)?, digest: value(digest)? })
    }
    /// Writes the five files into `dir`, which is made if it is missing (PROOF-265).
    // @spec NC-GYM-CARD-PROOF-265
    pub fn write_golden_files(&self, dir: &Path) -> Result<(), ProofError> {
        write_golden_files_together(&[(dir.to_owned(), *self)])
    }
}

/// Writes the goldens of several directories, all of them or, after an error, none: every file is written beside the
/// old one and synced before the first is renamed, and a rename that fails puts the old files back (PROOF-814). Only a
/// loss of power between two renames can leave new files beside old ones.
// @spec NC-GYM-CARD-PROOF-265, NC-GYM-CARD-PROOF-814
pub fn write_golden_files_together(goldens: &[(PathBuf, Golden)]) -> Result<(), ProofError> {
    let mut files = Vec::new();
    for (dir, g) in goldens {
        std::fs::create_dir_all(dir).map_err(|e| failed(dir, &e))?;
        for (file, value) in GOLDEN_FILES.into_iter().zip([g.ingress, g.egress, g.dlq, g.export, g.digest]) {
            let text: String = value.iter().map(|b| format!("{b:02x}")).chain(["\n".to_owned()]).collect();
            files.push((dir.join(file), text.into_bytes()));
        }
    }
    replace_together(&files, &mut |from, to| std::fs::rename(from, to))?;
    goldens.iter().try_for_each(|(dir, _)| std::fs::File::open(dir).and_then(|d| d.sync_all()).map_err(|e| failed(dir, &e)))
}

fn failed(path: &Path, e: &std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

/// The name under which a file waits beside the one it replaces.
fn beside(path: &Path) -> PathBuf {
    path.with_added_extension("new")
}

/// Replaces every file by its new bytes or, after an error, none.
fn replace_together(files: &[(PathBuf, Vec<u8>)], rename: &mut dyn FnMut(&Path, &Path) -> std::io::Result<()>) -> Result<(), ProofError> {
    let mut old = Vec::new();
    for (path, _) in files {
        old.push(match std::fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(failed(path, &e)),
        });
    }
    let write_beside = |path: &Path, bytes: &[u8]| -> std::io::Result<()> {
        let mut file = std::fs::File::create(beside(path))?;
        file.write_all(bytes)?;
        file.sync_all()
    };
    let mut renamed = 0;
    let written = files.iter().try_for_each(|(path, bytes)| write_beside(path, bytes).map_err(|e| failed(path, &e)));
    let result = written.and_then(|()| {
        files.iter().try_for_each(|(path, _)| {
            rename(&beside(path), path).map_err(|e| failed(path, &e))?;
            renamed += 1;
            Ok(())
        })
    });
    let Err(mut error) = result else { return Ok(()) };
    for (at, (path, _)) in files.iter().enumerate() {
        let restored = match &old[at] {
            _ if at >= renamed => Ok(()),
            Some(bytes) => write_beside(path, bytes).and_then(|()| std::fs::rename(beside(path), path)),
            None => std::fs::remove_file(path),
        };
        if let Err(e) = restored {
            error = ProofError::new(error.exit, format!("{error}; and {} could not be put back: {e}", path.display()));
        }
        // The ones that were never written or are renamed by now do not exist.
        let _ = std::fs::remove_file(beside(path));
    }
    Err(error)
}

/// The 32 bytes of exactly 64 lowercase hexadecimal digits.
pub(super) fn hash_of_hex(text: &[u8]) -> Option<[u8; 32]> {
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    if text.len() != 64 {
        return None;
    }
    let mut hash = [0; 32];
    for (byte, pair) in hash.iter_mut().zip(text.chunks_exact(2)) {
        *byte = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec NC-GYM-CARD-PROOF-814
    #[test]
    fn whichever_rename_fails_every_file_is_as_it_was_and_none_is_left_beside_it() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("proof-matrix-replace-{}", std::process::id()));
        // The third file does not exist before.
        let files: Vec<(PathBuf, Vec<u8>)> = ["a.sha256", "b.sha256", "c", "digest"].iter().map(|f| (dir.join(f), b"new".to_vec())).collect();
        for fails_at in 0..=files.len() {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for at in [0, 1, 3] {
                std::fs::write(&files[at].0, format!("old {at}")).unwrap();
            }
            let mut calls = 0;
            let result = replace_together(&files, &mut |from, to| {
                assert!(files.iter().all(|(path, _)| calls > 0 || std::fs::read(beside(path)).unwrap() == b"new"), "renamed before all were written");
                calls += 1;
                if calls > fails_at { Err(std::io::Error::other("planted")) } else { std::fs::rename(from, to) }
            });
            let found: Vec<Option<String>> = files.iter().map(|(path, _)| std::fs::read_to_string(path).ok()).collect();
            if fails_at == files.len() {
                result.unwrap();
                assert!(found.iter().all(|f| f.as_deref() == Some("new")), "{found:?}");
            } else {
                assert!(result.unwrap_err().to_string().contains("planted"));
                assert_eq!(found, [Some("old 0".to_owned()), Some("old 1".to_owned()), None, Some("old 3".to_owned())], "{fails_at}");
            }
            assert!(files.iter().all(|(path, _)| !beside(path).exists()), "{fails_at}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
