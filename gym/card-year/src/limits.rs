// lane: fix-limits
//! What a process finds out before it works: whether standard output can be written (`proof-design.md` §2), and
//! whether the memory and the threads of a run can be had (`engine-design.md` §5.4, *Memory and threads*).

use crate::run::Topology;
use nanocrick::NcError;
use std::collections::TryReserveError;
use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::sync::Mutex;
use std::thread::Builder;

/// The memory of a run cannot be reserved; exit 74.
pub const MEMORY: &str = "CARD-E-MEMORY";
/// A thread of a run cannot be started; exit 74.
pub const THREADS: &str = "CARD-E-THREADS";

/// The engine's batch size and ring capacity where none is given. They serve [`needed_bytes`] alone and are never
/// passed to the engine.
const DEFAULT_BATCH: usize = 4_096;
const DEFAULT_RING: usize = 1_024;
/// A page of a savepoint image, which begins with one of header.
const PAGE: u128 = 4_096;

/// glibc maps blocks from 128 KiB up on their own. When one of at most 32 MiB is freed, it takes later blocks up to that
/// size from the heap instead, which costs a run under a tight limit address space. So the check frees none between.
const REMEMBERED: usize = 32 << 20;
const SMALL: usize = 128 << 10;

/// The number of stages, 1 without a partition.
fn stages(topology: &Topology) -> usize {
    topology.partition.as_ref().map_or(1, |sizes| sizes.len().max(1))
}

/// A lower bound of the bytes a run allocates, never above what a completed run had at one moment (§5.4).
// @spec NC-GYM-CARD-ENGINE-RUN-184
pub fn needed_bytes(slot_count: u64, topology: &Topology) -> u128 {
    let (slots, stages) = (u128::from(slot_count), stages(topology) as u128);
    let (batch, ring) = (topology.batch_size.unwrap_or(DEFAULT_BATCH) as u128, topology.ring_capacity.unwrap_or(DEFAULT_RING) as u128);
    // Topologies that `Options::validate` refuses may saturate; no other comes near.
    let buffers = batch.saturating_mul(384 * (stages + 1)).saturating_add(ring.saturating_mul(256 * (stages - 1)));
    let table = (slots * 64).next_multiple_of(PAGE);
    let image = PAGE + table + (slots.div_ceil(1_024) * 32).next_multiple_of(PAGE);
    table.saturating_add(buffers).max(2 * image)
}

/// Whether the memory and the threads of a run can be had, all at once; both are given back before it returns
/// (§5.4, steps 10 and 11). `topology` is one that `Options::validate` accepts.
// @spec NC-GYM-CARD-ENGINE-RUN-177, NC-GYM-CARD-ENGINE-RUN-178, NC-GYM-CARD-ENGINE-RUN-179, NC-GYM-CARD-ENGINE-RUN-180, NC-GYM-CARD-ENGINE-RUN-181, NC-GYM-CARD-ENGINE-RUN-182, NC-GYM-CARD-ENGINE-RUN-183, NC-GYM-CARD-ENGINE-RUN-186
pub fn check_limits(slot_count: u64, topology: &Topology) -> Result<(), NcError> {
    let needed = needed_bytes(slot_count, topology);
    // Reserved and never written to, so it takes no memory from the machine.
    let reserved = match usize::try_from(needed) {
        Ok(bytes) => reserve(bytes).map_err(|e| e.to_string()),
        Err(_) => Err("more than an address can count".to_owned()),
    };
    let mut memory = reserved.map_err(|why| refusal(MEMORY, format!("the run needs at least {needed} bytes of memory, which cannot be reserved: {why}")))?;
    // An allocation nobody reads may be left out by the compiler.
    std::hint::black_box(&mut memory);
    let threads = stages(topology);
    start_and_join(threads).map_err(|e| refusal(THREADS, format!("the run needs {threads} thread{} at once, and one cannot be started: {e}", if threads == 1 { "" } else { "s" })))
}

/// Reserves `bytes` in one block, or in small ones where the block would have at most [`REMEMBERED`] bytes.
fn reserve(bytes: usize) -> Result<Vec<Vec<u8>>, TryReserveError> {
    let block = if bytes > REMEMBERED { bytes } else { SMALL };
    let mut blocks = Vec::new();
    blocks.try_reserve_exact(bytes.div_ceil(block))?;
    let mut left = bytes;
    while left > 0 {
        let mut next = Vec::new();
        next.try_reserve_exact(left.min(block))?;
        left = left.saturating_sub(block);
        blocks.push(next);
    }
    Ok(blocks)
}

/// Starts `count` threads, none of which ends before the last has been started or refused, and joins them.
fn start_and_join(count: usize) -> std::io::Result<()> {
    let gate = Mutex::new(());
    std::thread::scope(|scope| {
        let closed = gate.lock();
        let mut started = Vec::new();
        let mut refused = Ok(());
        for _ in 0..count {
            match Builder::new().spawn_scoped(scope, || drop(gate.lock())) {
                Ok(thread) => started.push(thread),
                Err(e) => {
                    refused = Err(e);
                    break;
                }
            }
        }
        drop(closed);
        // Joined one by one: the end of a scope waits for the closures and not for the threads.
        for thread in started {
            let _ = thread.join();
        }
        refused
    })
}

/// Whether the system takes a write to standard output, asked with zero bytes through a duplicate (`proof-design.md`
/// §2). Rust's own `stdout` reports success when the descriptor is not open for writing.
// @spec NC-GYM-CARD-PROOF-1025
pub fn check_standard_output() -> Result<(), NcError> {
    let written = std::io::stdout().as_fd().try_clone_to_owned().and_then(|copy| File::from(copy).write(&[]));
    written.map(drop).map_err(|e| NcError::io("standard output", e))
}

fn refusal(code: &'static str, detail: String) -> NcError {
    NcError { exit_code: 74, ..NcError::new(code, detail) }
}
