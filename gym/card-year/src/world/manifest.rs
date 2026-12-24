// lane: world-params
//! The manifest: its one text form, its reader and the stream identity (`world-design.md` §6, §11).

use super::{MutationRequest, WorldError, WorldParams};
use crate::wire::RecordClass;
use std::path::Path;

/// The kind of a stream (§6.2; WORLD-215).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// From `generate`.
    WellFormed,
    /// From `mutate`.
    Mutated,
    /// From a harness, described by `manifest_for_edited`.
    Edited,
}

/// The `records_…` lines (§6.1; WORLD-101).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordCounts {
    /// `records_total`.
    pub total: u64,
    /// `records_account_open`.
    pub account_open: u64,
    /// `records_auth_decide`.
    pub auth_decide: u64,
    /// `records_auth_record`.
    pub auth_record: u64,
    /// `records_clearing`.
    pub clearing: u64,
    /// `records_tick`.
    pub tick: u64,
    /// `records_checkpoint`.
    pub checkpoint: u64,
    /// `records_end_of_stream`.
    pub end_of_stream: u64,
    /// `records_other`.
    pub other: u64,
}

impl RecordCounts {
    /// Counts one record of this class, in its own line and in `total` (§7.1; WORLD-101, WORLD-149, WORLD-191, WORLD-223).
    pub fn add(&mut self, class: RecordClass) {
        let _ = class;
        todo!()
    }
}

/// The lines from `requests` to `clearings_beyond_range` (§6.1, §6.3; WORLD-102, WORLD-103).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldCounts {
    /// `requests`.
    pub requests: u64,
    /// `requests_expected_approved`.
    pub requests_expected_approved: u64,
    /// `requests_expected_declined`.
    pub requests_expected_declined: u64,
    /// `clearings`.
    pub clearings: u64,
    /// `clearings_beyond_range`.
    pub clearings_beyond_range: u64,
}

/// One `applied` line (§6.2; WORLD-148).
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    /// The kind's name.
    pub kind: String,
    /// The application's number within its kind, from 0.
    pub application: u32,
    /// Position in the base stream of the target's first record.
    pub position: u64,
}

/// The further lines of §6.2.
#[derive(Clone, Debug, PartialEq)]
pub enum Derivation {
    /// A well-formed stream has none.
    None,
    /// A mutated stream.
    Mutated {
        /// `ingress_sha256` of the base manifest.
        base_ingress_sha256: [u8; 32],
        /// The request, in table order.
        request: MutationRequest,
        /// One entry per application, in table order and then by number.
        applied: Vec<Applied>,
    },
    /// An edited stream.
    Edited {
        /// `ingress_sha256` of the base manifest.
        base_ingress_sha256: [u8; 32],
        /// `WellFormed` or `Mutated`.
        base_kind: Kind,
        /// The `edit` line.
        label: String,
    },
}

/// A manifest whose parameters are within their accepted values when it came from [`Manifest::parse`] (§6; WORLD-216).
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// The generator's version.
    pub generator_version: u32,
    /// The rules version.
    pub rules_version: u32,
    /// The parameters.
    pub params: WorldParams,
    /// The line as read; the parameters give the value that counts.
    pub statements_per_account: u32,
    /// The line as read; the parameters give the value that counts.
    pub slot_count: u64,
    /// The `records_…` lines.
    pub records: RecordCounts,
    /// The world's counts.
    pub world: WorldCounts,
    /// Length of the stream file.
    pub ingress_bytes: u64,
    /// SHA-256 of the stream file.
    pub ingress_sha256: [u8; 32],
    /// The further lines of a derived stream.
    pub derivation: Derivation,
}

impl Manifest {
    /// Reads the text of a manifest. 65 (§6.1; WORLD-097, WORLD-214 to WORLD-218).
    pub fn parse(bytes: &[u8]) -> Result<Manifest, WorldError> {
        let _ = bytes;
        todo!()
    }
    /// Reads a manifest file. 66, 74, 65 (WORLD-210, WORLD-211).
    pub fn read(path: &Path) -> Result<Manifest, WorldError> {
        let _ = path;
        todo!()
    }
    /// The canonical text (§6.1; WORLD-090 to WORLD-096).
    pub fn to_bytes(&self) -> Vec<u8> {
        todo!()
    }
    /// The stream identity: SHA-256 of `to_bytes()` (§6.3; WORLD-105, WORLD-221).
    pub fn identity(&self) -> [u8; 32] {
        todo!()
    }
    /// The kind, from the derivation.
    pub fn kind(&self) -> Kind {
        todo!()
    }
    /// The base's kind, of an edited stream.
    pub fn base_kind(&self) -> Option<Kind> {
        todo!()
    }
}
