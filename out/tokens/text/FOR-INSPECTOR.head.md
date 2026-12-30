# Rules version 12, tokens and virtual card numbers: for the inspector

Branch `cc/v12-text`, base `cc/fop-text` at `8834ce61`, head `@HEAD@`, not pushed. Worktree `/home/julian/Projects/nanocrick-v12-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/tokens/`, with one line of `third-model/front-of-path/front_docs.py`. Source: `origin/claude/sk-tokens-vcn` at `d3dcc9c5`, a decision draft nobody had reviewed. My review of it is `REVIEW-OF-DRAFT.md` here: 35 findings, each settled in the text or stated there.

Read in this order: `rules/tokens-design.md`; `rules/tokens-examples.md` (T01, T05, T07, T10 to T19, T21 to T23, T25, T27 to T29, T31, T34, T37, T40); `rules/tokens-specs.md`; `decisions/tokens-and-virtual-cards.md`; then engine §12, world §16, proof §18.

## Where the text differs from the rulings page: please decide

**A `CREDENTIAL` for an account that is not open takes effect.** The page says "no effect and counted, by the rule versions 1 to 5 already have". The tree has no such rule. Its rules are the opposite: a `LIMIT_SET` for such an account sets the limit (`LIMIT-010`), a payment is credited (`WIRE-134`), a clearing is posted. No counter exists. And the network could not obey: whether an account is open is a byte of the issuer, which `card.network` may not read, so tokens and virtual cards would behave differently. The text follows the rule that is there. Nobody gains a purchase by it, since a request on such an account gets code 3 whatever its number is. Fork 1 below has the case and the cost of the other reading.

**T2, the masks.** Followed: chains of versions 1 to 11 declare what they declared. What it costs is said in engine §12.1. A mask holds for every slot kind, so from version 12 on ownership verification is silent when `card.network` writes `state`, `response`, `hold` or `flags` of an approval, or `card.issuer` a late fee on a ledger. `OPS-135`, `-136` and the single steps of proof §18.3 take its place, with a defective operator for each mask.

| Operator | Bytes at version 12 | Mask |
|---|---|---|
| `card.edge` | none | 0 |
| `card.network` | `32..40`, `48..56` (tokens) | `0x00FF_00FF_0000_0000` |
| `card.limit` | `40..48` | `0x0000_FF00_0000_0000` |
| `card.issuer` | `0..32`, `56..64` (virtual card) | `0xFF00_0000_FFFF_FFFF` |

The masks of the code (`src/ops/`) are those of versions 1 to 4 and agree with the first column of engine §12.1.

