# sk-tokens-vcn

Branch `claude/sk-tokens-vcn`, commit `d3dcc9c`, on `origin/cc/card-year`. One file: `docs/intent/gym/card-year/decisions/tokens-and-virtual-cards.md`. A draft; nothing built, no cargo run.

## Recommendation
Keep two tokens and one virtual card per account in AUTH 48..64, bytes already held for this area: the network checks tokens, the issuer checks and spends virtual cards. It works on the engine as it is, and leaves "one slot per credential" as the growth path.

## Three questions for Julian
1. Is it enough that the pipeline checks the number-to-account mapping, while the stream already names the account? (Recommended: yes, said plainly. The engine finds the slot before any operator runs.)
2. Are two tokens and one virtual card per account enough to start, or should the area wait for the engine to open a second slot to an operator? (Recommended: start.)
3. When the issuer is late, may the network approve a virtual card whose controls it cannot see? (Recommended: no, decline.)

Two more are in the document: whether an approved amount is ever given back to a virtual card, and whether the front of the path lands first.

## For the coordinator
- The front-of-path draft was read uncommitted in its worktree at about 04:15 UTC. It asks to land before tokens; this draft agrees and works in either order. If that draft changes its entry modes, the channel row here needs a look.
- The FALSIFICATION.md case "two tokens for one account cleared against each other" (R13) cannot be expressed in the recommended slice, because a clearing carries no number. The document lists it as given up.
- The slice widens two operator masks into 48..64, so the engine's ownership check no longer guards settlement's bytes of APPROVAL and LEDGER against them. A test has to.

## Verified
- The two example card numbers: check digits computed with a mod-10 script (the script also gave 3 for the known case 7992739871).
- EMVCo's public overview page was fetched and the statements used were read there.
- Byte claims compared with the five m-sk drafts and the uncommitted front-of-path draft: no overlap on AUTH 48..64.

## Not verified
- The EMV tokenisation framework (not opened); feasibility by building; any performance effect of decoding the number on each leg.
- No independent inspector has read the draft.
