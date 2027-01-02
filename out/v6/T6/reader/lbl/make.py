"""Writes NOTES/out/v6/LINES-BY-LANE.md from assign.py and the notes below.
Run: ~/projects/light.sh python3 make.py <repository at cc/v6> > ../../../LINES-BY-LANE.md
The page is checked by NOTES/out/v6/lines_by_lane_check.py, which reads the page and not this script."""
import sys, os, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import assign as A

repo = sys.argv[1]
rows, info, cites = A.assign(repo)
LANES = ['O6', 'W6', 'E6', 'G6', 'J6a', 'C6', 'X6', 'J6b', 'S6', 'Z6']
out = []
def w(s=''): out.append(s)
def ids(l): return ', '.join(l)
def leaf(i): return i.rsplit('-', 1)[0]

# ---------------------------------------------------------------- notes: proof lines, one by one
# id: (what the line asks, lanes that come before, what the lane delivers)
P = {
 '004': ('the default directory name hashes the parameter lines of the manifest, `rules_version` among them', 'G6 (manifest of 6)', 'test'),
 '050': ('`run` gives `start` the expected values of the manifest (20 or lower)', 'G6, E6', 'test'),
 '575': ('`--rules-version` 1 to 18, 20, 21 gives a stream of that version', 'W6, G6', 'code, test: 6 is taken; with PROOF-1318'),
 '577': ('any other `--rules-version` exits 64 (edge)', 'W6', 'code, test: 99 is the refused value; 6 no longer'),
 '646': ('`--rules-version` beside a directory whose manifest has another stream: `CARD-E-STREAM-DIFFERS`', 'G6', 'test'),
 '666': ('a manifest with its own hash and an unknown version: `CARD-E-MANIFEST` in `run`, `compare`, `report`, `check` (edge)', 'W6, G6 (`is_followed`)', 'code, test: 99 refused, 6 read'),
 '579': ('`report statements`: payments and minimum payment on each line', 'J6a', 'test over a run of version 6'),
 '580': ('`report statements`: the word `PAST_DUE`', 'J6a', 'test over a run of version 6'),
 '582': ('`run` prints the line `rules`', 'J6a', 'test'),
 '583': ('`run` prints the line `payments` (lower than 15)', 'J6a', 'test, sums worked out by hand'),
 '584': ('`run` prints the line `minimums`', 'J6a', 'test, sums worked out by hand'),
 '585': ('the digest is computed as for version 1', 'J6a', 'test; the digest of `standin` that J6a hands on is its first use'),
 '175': ('V14 to V16 evaluated at a clean barrier (V14 lower than 15)', 'J6a', 'code (`FOLLOWED = 6`), test'),
 '176': ('V14 to V16 skipped at a barrier that is not clean', 'J6a', 'code, test'),
 '182': ('V14 to V17 skipped for an image outside a run directory', 'J6a', 'code, test'),
 '586': ('V19 and V20 evaluated', 'J6a', 'code, test'),
 '587': ('V21 evaluated at a clean barrier', 'J6a', 'code, test'),
 '588': ('V21 skipped at a barrier that is not clean', 'J6a', 'code, test'),
 '589': ('V22 from the accepted `PAYMENT` records of the ingress', 'J6a', 'code, test'),
 '590': ('which `PAYMENT` the checker takes as accepted: the checks of rules §3.3 and §3.4 for the version of the manifest', 'W6 (kind table at 6), J6a', 'code, test: at 6 kind 5 is still a `PAYMENT`, kind 7 is none'),
 '591': ('V21 and V22 skipped outside a run directory', 'J6a', 'code, test'),
 '644': ('V23 evaluated with V18 between two images', 'J6a', 'code, test'),
 '206': ('`Model::new` returns a model for accepted values; from 6 on the four stand-in parameters are among them', '', 'code (`Params` has four more fields), test; with PROOF-1353'),
 '597': ('`Model::new` refuses every other rules version (edge)', '', 'code (`oracle/src/plan.rs:47` says `1..=5`), test: 7 and 99 refused, 6 taken'),
 '639': ('no fixture of version 2 or higher has committed goldens, none of 3 or higher committed texts', 'J6a', 'test: holds for `standin` and the fixtures of PROOF-1326 to 1329'),
 '397': ('`measure` reports as P6 the latency of late and of timely decisions of `standin`', 'J6b', 'code, test, then the measurement alone on a quiet machine (P6: last)'),
 '642': ('`measure --results` writes the rules version where it is 2 or higher', 'J6b', 'test at 6'),
 '1052': ('`report statements`: `late fee`', 'J6a', 'test over a run of version 6'),
 '1053': ('`report statements`: `fees this year`', 'J6a', 'test over a run of version 6'),
 '1170': ('`report statements`: `late fee up to`', 'J6a', 'test over a run of version 6'),
 '1055': ('`run` prints the line `fees`', 'J6a', 'test, sums worked out by hand'),
 '1056': ('V24 and V25 evaluated', 'J6a', 'code, test'),
 '1171': ('V22 with overtaken payments and the bits of `payments_owed`', 'J6a', 'code, test'),
 '1174': ('V21 reports nothing for a slot with `payments_window` 0 and `payments_owed` not 0', 'J6a', 'code, test'),
 '1065': ('`Model::new` refuses a late fee above 65,535, the first of the two', '', 'test at 6: the refusal comes before those of the four stand-in parameters'),
 '1067': ('`Model::last_statement`: the minimum payment with the late fee', '', 'test at 6'),
 '1068': ('`compare` gives the model the late fees of the manifest', 'O6, J6a', 'test at 6'),
 '1177': ('`compare` names `payments_window` or `payments_owed` for a difference in LEDGER bytes 32 to 37', 'J6a', 'test at 6'),
 '1194': ('`run` prints `EXPIRED` on the line `states` and `AFTER_END` on the line `flags` (4 to 12)', 'J6a', 'test at 6'),
 '1196': ('`report statements` at 4 to 7 prints as at 3 (ends at 7)', 'J6a', 'test at 6'),
 '1197': ('V26 evaluated; V27 at 4, 5 and 6; V28 at 4 and 5 only', 'J6a', 'code, test: at 6 this line asks for V26 and V27; V28 at 6 is PROOF-1345'),
 '1198': ('V29 and V30 evaluated with V18', 'J6a', 'code, test'),
 '1200': ('V29 and V30 named as skipped without an earlier image', 'J6a', 'code, test'),
 '1205': ('`Model::new` refuses `hold_days` outside its range', '', 'test at 6: the refusal comes before those of the four stand-in parameters'),
 '1234': ('`compare` gives the model the `hold_days` of the manifest', 'O6, J6a', 'test at 6'),
 '1240': ('`run` prints `DECLINED_LIMIT` on the line `responses`', 'J6a', 'test at 6; PROOF-1321 puts the two new names after it'),
 '1242': ('`report statements` at 5, 6 and 7 prints as at 4 (ends at 7)', 'J6a', 'test at 6'),
 '1243': ('`report decisions` prints code 5 as `DECLINED_LIMIT`', 'J6a', 'test at 6; with PROOF-1322'),
 '1253': ('a planned life takes its partition from the eight of four operators', 'J6b', 'test: a kill plan over a stream of version 6'),
 '1270': ('VL1 to VL3 evaluated', 'J6a', 'code, test'),
 '1271': ('VL4 evaluated with V18', 'J6a', 'code, test'),
 '1272': ('VL5 from the accepted records before the barrier', 'J6a', 'code, test'),
 '1278': ('VL4 and VL5 named as skipped', 'J6a', 'code, test'),
 '083': ('the kill schedule maps `d0 mod 16` to the kill class (20 or lower)', 'J6b', 'test: a kill plan over a stream of version 6'),
 '088': ('the index of a `restore` kill (20 or lower)', 'J6b', 'test: a kill plan over a stream of version 6'),
 '435': ('the calls the probe sees at a restore with two images, one, none (20 or lower)', 'J6b', 'test: a restore of a run of version 6'),
}

