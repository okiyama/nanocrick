// lane: proof-measure
use crate::proof::ProofError;
use std::path::PathBuf;
use std::process::Output;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedLifeArgs {
    pub dir: PathBuf,
    pub split_at: u64,
    pub report: PathBuf,
}

impl TimedLifeArgs {
    pub fn to_args(&self) -> Vec<String> {
        todo!()
    }
    pub fn parse(args: &[String]) -> Result<TimedLifeArgs, ProofError> {
        let _ = args;
        todo!()
    }
}

pub fn finished(what: &str, output: &Output) -> Result<(), ProofError> {
    let _ = (what, output);
    todo!()
}

pub fn printed_digest(stdout: &str) -> Option<[u8; 32]> {
    let _ = stdout;
    todo!()
}
