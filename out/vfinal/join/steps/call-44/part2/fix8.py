"""fix8.py CLONE: what point 8 of call 44 found beside the reader's lines, his finding 8, and the open point of WORLD-905. After fix56.py."""
import sys, pathlib
C = pathlib.Path(sys.argv[1]); D = C / 'docs/intent/gym/card-year'
def rep(f, old, new):
    p = D / f; s = p.read_text(encoding='utf-8')
    assert s.count(old) == 1, (f, s.count(old), old[:70])
    p.write_text(s.replace(old, new), encoding='utf-8')
E = 'engine/engine-specs.md'
# a line of the chain of the network's answer that held at 19 beside the line that replaces it
rep(E, "**NC-GYM-CARD-ENGINE-OPS-354** — Where `R` is 17 to 19, when `card.network` receives an `AUTH_DECIDE` leg that carries the issuer that holds the account it names, it shall",
       "**NC-GYM-CARD-ENGINE-OPS-354** — Where `R` is 17 to 19, when `card.network` receives an `AUTH_DECIDE` leg that carries the issuer that holds the account it names and, where `R` is 19, comes from the right bank, it shall")
# the run parameter of version 19 among those that the manifest alone carries
rep(E, "the four parameters of stand-in, `F`, `PAYOUT_DAYS`, `PAYOUT_CYCLES`, `C` or `RUN_TAG`, except that", "the four parameters of stand-in, `F`, `PAYOUT_DAYS`, `PAYOUT_CYCLES`, `Q`, `C` or `RUN_TAG`, except that")
# stale sentences
rep('rules/credit-balance-design.md', "Bytes 28 to 31 are the `debit` of version 11, 2 to 3 and 40 to 47 stay free.",
    "Bytes 28 to 31 are the `debit` of version 11. Bytes 3 and 40 to 47 stay free, and byte 2 does below version 19, where it is `REFUND.wrong_bank` (`ACQUIRER-021`).")
rep('rules/acquirers-design.md', "included (RQ20, RQ21, RQ43) |\n\n| Stand-in (versions 6 and 17)", "included (RQ20, RQ21, RQ43) |\n| Stand-in (versions 6 and 17)")
# WORLD-905: the bank of a request whose merchant an edit changes
rep('world/world-specs.md', "or to 0 where that is `merchants`, and leave its `mcc` as it is, in both legs alike.",
    "or to 0 where that is `merchants`, and leave its `mcc` and, where the base stream has rules version 19 or higher, its payload bytes 36 and 37 as they are, in both legs alike.")
rep('world/world-design.md', "W24 where a reversal names it, W27 where a refund names it, W28 |",
    "W24 where a reversal names it, W27 where a refund names it, W28, and from version 19 on W39 where that merchant has another bank (§13, item 4) |")
rep('world/world-design.md', "A kind that chooses among those alone can follow if the attacks on `fees` hit too few.\n",
    "A kind that chooses among those alone can follow if the attacks on `fees` hit too few.\n"
    "4. **The bank of a request whose merchant an edit changes.** Kind 100 gives a request the next merchant and leaves the bank in its records as it is (`NC-GYM-CARD-WORLD-905`). "
    "From version 19 on the request then names a bank that is not its merchant's wherever the two merchants have different banks, and the stream breaks W39 beside what the kind is there to break. "
    "The other reading lets the bank follow the merchant, as kind 182 does for a clearing; the stream then breaks what it breaks at version 18 and no more. "
    "Smallest case: `acquirers = 3`, and a proven request at merchant 77, whose bank is 3, becomes one at merchant 78, whose bank is 1. Its two legs name bank 3 as written here and bank 1 under the other reading. "
    "They are dead letters for their evidence either way (`NC-GYM-CARD-WORLD-912`), so no slot and no amount differs between the readings; the two dead letters differ in record bytes 100 and 101 and in the CRC. "
    "The bank is left because the edit then writes the bytes that it writes at version 18 (`NC-GYM-CARD-WORLD-1598`) and needs no formula of the bank. Which of the two a stream of this kind is to show is not decided.\n")
print('ok')