# ---------------------------------------------------------------- notes: groups of section 3
# (lane, file, section, sub) -> (deliver, shares and who goes first)
BOTH = ('marker', 'O6 and the pipeline lane named in section 4, neither before the other')
G = {
 ('O6', 'proof', '3. Topology, invariants, oracle, determinism', 'Interface of the oracle'): ('code, test', 'with PROOF-1353 to 1355; X6 reads the signature of `Params`'),
 ('O6', 'proof', '7. The late fee (rules version 3)', 'Interface of the oracle and comparison'): ('test', ''),
 ('O6', 'proof', '8. The expiry of an approval (rules version 4)', 'The oracle and the expiry cases'): ('test', ''),
 ('W6', 'engine', 'Start: checks of options, manifest and stream', ''): ('code, test', 'edge: tests take 99 as the unknown version. The half "6 is taken" needs `Rules::of(6)` (G6) and is shown by E6 with ENGINE-RUN-144'),
 ('W6', 'engine', 'The rules version of a run', ''): ('code, test', '145, 146, 148: edge, as above. 202, 207, 209: `RunConstants::new` in `src/wire/plan.rs`; the old refusals keep their order before the four stand-in parameters'),
 ('E6', 'approval-life', 'LIFE: run parameter', ''): ('test', 'G6 first: the refusal is the manifest reader\'s (WORLD-384) and `start` passes it on'),
 ('E6', 'engine', 'Operators: declarations', ''): ('test', 'the masks of version 5 hold at 6'),
 ('E6', 'engine', 'Operators: `card.edge`', ''): ('test', 'W6 first (kinds 5 and 6 at version 6). 006, 007: the checks of rules §3.4 for `R` = 6'),
 ('E6', 'engine', 'Operators: `card.network`', ''): ('test', 'W6 first. 041, 051 speak of the LEDGER slot of a `PAYMENT`: the network\'s new bytes are in AUTH slots'),
 ('E6', 'engine', 'Operators: `card.issuer`', ''): ('test', '025, 026: the issuer neither reads nor writes bytes 32 to 63, so not the network\'s counters: prove with every content of 32 to 38. 021 ends at 6'),
 ('E6', 'engine', 'Operators: obligations of all three', ''): ('test', '030: the sums of version 6 (`standin_sum`) wrap as well. 048: needs `assemble` at 6'),
 ('E6', 'engine', 'Operators: `card.limit`, and what version 5 changes in the others', ''): ('test', '070: at 6 the issuer reads two scratch bytes (ENGINE-OPS-081, 090); show that they do not mix. 074: needs `assemble` at 6'),
 ('E6', 'engine', 'Settlement: bounds', ''): ('test', '015: no panic for any table, with any bytes 32 to 38 and responses 6 and 7 in it'),
 ('E6', 'engine', 'Settlement: effect of a TICK', ''): ('test', ''),
 ('E6', 'engine', 'Settlement: what version 5 adds', ''): ('test', '037: at 6 the step writes AUTH bytes 32 to 38 too; its writes still do not depend on 40 to 47'),
 ('E6', 'engine', 'Settlement: which approvals a step visits', ''): ('code, test', 'with ENGINE-SETTLE-089 to 092: at 6 the wrapper notes an `ADVICE` too, and 070 and 076 are proved with that'),
 ('E6', 'engine', 'Settlement: what a late fee reads', ''): ('test', '085, 088: resumed runs, need `assemble` at 6'),
 ('E6', 'engine', 'Assembly: `assemble`', ''): ('test', 'G6 first (a `Manifest` of version 6)'),
 ('E6', 'engine', 'Start: running', ''): ('test', 'G6 first'),
 ('E6', 'engine', 'Outcome: resume point', ''): ('test', 'G6 first'),
 ('E6', 'engine', 'The rules version of a run', ''): ('test', 'G6 first. 144 carries the half "6 is taken" of W6\'s edge lines'),
 ('E6', 'engine', 'A process that applies the version before', ''): ('test', 'G6 first: four operators and eight partitions at 6'),
 ('G6', 'world', 'Parameters and refusals', ''): ('code, test', '**E6 waits for this group and for "Manifest".** Edge: 243, 244, 304, 305, 344, 374, 409 (tests take 99)'),
 ('G6', 'world', 'Manifest', ''): ('code, test', '**E6 waits for it.** The lines of versions 2 to 5 stand in a manifest of 6 before those of WORLD-497 to 506. Edge: 280, 313. 386 ends at 6'),
 ('G6', 'world', 'Keyed draws', ''): ('test', '245, 419: a world of 5 and one of 6 that agree otherwise have the same purchase attempts'),
 ('G6', 'world', 'Accounts and merchants', ''): ('test', ''),
 ('G6', 'world', 'Reference model and clearings', ''): ('test', 'all five end at 6. At 6 a clearing repeats payload bytes 0 to 15 of its request (WORLD-536 to 538)'),
 ('G6', 'world', 'Cardholder payments', ''): ('test', 'O6 first for 349 and 387 (the model\'s parameters)'),
 ('G6', 'world', 'Request limits', ''): ('test', ''),
 ('G6', 'world', 'Stream order and control records', ''): ('test', ''),
 ('G6', 'world', 'Files and durability', ''): ('test', ''),
 ('G6', 'world', 'The stream checker', ''): ('test', '109: every broken property, those of the new lines (W21 on) among them. Edge: 312'),
 ('G6', 'world', 'Mutation: request, targets and output', ''): ('code, test', '287 (edge): the kinds of version 6 are those of 5 and 54 to 64. Edge: 132'),
 ('G6', 'world', 'Mutation kinds', ''): ('code, test', '164: the lowest unknown code at 6 is 8'),
 ('G6', 'world', 'Edited streams', ''): ('test', ''),
 ('J6a', 'proof', '1. Commands, run directory, digest and the checks of `run`', 'Commands'): ('code, test', 'W6 and G6 first; 577 and 666 are edge lines'),
 ('J6a', 'proof', '1. Commands, run directory, digest and the checks of `run`', 'What `run` checks'): ('test', 'G6, E6 first'),
 ('C6', 'rules', 'INV: scope and consequences', ''): ('code, test', 'bind the checker alone'),
 ('C6', 'rules', 'STMT: payments and the minimum payment on a statement', ''): ('test', '`report statements` over a run of version 6; bind no oracle'),
 ('X6', 'proof', '4. Fixtures and coverage floor', ''): ('test', ''),
 ('X6', 'proof', '7. The late fee (rules version 3)', 'Interface of the oracle and comparison'): ('test', 'O6 first (`Params`)'),
 ('X6', 'proof', '8. The expiry of an approval (rules version 4)', 'The oracle and the expiry cases'): ('test', 'O6 first'),
 ('S6', 'proof', '2. Kill schedule', 'From seed to plan'): ('test', ''),
 ('S6', 'proof', '2. Kill schedule', 'Probe'): ('test', ''),
 ('S6', 'proof', '6. Lost writes, external kills, mutants, measurements, evidence, tiers', 'Evidence files'): ('test', ''),
 ('S6', 'proof', '6. Lost writes, external kills, mutants, measurements, evidence, tiers', 'Measurements'): ('code, test, measurement', 'last, alone'),
 ('S6', 'proof', '9. The request limit and the change of version (rules version 5)', 'Topology'): ('test', ''),
}
def group_note(k):
    lane, f, sec, sub = k
    if k in G: return G[k]
    if lane == 'J6a' and f in ('rules', 'approval-life', 'mid-year-rule'):
        if sec in ('WIRE: run parameters', 'LIFE: run parameter'):
            return ('marker; code and test for RULES-WIRE-013, RULES-WIRE-143, RULES-LIFE-003', BOTH[1] + '. The three named lines bind no oracle: G6 first (defaults of `Rules::of(6)`, the line `rules_version`), then the command line')
        return BOTH
    if lane == 'J6b': return ('marker', 'C6 first: the checker evaluates the invariant on an image of version 6 and reports a planted violation. Then the cases show it evaluated on a stream of version 6')
    if lane == 'C6': return ('code, test', 'J6a first (a run of version 6 to judge or to report)')
    raise SystemExit('no note for %r' % (k,))

