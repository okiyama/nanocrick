# nanocrick-datagen

Deterministic, integer-only record streams for nanocrick: a seeded SplitMix64 generator
(`SplitMix64`, `splitmix64_once`) that writes fraud-authorization record streams with uniform or
Fisher-Yates-permuted `Zipf(s=1)` keys, barriers every N records, poison and late records, and the
golden conformance fixtures `G1`, `G2`, `G3` and the crash fixture `K1`
(`docs/intent/libraries/conformance/conformance-design.md` §4-§5). The binary
`nc-datagen emit g1|g2|g3 --out FILE` writes a golden fixture.

The library name of this package is `nc_datagen` (`use nc_datagen::splitmix64_once;`).

License: MIT OR Apache-2.0.
