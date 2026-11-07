//! The per-cell generator (petri-design §3.3) and SplitMix64 streams (§3.4).

/// One draw of the 32-bit Weyl sequence with the MurmurHash3 finaliser.
#[inline]
pub fn draw(s: &mut u32) -> u32 {
    *s = s.wrapping_add(0x9E37_79B9);
    let mut z = *s;
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}

/// SplitMix64 over a 64-bit state.
#[derive(Clone, Copy, Debug)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    /// The next output.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Byte `k` of a SplitMix64 output.
#[inline]
pub fn byte(o: u64, k: usize) -> u8 {
    (o >> (8 * k)) as u8
}