SEC_ASK = {
 'LIFE: run parameter': 'refusal of `HOLD_DAYS` outside its range',
 'LIFE: the APPROVAL slot': 'values of `state` and `flags`',
 'LIFE: the expiry rule': 'slot bytes after a step that closes a day',
 'LIFE: a clearing after the expiry': 'slot bytes when a clearing is posted after the expiry',
 'LIFE: what does not change': 'bytes a step leaves as they are',
 'LIFE: invariants': 'relation at every barrier',
 'LIMIT: run parameters and earlier versions': 'two streams with equal output',
 'LIMIT: the record `LIMIT_SET`': 'kind 6: acceptance and dead letter',
 'LIMIT: slots and codes': 'bytes never written',
 'LIMIT: setting the limit': 'AUTH bytes at a `LIMIT_SET`',
 'LIMIT: the limit test': 'AUTH bytes 42 to 45 at an `AUTH_DECIDE`',
 'LIMIT: the decision': 'response code and egress of a request',
 'LIMIT: settlement': 'slot bytes at a step',
 'LIMIT: invariants': 'relation at every barrier',
 'WIRE: run parameters': 'refusal of a parameter set',
 'WIRE: time and money': 'range of a sum',
 'WIRE: identifiers': '`slot_count`',
 'WIRE: records': 'kind and payload of a record',
 'WIRE: application checks': 'dead letter with reason 11',
 'WIRE: slots': 'layout of a slot',
 'AUTH: the clearing leg': 'APPROVAL bytes at a `CLEARING`',
 'AUTH: the payment leg': 'LEDGER bytes at a `PAYMENT`',
 'SETTLE: effective and ignored TICKs': 'order of a step',
 'SETTLE: window close': '`recon_breaks` at a step',
 'SETTLE: the confirm rule': 'a cleared approval stays as it is',
 'SETTLE: the post rule': 'slot bytes when a clearing is posted',
 'SETTLE: open-to-buy': '`open_to_buy` after a step',
 'SETTLE: the credit of payments': 'LEDGER bytes when payments are credited',
 'SETTLE: the late fee': 'late fee at a failed due test',
 'STMT: cycle close': 'cycle close on a closed day',
 'STMT: statement content': 'STATEMENT bytes at a cycle close',
 'STMT: payments and the minimum payment on a statement': 'STATEMENT and LEDGER bytes at a cycle close',
 'STMT: due test': '`past_due` at a due test',
 'INV: invariants V1 to V25': 'relation at every barrier',
 'INV: scope and consequences': 'what a checker reports',
}
ASK = {
 'RULES-LIFE-003': 'default of `HOLD_DAYS` in a manifest that is made', 'RULES-LIFE-004': 'refusal of a manifest without `hold_days`',
 'RULES-LIMIT-004': 'kind 6 is a `LIMIT_SET`', 'RULES-LIMIT-005': 'payload of a `LIMIT_SET`',
 'RULES-LIMIT-010': 'acceptance of a `LIMIT_SET`', 'RULES-LIMIT-038': '`APPROVAL.response` 5 at the window close',
 'RULES-WIRE-007': 'refusal when `slot_count` is above `2^32 − 1`', 'RULES-WIRE-013': 'the version a manifest, a report or the output records',
 'RULES-WIRE-124': 'refusal of an unknown rules version (edge)', 'RULES-WIRE-141': 'refusal of `LATE_FEE_FIRST` above 65,535',
 'RULES-WIRE-142': 'refusal of `LATE_FEE_REPEAT` above 65,535', 'RULES-WIRE-143': 'default late fees in a manifest that is made',
 'RULES-WIRE-017': 'two streams that differ in one timestamp', 'RULES-WIRE-114': 'bytes changed only at a TICK',
 'RULES-WIRE-134': 'acceptance of a `PAYMENT`', 'RULES-WIRE-149': 'bits of `payments_owed`', 'RULES-WIRE-148': 'the `u48` at LEDGER byte 32',
 'RULES-AUTH-052': 'nothing to egress for a `PAYMENT`', 'RULES-SETTLE-065': 'a `PAYMENT` changes no balance before the TICK',
 'RULES-STMT-063': 'a statement shown as text: fees of the period', 'RULES-STMT-064': 'a statement shown as text: fees of the year',
 'RULES-STMT-103': 'a statement shown as text: the late fee that may come',
 'RULES-INV-019': 'V21 at a barrier that is not clean', 'RULES-INV-020': 'a table judged without its stream', 'RULES-INV-021': 'V22 from the ingress',
}
def upto(r): return {'no end': 'no end', 'see text': 'later'}.get(r['upto'], r['upto'])

