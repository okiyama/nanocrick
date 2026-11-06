//! Production barrier cadence (state-design §8): the barrier injector that writes the ingress
//! log and spaces its CHECKPOINTs to fit a daily savepoint write budget.
use crate::pipeline::Sink;
use crate::savepoint::file_size;
use crate::NcError;
use nc_abi::{bytemuck, status, WireRecord};

/// Commits in the budget window.
const WINDOW: usize = 16;
const NS_PER_DAY: u128 = 86_400 * 1_000_000_000;

/// The time source of the injector. It decides only when a barrier is due; its readings never
/// reach a record.
pub trait Clock: Send {
    /// Nanoseconds on a clock that never goes backwards.
    fn now_ns(&mut self) -> u64;
}

/// The production clock: nanoseconds since the clock was created, from `std::time::Instant`.
pub struct MonotonicClock(std::time::Instant);

impl MonotonicClock {
    /// A clock reading zero now and counting from this moment.
    pub fn new() -> MonotonicClock {
        MonotonicClock(std::time::Instant::now())
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        MonotonicClock::new()
    }
}

impl Clock for MonotonicClock {
    fn now_ns(&mut self) -> u64 {
        u64::try_from(self.0.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

/// Byte counts of the last 16 commits, filled at creation with the full commit size.
#[derive(Clone, Debug)]
pub struct CommitWindow {
    bytes: [u64; WINDOW],
    /// Index of the oldest entry.
    next: usize,
}

impl CommitWindow {
    /// A window of 16 entries, each the full commit size `file_size(slot_count)`.
    pub fn new(slot_count: u64) -> CommitWindow {
        CommitWindow { bytes: [file_size(slot_count); WINDOW], next: 0 }
    }
    /// Replaces the oldest entry with one commit's bytes.
    pub fn record(&mut self, commit_bytes: u64) {
        self.bytes[self.next] = commit_bytes;
        self.next = (self.next + 1) % WINDOW;
    }
    /// Truncating mean of the window.
    pub fn expected_commit_bytes(&self) -> u64 {
        (self.bytes.iter().map(|&b| b as u128).sum::<u128>() / WINDOW as u128) as u64
    }
    /// `expected_commit_bytes * 86400 * 10^9 / budget` ns, in 128 bits, truncating; saturates at
    /// `u64::MAX`.
    pub fn min_interval_ns(&self, write_budget_bytes_per_day: u64) -> u64 {
        let ns = self.expected_commit_bytes() as u128 * NS_PER_DAY / write_budget_bytes_per_day.max(1) as u128;
        u64::try_from(ns).unwrap_or(u64::MAX)
    }
}

/// Configuration of a barrier injector.
#[derive(Clone, Copy, Debug)]
pub struct InjectorConfig {
    /// Slot count of the pipeline; sizes the initial window entries.
    pub slot_count: u64,
    /// The daily write budget of the savepoint drive, in bytes.
    pub write_budget_bytes_per_day: u64,
    /// The timer period; a barrier is never due sooner than `min_interval` (0: budget only).
    pub period_ns: u64,
    /// `sequence_id` of the first injected CHECKPOINT: the last committed epoch + 1.
    pub next_epoch: u64,
}

/// The writer of the ingress log: appends producers' records and, when one is due, a CHECKPOINT.
pub struct BarrierInjector<S: Sink, C: Clock> {
    log: S,
    clock: C,
    window: CommitWindow,
    cfg: InjectorConfig,
    last_injection_ns: u64,
    /// `timestamp_ns` of the last record appended.
    last_timestamp_ns: u64,
}

impl<S: Sink, C: Clock> BarrierInjector<S, C> {
    /// An injector appending to `log`; the clock is read once to start the interval since the last injection.
    pub fn new(log: S, mut clock: C, cfg: InjectorConfig) -> BarrierInjector<S, C> {
        let last_injection_ns = clock.now_ns();
        BarrierInjector { log, clock, window: CommitWindow::new(cfg.slot_count), cfg, last_injection_ns, last_timestamp_ns: 0 }
    }

    /// The current `min_interval` in ns.
    pub fn min_interval_ns(&self) -> u64 {
        self.window.min_interval_ns(self.cfg.write_budget_bytes_per_day)
    }

    /// Reports one commit's bytes (`CommitStats::bytes`) to the budget window.
    // @spec NC-CORE-STATE-052
    pub fn record_commit(&mut self, commit_bytes: u64) {
        self.window.record(commit_bytes);
    }

    /// Appends a CHECKPOINT to the log when one is due and returns its epoch.
    // @spec NC-CORE-STATE-040, NC-CORE-STATE-052
    pub fn poll(&mut self) -> Result<Option<u64>, NcError> {
        let now = self.clock.now_ns();
        let interval = self.cfg.period_ns.max(self.min_interval_ns());
        if now.saturating_sub(self.last_injection_ns) < interval {
            return Ok(None);
        }
        let mut cp: WireRecord = bytemuck::Zeroable::zeroed();
        cp.status_flag = status::CHECKPOINT;
        cp.sequence_id = self.cfg.next_epoch;
        cp.timestamp_ns = self.last_timestamp_ns;
        self.log.push(std::slice::from_ref(&cp))?;
        self.last_injection_ns = now;
        self.cfg.next_epoch += 1;
        Ok(Some(cp.sequence_id))
    }

    /// Polls, then appends `recs` to the log.
    pub fn append(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.poll()?;
        self.log.push(recs)?;
        if let Some(r) = recs.last() {
            self.last_timestamp_ns = r.timestamp_ns;
        }
        Ok(())
    }

    /// `fdatasync`s the log and returns its durable record count.
    pub fn sync(&mut self) -> Result<u64, NcError> {
        self.log.sync()
    }
}
