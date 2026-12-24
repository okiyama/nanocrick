// lane: world-gen
//! The keyed random streams and the three samplers (`world-design.md` §3.1).

use nc_datagen::SplitMix64;

/// What is decided by a draw; the discriminant is the concern number of §3.1, never reused (WORLD-017).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Concern {
    /// Credit limit. Key: account.
    Limit = 1,
    /// Cycle day. Key: account.
    Cycle = 2,
    /// Activity class. Key: account.
    Class = 3,
    /// Category and submission time. Key: merchant.
    Merchant = 4,
    /// Whether and when a candidate happens. Key: account, key day, candidate.
    Purchase = 5,
    /// Merchant and amount. Key: account, key day, candidate.
    Basket = 6,
    /// A burst. Key: account, key day.
    Burst = 7,
    /// Clearing time. Key: account, key day, candidate.
    Clearing = 8,
    /// A mutation. Key: kind number, application number; the root is the mutation seed.
    Mutation = 9,
}

/// The stream of one decision. Every sampler consumes exactly one `next()`.
pub struct Draws {
    stream: SplitMix64,
}

impl Draws {
    /// `key(concern, x1, …, xn)` over `root`, which is `seed`, or `mutation_seed` for [`Concern::Mutation`]
    /// (§3.1; WORLD-013, WORLD-138).
    pub fn new(root: u64, concern: Concern, key: &[u64]) -> Draws {
        let _ = (root, concern, key);
        todo!()
    }
    /// `next() mod n`, also for `n = 1` (WORLD-014). `n` is at least 1.
    pub fn below(&mut self, n: u64) -> u64 {
        let _ = (n, &mut self.stream);
        todo!()
    }
    /// The smallest index whose cumulative weight exceeds `below(sum of weights)` (WORLD-015).
    pub fn weighted<W: Iterator<Item = u32> + Clone>(&mut self, weights: W) -> usize {
        let _ = weights;
        todo!()
    }
    /// Whether `below(1000) < permille` (WORLD-016).
    pub fn chance(&mut self, permille: u32) -> bool {
        let _ = permille;
        todo!()
    }
}