# ---------------------------------------------------------------- the version-less lines
# id, lane, 'stays' or 'open now', lanes before, what is shown at version 6
V = [
 ('ENGINE-OPS-023', 'E6', 'stays', '', '`DROP` for a request the network declined (code 7) and for a repeat; rules §5.2 now also has the approval by the network, which is emitted'),
 ('ENGINE-OPS-059', 'E6', 'stays', 'W6', 'a `LIMIT_SET` that passes the checks of rules §3.4 for `R` = 6 sets the limit as at 5'),
 ('ENGINE-TICK-005', 'E6', 'stays', '', 'rules §6.3 at 6: an approval with `response` 6 is confirmed only when advised; every other due approval as before, also one no record of the process addressed'),
 ('ENGINE-RUN-147', 'E6', 'stays', 'G6', 'an image of a run at 5 is foreign under the manifest of 6 of the same `ingress.bin`, and the other way round'),
 ('WORLD-017', 'G6', 'stays', '', 'the concerns 14 to 16 of world §3.1, by number, key and draw order'),
 ('WORLD-052', 'G6', 'stays', 'O6', 'the model the generator runs is built with the four stand-in parameters of the set (with WORLD-349, WORLD-387)'),
 ('WORLD-075', 'G6', 'stays', '', 'zero in what rules §3.2 lists as zero for kind 7 and after `answer_ms`'),
 ('WORLD-101', 'G6', 'stays', '', '`records_advice` in the manifest'),
 ('WORLD-111', 'G6', 'stays', '', 'W1 when the number of `ADVICE` records differs from the manifest'),
 ('WORLD-123', 'G6', 'stays', '', 'W11 for an `ADVICE` with a wrong slot, account or issuer'),
 ('WORLD-137', 'G6', 'stays', '', 'the kinds 54 to 64 in the table order of world §8.3'),
 ('WORLD-140', 'G6', 'stays', '', 'what the column "Touches" names for the kinds 54 to 64'),
 ('WORLD-149', 'G6', 'stays', '', '`mutate` counts an `ADVICE` under its kind'),
 ('WORLD-217', 'G6', 'stays', '', 'a manifest of 5 that names kind 54 is refused, one of 6 is read'),
 ('WORLD-227', 'G6', 'stays', '', 'step 2 of world §8.1 for a base of version 6'),
 ('WORLD-232', 'G6', 'stays', 'O6', 'with every kind of version 6 applied once, the model dead-letters with each reason 1 to 11'),
 ('WORLD-329', 'J6a', 'stays', 'G6', '`card-year mutate` over a base of version 6 whose target has lost its stream'),
 ('PROOF-007', 'J6a', 'stays', 'G6', '`check-stream` prints the ids of the new properties (W21 on) for a stream of version 6 that breaks them'),
 ('PROOF-216', 'J6a', 'stays', 'O6, W6', '`compare` gives the model the four stand-in parameters of the manifest (`src/proof/predict.rs`, `oracle_params`). No line of version 6 says this but this one, and without it J6a cannot hand on "0 differences over `standin`"'),
 ('PROOF-569', 'J6a', 'stays', 'G6', 'each of the ten stand-in settings as a flag (with PROOF-1318 to 1320)'),
 ('PROOF-207', 'O6', 'stays', '', 'a stand-in parameter the rules do not accept is refused by name (with PROOF-1354)'),
 ('PROOF-183', 'C6', 'stays', 'J6a', 'V18 between `--previous` and the checked image, both of version 6'),
 ('PROOF-184', 'C6', 'stays', 'J6a', 'V17 in the form of version 6 (code 6 counts beside 1) against the egress file'),
 ('PROOF-185', 'C6', 'stays', 'J6a', 'V18 against the latest kept image of a run of version 6'),
 ('PROOF-186', 'C6', 'stays', 'J6a', '`recon_breaks` and `ticks_ignored` at 6; the clause on flags ends at 5 and PROOF-1376 takes its place'),
 ('PROOF-187', 'C6', 'stays', 'J6a', 'what a report of a violation names, for an image of version 6'),
 ('PROOF-188', 'C6', 'stays', 'J6a', 'VS3 to VS6 named as skipped when they cannot be evaluated (with PROOF-1346)'),
 ('PROOF-189', 'C6', 'stays', 'J6a', '`check` exits 1 for a violated invariant of version 6'),
 ('PROOF-190', 'C6', 'stays', 'J6a', '`run --check-invariants` at 6 evaluates on the image read back'),
 ('PROOF-191', 'C6', 'stays', 'J6a', 'the same on a restored image'),
 ('PROOF-192', 'C6', 'stays', 'J6a', 'a run of version 6 goes on after a violation'),
 ('PROOF-193', 'C6', 'stays', 'J6a', 'and exits 1, naming the first violating epoch'),
 ('PROOF-545', 'C6', 'stays', 'J6a', '`INV-029` evaluated on an image of version 6'),
 ('PROOF-559', 'C6', 'stays', 'J6a', 'the report of V17 at an approval, with an approval of `response` 6'),
 ('PROOF-702', 'C6', 'stays', 'J6a', 'the line `skipped` names VS3, which is evaluated at fewer epochs than are checked'),
 ('PROOF-1013', 'C6', 'stays', 'J6a', 'V17 against a short egress file of a run of version 6'),
 ('PROOF-427', 'C6', 'open now', 'J6a', 'the output of a run of version 6 has the lines that proof §4 gives "from rules version 6 on" (`advices`, two more names on `responses`: PROOF-1321, PROOF-1323). From J6a to C6 a run of `standin` prints without them'),
 ('RULES-INV-001', 'J6b', 'stays', 'E6, C6', 'V1 on the tables of version 6: an unadvised approval has no hold'),
 ('RULES-INV-005', 'J6b', 'stays', 'E6, C6', 'evaluated on images of version 6'),
 ('RULES-INV-006', 'J6b', 'stays', 'E6, C6', 'evaluated on images of version 6'),
 ('RULES-INV-007', 'J6b', 'stays', 'E6, C6', 'evaluated on images of version 6, where a request the network answered has its `response` after the window close like any other'),
 ('RULES-INV-012', 'J6b', 'stays', 'E6, C6', 'evaluated on images of version 6'),
 ('RULES-INV-015', 'J6b', 'stays', 'E6, C6', 'evaluated at clean barriers of version 6'),
 ('RULES-INV-029', 'J6b', 'stays', 'E6, C6', 'evaluated on images of version 6'),
 ('PROOF-196', 'S6', 'stays', 'J6b', 'a kill run with `--check-invariants` over `standin-noon` counts VS1 to VS6 among what its lives evaluated'),
 ('PROOF-274', 'S6', 'stays', '', 'nothing, unless a sweep gets a stream of version 6: proof §6 names none (searched for `standin` there)'),
 ('PROOF-962', 'S6', 'stays', 'J6b', 'a case of the row `standin` of proof §11.4 without the TICKs that row requires fails the allocation test (with PROOF-1374)'),
]
for i, lane, dec, _, _ in V:
    assert info[i]['mark'] == 'x', i
    assert i not in rows, i

