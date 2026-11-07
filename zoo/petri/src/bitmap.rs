//! The two-level live bitmap (petri-design §4.5) and the touched set (§4.6).

/// One bit per slot (level 0) and one summary bit per level-0 word (level 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveBitmap {
    words: Vec<u64>,
    summary: Vec<u64>,
}

impl LiveBitmap {
    /// An all-clear bitmap over `slot_count` slots: `ceil(slot_count / 64)` words and
    /// `ceil(slot_count / 4096)` summary words, allocated here, once.
    pub fn new(slot_count: u64) -> LiveBitmap {
        let words = (slot_count as usize).div_ceil(64);
        LiveBitmap { words: vec![0; words], summary: vec![0; words.div_ceil(64)] }
    }
    /// Level 0.
    pub fn words(&self) -> &[u64] {
        &self.words
    }
    /// Level 1.
    pub fn summary(&self) -> &[u64] {
        &self.summary
    }
    #[inline]
    pub fn get(&self, i: u32) -> bool {
        self.words[(i >> 6) as usize] >> (i & 63) & 1 == 1
    }
    /// Sets bit `i` and its summary bit.
    #[inline]
    pub fn set(&mut self, i: u32) {
        let w = (i >> 6) as usize;
        self.words[w] |= 1 << (i & 63);
        self.summary[w >> 6] |= 1 << (w & 63);
    }
    /// Clears bit `i` and, when its word becomes zero, the word's summary bit.
    #[inline]
    pub fn clear(&mut self, i: u32) {
        let w = (i >> 6) as usize;
        self.words[w] &= !(1 << (i & 63));
        if self.words[w] == 0 {
            self.summary[w >> 6] &= !(1 << (w & 63));
        }
    }
    /// Sets or clears bit `i`.
    #[inline]
    pub fn assign(&mut self, i: u32, on: bool) {
        if on {
            self.set(i)
        } else {
            self.clear(i)
        }
    }
    /// Copies both levels of `other` (one `memcpy` each).
    pub fn copy_from(&mut self, other: &LiveBitmap) {
        self.words.copy_from_slice(&other.words);
        self.summary.copy_from_slice(&other.summary);
    }
    /// Rebuilds both levels by a full scan of the `kind` and `flags` bytes of each of the first
    /// `cells` slots of `region` (bit set exactly when the slot is LIVE and not `DORMANT`).
    pub fn rebuild(&mut self, region: &[u8], cells: u64) {
        self.words.fill(0);
        self.summary.fill(0);
        for i in 0..cells as usize {
            if region[i * 64] == crate::slots::kind::LIVE && region[i * 64 + 33] & crate::slots::DORMANT == 0 {
                self.set(i as u32);
            }
        }
    }
    /// The number of set bits.
    pub fn count(&self) -> u64 {
        self.words.iter().map(|w| u64::from(w.count_ones())).sum()
    }
    /// Removes and returns the lowest set bit at or above word `*cursor`, advancing `*cursor`
    /// past words found empty; the scan reads the summary to skip empty words, so a pass costs
    /// `O(words / 64 + set bits)`. Bits below `*cursor` must be clear.
    #[inline]
    pub fn pop_lowest(&mut self, cursor: &mut usize) -> Option<u32> {
        let nw = self.words.len();
        let mut w = *cursor;
        while w < nw {
            let word = self.words[w];
            if word != 0 {
                let b = word.trailing_zeros();
                let i = (w as u32) << 6 | b;
                self.clear(i);
                *cursor = w;
                return Some(i);
            }
            // The next word with a summary bit set, at or after w + 1.
            let mut s = (w + 1) >> 6;
            let mut mask = if (w + 1) & 63 == 0 { u64::MAX } else { u64::MAX << ((w + 1) & 63) };
            w = nw;
            while s < self.summary.len() {
                let bits = self.summary[s] & mask;
                if bits != 0 {
                    w = (s << 6) | bits.trailing_zeros() as usize;
                    break;
                }
                s += 1;
                mask = u64::MAX;
            }
        }
        *cursor = nw;
        None
    }
    /// The set bits in ascending order (tests and observation; allocates).
    pub fn ones(&self) -> Vec<u32> {
        let mut c = self.clone();
        let mut cur = 0;
        let mut v = Vec::new();
        while let Some(i) = c.pop_lowest(&mut cur) {
            v.push(i);
        }
        v
    }
}

