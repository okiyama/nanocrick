//! The clock of every duration the harness records (fraud-velocity-design §1.1, Timing):
//! `CLOCK_MONOTONIC_RAW`, which no clock adjustment slews. `CLOCK_MONOTONIC` (Rust's `Instant`,
//! Go's `time`) follows the kernel's frequency and tick adjustments: on a WSL2 kernel whose
//! `adjtimex` tick is 11000 it runs 10% fast.

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

extern "C" {
    fn clock_gettime(clock: i32, ts: *mut Timespec) -> i32;
    fn adjtimex(buf: *mut u8) -> i32;
}

const CLOCK_MONOTONIC: i32 = 1;
const CLOCK_MONOTONIC_RAW: i32 = 4;

fn read(clock: i32) -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `ts` is a valid `struct timespec` for the call to fill.
    let r = unsafe { clock_gettime(clock, &mut ts) };
    assert_eq!(r, 0, "clock_gettime({clock})");
    ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64
}

/// Nanoseconds of `CLOCK_MONOTONIC_RAW`.
pub fn raw_ns() -> u64 {
    read(CLOCK_MONOTONIC_RAW)
}

/// Nanoseconds of `CLOCK_MONOTONIC`.
pub fn mono_ns() -> u64 {
    read(CLOCK_MONOTONIC)
}

/// The kernel's `adjtimex` tick in microseconds per clock tick (10000 at the nominal rate of a
/// 100 Hz `USER_HZ` kernel), read with a query that changes nothing; `None` off x86-64 Linux.
pub fn adjtimex_tick() -> Option<i64> {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return None;
    }
    // `struct timex` on x86-64 Linux is 208 bytes; `modes` (offset 0) = 0 reads without setting,
    // and `tick` is the `long` at offset 88.
    let mut buf = [0u8; 256];
    // SAFETY: `buf` is larger than `struct timex` and zeroed, so the call only reads the clock state.
    let r = unsafe { adjtimex(buf.as_mut_ptr()) };
    (r >= 0).then(|| i64::from_ne_bytes(buf[88..96].try_into().unwrap()))
}

/// Paired readings of both clocks, to state how far `CLOCK_MONOTONIC` drifted from
/// `CLOCK_MONOTONIC_RAW` over a stretch of the run.
#[derive(Clone, Copy)]
pub struct Pair {
    raw: u64,
    mono: u64,
}

impl Pair {
    pub fn now() -> Pair {
        Pair { raw: raw_ns(), mono: mono_ns() }
    }
    /// `CLOCK_MONOTONIC`'s advance over `CLOCK_MONOTONIC_RAW`'s since `self`.
    pub fn mono_over_raw(&self) -> f64 {
        let now = Pair::now();
        (now.mono - self.mono) as f64 / (now.raw - self.raw).max(1) as f64
    }
}