# ================================================================ the page
n_hold = collections.Counter(r['holder'] for r in rows.values())
n_leaf = collections.Counter((r['holder'], r['id'].split('-')[0]) for r in rows.values())
ev = collections.Counter()
for r in rows.values():
    for col in ('oracle', 'pipe', 'proof'):
        if r[col] not in ('-', r['holder']): ev[r[col]] += 1
n_v = collections.Counter(v[1] for v in V)
for_good = [r['id'] for r in rows.values() if r['upto'] == '6'] + ['PROOF-397']
n_both = sum(1 for r in rows.values() if r.get('kind') == 'both')
n_inv = sum(1 for r in rows.values() if r.get('kind') == 'invariant')
n_rules = sum(1 for i in rows if i.startswith('RULES-'))

w('# Version 6: the old lines, by lane')
w()
w(f'Work list for the lanes of `P6.md`: the {len(rows)} lines that were marked `[x]` when version 5 was built and are open on `cc/v6` because their words claim rules version 6, and {len(V)} lines that are still `[x]`, name no version, and are reached by what version 6 adds. The 264 new lines of version 6 have their lanes in `P6.md` §1.1 and are not repeated.')
w()
w('Made on 1 January 2027 from `cc/v6` at `a3964d8f` by reading the lines and by scripts over the specs files and the `@spec` citations of the source (`T6/reader/lbl/`). Nothing was compiled or run for it. `lines_by_lane_check.py` beside this page checks it against the specs files.')
w()
w(f'The {len(rows)} are the 418 rows of `T6/reopened.txt` with first version 6 and the two lines opened after it (`RULES-AUTH-052`, `RULES-AUTH-054`). An id is written with its leaf, because the rules leaf and the engine leaf both have a `SETTLE-070`: `RULES-LIFE-011` is `NC-GYM-CARD-RULES-LIFE-011`.')
w()
w('## How to read it')
w()
w('- **A line stands in one lane:** the lane that hands it over for its marker. Sections 3 and 6 give every line its lane; the script counts there.')
w('- **Other lanes may owe evidence for it.** They are named with who goes first. For the rules lines and the proof lines sections 4 and 5 say this line by line.')
w('- **test** means: a test of the line at version 6 (its present test one version higher, or a new one) and a plant that breaks the line at version 6, as `P6.md` §1.5 item 5 asks. **code** means that I know the built program does something else at 6, so code comes before the test. **marker** means that the lane adds nothing of its own: it sets the marker when the named evidence is in the `MARKS.txt` of the lanes before it.')
w(f'- **Decision D-1006:** a line closes when version 6 proves it. {len(for_good)} lines end at 6 and stay closed. The other {len(rows) - len(for_good)} also cover version 7 and are opened again by the lane that joins the text of version 7 (section 7).')
w()
w('## 1. Counts')
w()
w('| Lane | Lines that stand in it | rules | engine | world | proof | Evidence owed for lines another lane holds | Version-less lines |')
w('|---|---|---|---|---|---|---|---|')
for L in LANES:
    w(f"| {L} | {n_hold[L]} | {n_leaf[(L,'RULES')]} | {n_leaf[(L,'ENGINE')]} | {n_leaf[(L,'WORLD')]} | {n_leaf[(L,'PROOF')]} | {ev[L]} | {n_v[L]} |")
w(f"| all | {len(rows)} | {sum(1 for i in rows if i.startswith('RULES'))} | {sum(1 for i in rows if i.startswith('ENGINE'))} | {sum(1 for i in rows if i.startswith('WORLD'))} | {sum(1 for i in rows if i.startswith('PROOF'))} | | {len(V)} |")
w()
w(f'J6a\'s number is large because {n_both} rules lines bind both programs. For those the oracle lane and the pipeline lane each bring a test and a plant, and J6a sets the marker when both have, which is the rule `P6.md` gives it for the STANDIN lines. J6a writes code for nine of its lines. No old line stands in Z6; Z6 checks at the end that none of the {len(rows)} is open without a reason.')
w()
w('## 2. How the lines were divided')
w()
w('1. **World leaf:** G6, all 106. Every one is cited in `src/world` and nowhere outside it.')
w('2. **Engine leaf:** E6, but for seven lines of `RUN` that are decided in `src/wire` or by the list of versions: W6.')
w('3. **Proof leaf:** by the file that holds the behaviour and the owner `P6.md` §1.3 gives that file. Lines about `Model::new`: O6. Command line and run directory: J6a. Checker, output lines of `run` (`digest.rs`) and `report`: C6. `compare` and fixtures: X6. Kill schedule, probe, `measure`: S6.')
w(f'4. **Rules leaf, {n_rules} lines,** by the paragraphs "Who is bound" of the three specs files and by where each line is cited today:')
w(f'   - {n_both} bind the pipeline and the oracle. Marker: J6a. Evidence: O6 for the oracle; W6 where the pipeline decides the line in `src/wire` (20), else E6 (130).')
w(f'   - {n_inv} are relations at a barrier (V and VL numbers). The pipeline and the oracle produce tables that satisfy them, and the checker is what proves it. Marker: J6b, as the plan has it for `STANDIN-073` to `091`. C6 goes first.')
w('   - 6 bind the checker or the program that shows a statement as text, and no oracle: C6.')
w('   - 3 are about what a manifest or an output records (`RULES-WIRE-013`, `RULES-WIRE-143`, `RULES-LIFE-003`): J6a, after G6. 1 is the refusal of a manifest (`RULES-LIFE-004`): E6, after G6.')
w('5. **A version-less `[x]` line stays `[x]`** when the lane that first makes its part of the program follow version 6 is also the lane that proves it there, so that no joined head carries it unproved. It is **opened now** when that part follows version 6 before the proving lane lands. That is one line, `PROOF-427`.')
w()
w('**Where the plan\'s lanes do not fit** is in section 10.')
w()
w('## 3. The lines of each lane')
w()
w('Column "Lines" is what the script counts. "to 6" after an id: the line ends at version 6.')
w()
groups = collections.OrderedDict()
for r in rows.values():
    groups.setdefault((r['holder'], r['file'].replace('-specs.md', ''), r['sec'], r['sub']), []).append(r)