/// The slots written during one `on_tick` (the delta list, each once, in order of first
/// entry), and among them the *touched* ones, which take no turn in the call (§4.1, §4.8).
pub struct Touched {
    bits: Vec<u64>,
    skip: Vec<u64>,
    list: Vec<u32>,
}

impl Touched {
    /// A touched bitmap of `slot_count` bits and a list of capacity `slot_count`, allocated here.
    pub fn new(slot_count: u64) -> Touched {
        let words = (slot_count as usize).div_ceil(64);
        Touched { bits: vec![0; words], skip: vec![0; words], list: Vec::with_capacity(slot_count as usize) }
    }
    /// Adds `i` to the delta list the first time (a seed hint: listed, not touched).
    #[inline]
    pub fn list_only(&mut self, i: u32) {
        let (w, b) = ((i >> 6) as usize, 1u64 << (i & 63));
        if self.bits[w] & b == 0 {
            self.bits[w] |= b;
            self.list.push(i);
        }
    }
    /// Touches `i`: lists it the first time, and marks it to take no turn in this call.
    #[inline]
    pub fn touch(&mut self, i: u32) {
        self.list_only(i);
        self.skip[(i >> 6) as usize] |= 1u64 << (i & 63);
    }
    /// Whether `i` was touched in this call.
    #[inline]
    pub fn contains(&self, i: u32) -> bool {
        self.skip[(i >> 6) as usize] >> (i & 63) & 1 == 1
    }
    /// The touched indices in order of first touch.
    pub fn list(&self) -> &[u32] {
        &self.list
    }
    /// Clears the bits of the listed indices and empties the list (no allocation).
    pub fn reset(&mut self) {
        for &i in &self.list {
            self.bits[(i >> 6) as usize] = 0;
            self.skip[(i >> 6) as usize] = 0;
        }
        self.list.clear();
    }
}

/// Capacity of the seed-hint buffer (petri-design §4.5).
pub const SEED_HINTS: usize = 64;

struct HintBuf {
    idx: [u32; SEED_HINTS],
    len: usize,
    overflow: bool,
}

impl Default for HintBuf {
    fn default() -> Self {
        HintBuf { idx: [0; SEED_HINTS], len: 0, overflow: false }
    }
}

/// The seed-hint buffer `PetriSource` fills and `PetriRules` drains: the `domain_id`s of the
/// `SEED` records of the frames since the last tick, or an overflow flag (pre-allocated).
#[derive(Default)]
pub struct SeedHints {
    m: std::sync::Mutex<HintBuf>,
}

impl SeedHints {
    pub fn new() -> SeedHints {
        SeedHints::default()
    }
    /// Pushes a hint, or sets the overflow flag when the buffer is full.
    pub fn push(&self, i: u32) {
        let mut b = self.m.lock().unwrap_or_else(|e| e.into_inner());
        if b.len == SEED_HINTS {
            b.overflow = true;
        } else {
            let n = b.len;
            b.idx[n] = i;
            b.len += 1;
        }
    }
    /// Calls `f` with the hints and the overflow flag, then empties the buffer.
    pub fn drain(&self, f: impl FnOnce(&[u32], bool)) {
        let mut b = self.m.lock().unwrap_or_else(|e| e.into_inner());
        f(&b.idx[..b.len], b.overflow);
        b.len = 0;
        b.overflow = false;
    }
    /// The hints held now and the overflow flag (tests).
    pub fn snapshot(&self) -> (Vec<u32>, bool) {
        let b = self.m.lock().unwrap_or_else(|e| e.into_inner());
        (b.idx[..b.len].to_vec(), b.overflow)
    }
}
