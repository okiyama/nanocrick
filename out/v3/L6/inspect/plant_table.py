"""Prints the table of the plants for INSPECT.md; the result column comes from plants-run.tsv where it exists."""
import os, re
H = os.path.dirname(os.path.abspath(__file__)); src = open(H + "/run_plants.py").read(); ns = {}
exec(src[src.index('C = "nc-gym-card"'):src.index("def load()")], ns)
WHAT = {
 "SETTLE-069": "looks back over 5 statements, not 6", "SETTLE-069b": "the same, from the 13th cycle on only", "SETTLE-072": "limit is the unpaid part of the minimum",
 "SETTLE-073": "a payment of exactly the minimum misses it", "SETTLE-074": "a second charge one day later", "SETTLE-075": "a late payment that reaches the minimum takes the fee back",
 "SETTLE-091": "a missed-payment mark counts as an earlier fee", "SETTLE-092": "a settlement step clears the owed numbers", "SETTLE-093": "payments are credited after the due test",
 "STMT-059": "minimum is the floor plus the fee", "STMT-061": "the fee stays on the ledger after the statement is cut", "AUTH-056": "a payment five numbers behind is lost",
 "AUTH-074": "a payment six numbers behind is credited", "WIRE-141": "65,536 cents is accepted as an amount", "STMT-063": "statement text shows no fee above the first amount",
 "STMT-064": "year total goes by the day of the cut", "STMT-075": "year total leaves out this statement", "STMT-101": "year total goes by the due day",
 "STMT-103": "no `late fee up to` where nothing is due", "INV-002": "V2 leaves out the open cycle's fee", "INV-003": "V3 leaves out the statement's fee", "INV-004": "V4 leaves out the open cycle's fee",
 "INV-013": "V13 passes over ledger byte 57 at version 3", "INV-019": "V21 is judged at an unclean barrier", "INV-030": "V19 asks for the floor plus the fee", "INV-033": "V22 does not look at the fifth owed bit",
 "INV-036": "V24 looks back over 7 statements", "INV-037": "V25 without the limit of the missed minimum", "INV-038": "V24 and V25 are judged at version 2", "WIRE-143": "default repeat amount 4,000",
 "RUN-036": "a manifest of version 4 passes", "PROOF-944": "a storage call straight after the failed one goes unseen", "PROOF-1055": "line `fees`: open fees missing from the sum charged",
 "PROOF-1072": "a wrong `cycle_late_fee` is not reported", "PROOF-1079": "accounts that pay in time are not judged", "PROOF-1081": "the oracle's two versions are not compared", "PROOF-1179": "a mark too many at the end of a line passes"}
CLOSING = set("STMT-063 STMT-064 STMT-075 STMT-101 STMT-103 INV-002 INV-003 INV-004 INV-013 INV-019 INV-030 INV-033 INV-036 INV-037 INV-038 WIRE-143 RUN-036 PROOF-944".split())
res = {}
if os.path.exists(H + "/plants-run.tsv"):
    for l in open(H + "/plants-run.tsv"):
        c = l.rstrip("\n").split("\t")
        if c[0] in ("RED", "GREEN"): res[c[1]] = (c[0], c[4])
print("| Line | C | Plant | Test program | Result |\n|---|---|---|---|---|")
for pid, b, fl in ns["PLANTS"]:
    assert pid in WHAT, pid
    name = ("ENGINE-" if pid.startswith("RUN") else "" if pid.startswith("PROOF") else "RULES-") + pid.rstrip("b")
    r = res.get(pid); t = "pending" if not r else (f"red: {r[1][5:]}" if r[0] == "RED" else "**green**")
    print(f"| {name} | {'C' if pid in CLOSING else ''} | {WHAT[pid]} | `{b[1]}`: {', '.join(fl)} | {t} |")