FILE_ORDER = ['rules', 'approval-life', 'mid-year-rule', 'engine', 'world', 'proof']
LANE_INTRO = {
 'O6': 'Holds five lines about `Model::new` and `Model::last_statement`. Its larger work is evidence: the {e} rows of section 4 that have O6 in the column "oracle" (150 two-program lines, 20 invariants the oracle\'s own tests check on its tables). For each: the oracle\'s present test of the line at `R` = 6 and a plant in the oracle. O6 does not wait for the pipeline and does not read it.',
 'W6': 'The first commits of E6. Holds seven engine lines. Evidence for {e} rules lines of section 4 (column "pipeline" W6): layouts, kinds, `slot_count`, refusals of parameters. Four places in `src/wire` are silent at 6; see section 9.',
 'E6': 'Holds 68 engine lines and one rules line. Evidence for {e} rules lines of section 4 (column "pipeline" E6): the tests of `tests/ops`, `tests/settle` and `tests/request-limit` at `R` = 6 and a plant in the pipeline each. Everything that goes through `assemble`, `start` or a `Manifest` waits for two groups of G6 (section 10, item 1).',
 'G6': 'Holds all 106 world lines. Most need the same test over the set `standin` or at rules version 6; the groups marked "code" hold lists of versions or kinds that change.',
 'J6a': 'Holds {h} lines. For 150 of them it sets the marker only. It writes code and tests for six proof lines and three rules lines, and proves four version-less lines (section 6).',
 'C6': 'Holds {h} lines: 20 proof lines on what the checker evaluates, 15 on the output of `run` and `report`, 6 rules lines. Evidence for the {e} invariant lines J6b holds. `FOLLOWED = 6` is the code all its checker lines wait for.',
 'X6': 'Holds four lines. `PROOF-1362` of its new lines (versions 5 and 6 over the same records, each program by itself) is the comparison that shows the old rules unchanged at 6; it is the cross-check of the 150 two-program lines, not the evidence of any one of them.',
 'J6b': 'Holds the {h} invariant lines of the rules leaf, marker only, and seven version-less ones (section 6).',
 'S6': 'Holds six lines.',
 'Z6': 'Holds none.',
}
for L in LANES:
    w(f'### {L}')
    w()
    w(LANE_INTRO[L].format(h=n_hold[L], e=ev[L]))
    w()
    gs = [(k, v) for k, v in groups.items() if k[0] == L]
    if not gs: continue
    gs.sort(key=lambda kv: (FILE_ORDER.index(kv[0][1]), min(x['n'] for x in kv[1])))
    w('| Leaf and section | Lines | Delivers | Shares, and who goes first |')
    w('|---|---|---|---|')
    for k, v in gs:
        d, s = group_note(k)
        name = k[1] + ': ' + k[2] + (' / ' + k[3] if k[3] else '')
        cell = ', '.join(x['id'] + (' (to 6)' if x['upto'] == '6' else '') for x in v)
        w(f'| {name} ({len(v)}) | {cell} | {d} | {s} |')
    w()

w('## 4. The rules lines, one by one')
w()
w(f'{n_rules} lines. "oracle": O6 shows the line on the oracle at `R` = 6. "pipeline": the lane that shows it on the pipeline. "checker, report, command": the lane whose program proves or prints it. "marker": the lane the line stands in. "to": the last version the line covers ("later": see its text). A dash: nothing is asked of that side.')
w()
w('| Line | What it asks for | oracle | pipeline | checker, report, command | marker | to |')
w('|---|---|---|---|---|---|---|')
for r in rows.values():
    if not r['id'].startswith('RULES-'): continue
    ask = ASK.get(r['id'], SEC_ASK[r['sec']])
    w(f"| {r['id']} | {ask} | {r['oracle']} | {r['pipe']} | {r['proof']} | {r['holder']} | {upto(r)} |")
w()
w('Three things the table does not show:')
w()
w('- **The invariant rows with a dash under "pipeline"** ask nothing of E6 beyond a table that satisfies them; its own tests do not cite them today.')
w('- **`RULES-LIFE-007`, `RULES-LIFE-008`, `RULES-WIRE-023`, `RULES-WIRE-126`, `RULES-WIRE-148`** are cited both in `src/wire` and in the tests of settlement. W6 proves the encoding or the layout; E6\'s tests of the step at `R` = 6 lean on it.')
w('- **`RULES-WIRE-124`** and the other edge lines are proved at 6 by two tests together: an unknown version (99) is refused, and 6 is taken.')
w()
w('## 5. The proof lines, one by one')
w()
w('56 lines. "before it": lanes whose work the line needs.')
w()
w('| Line | What it asks for | lane | before it | Delivers | to |')
w('|---|---|---|---|---|---|')
n5 = 0
for r in rows.values():
    if not r['id'].startswith('PROOF-'): continue
    a, b, d = P[r['id'][6:]]
    w(f"| {r['id']} | {a} | {r['holder']} | {b or '-'} | {d} | {upto(r) if r['id'] != 'PROOF-397' else '6'} |")
    n5 += 1
assert n5 == 56 and len(P) == 56
w()
w('## 6. Lines that are `[x]`, name no version, and are reached by version 6')
w()
w(f'{len(V)} lines: the 25 of finding 3 of `T6/READER.md` that are still `[x]`, 20 of the 22 the author lists under "Not opened, but false for a time" in `T6/REOPENED.md` that are not among those, and two found while this page was made (`PROOF-216`, `WORLD-052`). "stays": the line stays `[x]`, and the lane proves it again at version 6 with a test and a plant and says so in its `MARKS.txt`; if it cannot, it reports the line and the joining lane opens it.')
w()
w('| Line | lane | Marker | before it | What is shown at version 6 |')
w('|---|---|---|---|---|')
for i, lane, dec, before, what in V:
    w(f'| {i} | {lane} | {dec} | {before or "-"} | {what} |')
