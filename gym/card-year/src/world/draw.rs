// lane: world-gen
//! The keyed random streams and the three samplers (`world-design.md` §3.1).

use nc_datagen::{splitmix64_once, SplitMix64};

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
    /// How an account pays; rules versions 2, 3, 4 and 5 only. Key: account.
    Payer = 10,
    /// The payment for a statement; rules versions 2, 3, 4 and 5 only. Key: account, closing day.
    Payment = 11,
    /// Whether an approved purchase is never cleared; rules versions 4 and 5 only. Key: account, key day, candidate.
    Uncleared = 12,
    /// Whether, how high and when an account's requests are limited; rules version 5 only. Key: account.
    RequestLimit = 13,
}

/// The stream of one decision. Every sampler consumes exactly one `next()`.
pub struct Draws {
    stream: SplitMix64,
}

impl Draws {
    /// `key(concern, x1, …, xn)` over `root`, which is `seed`, or `mutation_seed` for [`Concern::Mutation`]
    /// (§3.1; WORLD-013, WORLD-138).
    // @spec NC-GYM-CARD-WORLD-013, NC-GYM-CARD-WORLD-017
    pub fn new(root: u64, concern: Concern, key: &[u64]) -> Draws {
        let k = key.iter().fold(splitmix64_once(splitmix64_once(root) ^ concern as u64), |k, v| splitmix64_once(k ^ v));
        Draws { stream: SplitMix64::new(k) }
    }
    /// `next() mod n`, also for `n = 1` (WORLD-014). `n` is at least 1.
    // @spec NC-GYM-CARD-WORLD-014
    pub fn below(&mut self, n: u64) -> u64 {
        self.stream.next() % n
    }
    /// The smallest index whose cumulative weight exceeds `below(sum of weights)` (WORLD-015).
    // @spec NC-GYM-CARD-WORLD-015
    pub fn weighted<W: Iterator<Item = u32> + Clone>(&mut self, weights: W) -> usize {
        let x = self.below(weights.clone().map(u64::from).sum());
        let mut cumulative = 0u64;
        weights
            .map(|w| {
                cumulative = cumulative.wrapping_add(u64::from(w));
                cumulative
            })
            .position(|c| c > x)
            .expect("the draw is below the sum of the weights")
    }
    /// Whether `below(1000) < permille` (WORLD-016).
    // @spec NC-GYM-CARD-WORLD-016
    pub fn chance(&mut self, permille: u32) -> bool {
        self.below(1000) < u64::from(permille)
    }
}