w()
w('- **The checker\'s lines stay `[x]` between J6a and C6.** For that stretch proof-design §8 ("A rules version the checker does not follow") defines what the checker does at 6: it evaluates nothing, names everything as skipped with the version as the reason, and `check` and `run --check-invariants` exit 2. That is a refusal that says so, and C6 is the lane that makes the checker follow 6. `T6/REOPENED.md` recommends the other way (J6a opens, C6 closes). Cheaper to reverse: leaving them, since opening is one commit at any time.')
w('- **`PROOF-427` is different:** from J6a on a run of version 6 prints its output without the lines of version 6, and nothing says so. Open it now, or give `PROOF-1321` and `PROOF-1323` to J6a.')
w('- **`RULES-INV-018`** is in the author\'s list, but it says "where `R` is 3 or lower". It asks nothing at version 6. Its counterpart from 4 on is `RULES-LIFE-028`, in section 4.')
w('- **Already opened as lines of the year change** and so not here: `ENGINE-RUN-137`, `ENGINE-RUN-222` (section 8).')
w('- **The class is not closed.** The lists came from two searches (a cited section that grew; words like "each kind", "an invariant"). `PROOF-216` has neither: it says "the model\'s parameters", and there are four more of them now. A rule that does not depend on a search: a lane that changes, for version 6, a function whose `@spec` comment cites a version-less `[x]` line proves that line again at 6.')
w()
w('## 7. Decision D-1006: what closes for good and what is opened again')
w()
w(f'**Close at version 6 and stay closed ({len(for_good)}):** ' + ', '.join(for_good) + '. Each ends at 6 in its own words; `PROOF-397` names version 6 alone.')
w()
again = collections.Counter(r['id'].split('-')[0] for r in rows.values() if r['id'] not in for_good)
w(f'**Close at version 6 and are opened again when the text of version 7 is joined ({len(rows) - len(for_good)}):** every other line of sections 3 to 5 (rules {again["RULES"]}, engine {again["ENGINE"]}, world {again["WORLD"]}, proof {again["PROOF"]}). All of them cover version 7: "N or higher", a list up to 21, or an end at 7 or later. `T6/classify.py`, run with 7 in the place of 6, finds them again; so does column "to" of sections 4 and 5. The new lines of version 6 that say "6 or higher" join them then.')
w()
w('A line of this kind that a lane cannot prove at 6 stays `[ ]` with its reason in the lane\'s `MARKS.txt`.')
w()
w('## 8. Open lines that are not version 6\'s')
w()
later = []
for l in open(os.path.join(A.HERE, '../../reopened.txt'), encoding='utf-8'):
    p = l.rstrip('\n').split('\t')
    if p[2] != '6': later.append((p[0], p[2]))
w('None of these stands in a lane of version 6, and the script checks that none is in sections 3 to 6.')
w()
w('- **Year change (5):** ' + ', '.join(A.YEAR_CHANGE) + '. They wait for the landing "year change 5 to 6" of `P6.md` §2.3. `ENGINE-RUN-137` and `ENGINE-RUN-222` also lean on engine §5.4, which version 6 lengthened: E6\'s runs of version 6 under an ordinary manifest exercise them, but the marker is not E6\'s to ask for.')
w('- **First claimed at a later version (' + str(len([x for x in later if x[0] not in A.YEAR_CHANGE])) + '):** ' + ', '.join(f'{i} ({v})' for i, v in later if i not in A.YEAR_CHANGE) + '.')
w()
w('''## 9. What O6 and E6 read first, and what they do not build yet

### O6

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of O6; `NOTES/out/v6/RULINGS-V6.md`; sections 4 to 6 of this page.
2. `rules/stand-in-design.md`, whole. §2 (terms, the four parameters and their ranges), §3 (records: kind 7, `answer_ms`), §4 (slots and codes), §5 (intake), §6 (settlement), §7 (what stand-in means for versions 3, 4 and 5), §9 (invariants and the new forms of V8, V10, V11, V13, V16, V17, V28), §11, §12.
3. `rules/stand-in-specs.md`: "Who is bound", `STANDIN-001` to `091`, and both tables of counterparts at its end (the 23 lines that end at 5).
4. `rules/stand-in-examples.md`, S01 to S72.
5. `rules/rules-specs.md`: the paragraphs "Who is bound", "Words", "Notation", "Rules version 6". `rules/rules-design.md` where it names version 6: §1, §2.1, §3.2, §3.4, §4.1 to §4.4, §4.6, §5.2, §5.3, §6.3, §7, §9, §11.
6. `rules/approval-life-specs.md` and the LIMIT part of `rules/mid-year-rule-specs.md`, with their "Who is bound".
7. `proof/proof-design.md` §9.1, and the lines `PROOF-206`, `207`, `597`, `1065`, `1067`, `1205`, `1353` to `1355`, `1377`.
8. In the oracle: `oracle/src/plan.rs:47` (`1..=5`, the only place that refuses 6) and lines 69 to 105 (the version thresholds); `oracle/src/settle.rs:561` to `567`; `oracle/tests/invariants.rs`, `approval_life_streams.rs` and `request_limit_streams.rs` for the invariant rows of section 4.

### E6, and W6 in it

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of E6; `RULINGS-V6.md`; sections 3 to 6 of this page.
2. `engine/engine-design.md`: §2, §3.1 to §3.5, §4.1 to §4.3, §5.1, §5.4, §5.7. Version 6 has no section of its own there; it is written into these (searched: §2, §3.2, §3.3, §4.1, §4.2, §4.3, §5.1 and §5.7 name it).
3. `engine/engine-specs.md`: `OPS-079` to `099`, `TICK-039` to `045`, `SETTLE-089` to `092`, `RUN-228` to `234`, and the 75 old lines of section 3.
4. `rules/stand-in-design.md` and `rules/stand-in-specs.md` as for O6; `rules/rules-design.md` §3.2, §3.4, §4.3, §4.6, §5.2, §5.3, §6.3.
5. **Silent at 6 in `src/wire`** (the plan names the second and the fourth):
   - `record.rs:60`: `5 if matches!(rules_version, 2..=5)`. At 6 a `PAYMENT` would be an unknown kind.
   - `record.rs:61`: `6 if rules_version == 5`.
   - `layout.rs:668` to `669`: `3..=5 => 2`, `_ => 0`. At 6 LEDGER and STATEMENT would get the layout of version 1.
   - `layout.rs:673`: `AUTH[(rules_version == 5) as usize]`.
6. **In `src/settle/settlement.rs:432`** the arm `_ => approval.set_state(state::DECLINED)` catches every response code it does not name. Code 6 must not fall into it.
7. **What E6 cannot do alone:** `src/run/inputs.rs:60` takes a version only when `Rules::of` knows it, `src/run/constants.rs:36` to `46` reads the parameters through `Rules`, and the tests of settlement build a `Manifest` from `WorldParams { rules, .. }`. All of that is `src/world/params.rs` and `manifest.rs`, which are G6's (section 10, item 1).

### Not to be built yet

The merged text holds versions 7 to 18, 20 and 21 and the year change. Version 6 builds none of it. Where an old or a new line of version 6 names it, the clause is an exception for later and cannot be proved now:

- **The list of versions.** Lines say "1, 2, … 18, 20 or 21". `RULES_VERSIONS` ends at 6; 7 and up are refused until each is built (`P6.md` §2.2).
- **The year change** (`rules/year-change-design.md`, engine §5.8, `SWITCH-054` and higher, `first.manifest`, the image `PROOF-1405` names). The clauses "of a changed year" in `STANDIN-051`, `070`, `072`, `073`, `078`, `ENGINE-TICK-041` to `043`, `045`, `PROOF-1341`, `1344`, `1345`. At version 6 `ENGINE-RUN-233` and `234` say all there is: a change into 6 or out of it is refused.
- **Version 7:** bits 3 to 5 of `APPROVAL.legs`, the kind `REVERSAL`, the state `REVERSED` (`PROOF-1194`), APPROVAL bytes 24 to 31 (`RULES-INV-013`), the forms of V8 and V11 for 7.
- **Version 8:** AUTH bytes 6 to 7 (`STANDIN-026`), `INTEREST-039` (`STANDIN-072`), the form of V13 for 8.
- **Version 9:** refund slots and the new `slot_count` (`WORLD-007`, `WORLD-100`, `RULES-WIRE-017`), `REFUND-054`.
- **Version 10:** bytes and a scratch byte for `card.edge` (`ENGINE-OPS-003`, `008`, `028` end at 9), forged requests (`PROOF-050`).
- **Version 12:** the wider masks (`ENGINE-OPS-004`, `005`, `025`, `026` end at 11).
- **Version 13:** which approvals a step visits (`ENGINE-SETTLE-070`, `076`, `087`, `ENGINE-TICK-033` end at 12), `LIFE-163` (`STANDIN-067`), `ENGINE-SETTLE-194`.
- **Version 15:** a `PAYMENT` addressed elsewhere (every "lower than 15"), `PAY-077` (`RULES-LIFE-020`).
- **Version 17:** an `ADVICE` that does not set bit 2 (`ENGINE-SETTLE-091`), AUTH bytes 46 to 47 (`ENGINE-TICK-037`), the limits over a block of days. `STANDIN-092` and higher are its lines; there is no free STANDIN number.
- **Version 18:** openings after the first TICK (`WORLD-028`, `029`, `120` end at 17).
- **Versions 20 and 21:** a network that does not always pass (`ENGINE-OPS-013` ends at 19), and what stands in front of the engine (`ENGINE-RUN-069`, `121`, `129`, `ENGINE-SETTLE-078`, `PROOF-050`, `083`, `088`, `435` end at 20).

For O6 the same list holds for the rules lines. `Model::from_table` (`PROOF-1377`) is for tests of version 6; it is not the start of a changed year.

## 10. What the plan must change

1. **E6 waits for a part of G6, and G6 waits for O6.** The run module takes the rules version and every version parameter from the world's `Rules` and `Manifest` (section 9, E6, item 7). With W6 alone `RunConstants::new` takes `R` = 6, and `assemble` and `start` still refuse it. So `ENGINE-RUN-228` to `234`, every old `RUN` line, the resumed runs of `TICK` and `SETTLE` and the tests of settlement that build a manifest cannot be shown at 6 before `Rules::of(6)` and the manifest of version 6 exist. Proposed: the groups "Parameters and refusals" and "Manifest" of G6 (with `WORLD-465` to `476` and `497` to `506`) become its first commits, started beside W6 and handed over like W6. They need no oracle.
2. **Files of `src/proof` without an owner in §1.3:** `generate_cmd.rs`, `rundir.rs` (their lines are with J6a here), `check_cmd.rs` (C6), `schedule.rs`, `probe.rs`, `parent.rs`, `measure.rs` (S6), `export_cmd.rs`, `sim.rs`, `power.rs` (no line of version 6).
3. **J6a needs `src/proof/predict.rs`, which §1.3 gives to X6.** `oracle_params` must hand the four stand-in parameters to the model before a `compare` over `standin` can end with 0 differences (`PROOF-216`, section 6).
4. **`PROOF-427`:** open it now, or move `PROOF-1321` and `PROOF-1323` from C6 to J6a (section 6).
5. **The brief of T6 calls the list "work for J6a, C6 and X6".** By the lane that must write something: G6 106, E6 69 and evidence for 140 more, O6 5 and evidence for 170, W6 7 and evidence for 22, C6 41 and evidence for 23, J6a 9, S6 6, X6 4. The briefs of O6, E6 and G6 should name sections 3 and 4 of this page.
6. **`MARKS.txt` needs two more columns:** the program the row is about (oracle or pipeline), because two lanes hand over the same id, and whether the row is a version-less line proved again.
7. **The brief of W6 names two silent places; there are four, and one in settlement** (section 9).
8. **An edge line is proved by two lanes.** W6 shows that 99 is refused; that 6 is taken can be shown only after G6. J6a sets the marker with both.
9. **Version 7 starts with a reopening.** By D-1006 about 390 of these lines and the "6 or higher" lines among the 264 new ones are open again when its text is joined. The lane that does it needs `classify.py` and this page.

## 11. How this was made, and what was not verified

- `T6/reader/lbl/assign.py` gives each of the 420 its lane by the rules of section 2; `make.py` writes the tables; `cites.tsv` is a `grep` of every `NC-GYM-CARD-…` id in `gym/card-year` at `2af7f04b` (the two commits after it changed no Rust file), by source area.
- I read every one of the 420 lines in a shortened form and the 47 of section 6 in full. The notes of sections 3, 5 and 6 are mine, not a script's.
- **"test" is an estimate.** I did not open the tests. Where I wrote "code" I saw the place in the source or the line names a list that must change; where I wrote "test" there may still be code to change.
- **The pipeline lane of a two-program line** (W6 or E6) follows where the line is cited today. A line cited in `src/wire` and in `src/ops` went to E6, but for `RULES-LIMIT-004` and `RULES-LIMIT-005`, which I gave to W6 by hand (the kind table).
- **Not checked:** that every old line is still true of the rules at version 6 as the text says ("every other line that holds at version 5 holds at version 6 as well"). A lane that finds one that is not reports it; `stand-in-specs.md` has the counterparts only for lines that end at 5.
- **Not searched:** further version-less lines of the kind of `PROOF-216`.''')
sys.stdout.write('\n'.join(out) + '\n')
