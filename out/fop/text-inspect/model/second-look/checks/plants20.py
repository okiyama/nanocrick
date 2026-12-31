"""Twenty false sentences of my own in requirement lines that are new or changed since 8834ce61: does any of the author's document checks notice?"""
import sys, io, contextlib, re, subprocess
T = sys.argv[1]; sys.path.insert(0, T + '/gym/card-year/third-model/front-of-path')
import front_docs as fd
S, P, W, E = 'rules/front-of-path-specs.md', 'proof/proof-specs.md', 'world/world-specs.md', 'engine/engine-specs.md'
R, I = 'rules/rules-specs.md', 'rules/stand-in-specs.md'
PL = [
 (S, 'FRONT-025', 'whatever its `issuer`', 'except where another party than its `issuer`'),
 (S, 'FRONT-025', 'and any slot hold', 'hold, where the account is open'),
 (S, 'FRONT-030', '`AUTH.network_next` (`u16` at byte 36), ', ''),
 (S, 'FRONT-038', 'equal but for those of the legs left out', 'equal'),
 (S, 'FRONT-047', 'of which no `AUTH_DECIDE` record before the barrier was accepted', 'of which an `AUTH_DECIDE` record before the barrier was refused'),
 (S, 'FRONT-048', 'the first accepted', 'the last accepted'),
 (S, 'FRONT-049', 'the highest request number', 'the lowest request number'),
 (S, 'FRONT-055', 'for VF1, VF2 and VF3 and the AUTH slot of the account for VF4', 'for VF1 and VF2 and the AUTH slot of the account for VF3 and VF4'),
 (S, 'FRONT-040', 'has bit 0 clear', 'has bit 1 clear'),
 (E, 'OPS-101', 'or is malformed by', 'and is malformed by'),
 (E, 'OPS-106', 'whatever its', 'depending on its'),
 (E, 'OPS-104', 'every byte but `op_scratch[0]`', 'every byte, `op_scratch[0]` included'),
 (E, 'OPS-113', 'with zero in payload bytes `20..32`', 'with zero in payload bytes `20..24`'),
 (E, 'TICK-046', 'unchanged', 'cleared'),
 (W, 'WORLD-053', 'other than an authorization leg', 'that is an authorization leg'),
 (W, 'WORLD-557', 'shall be twice', 'shall be'),
 (W, 'WORLD-566', 'is not below its', 'is below its'),
 (P, 'PROOF-050', 'twice the difference', 'the difference'),
 (P, 'PROOF-1388', 'without its refused authorization legs', 'without its claimed authorization legs'),
 (P, 'PROOF-1395', 'no request in time or no late request', 'no request in time and no late request'),
]
docs = fd.documents()
diff = subprocess.run(['git', '-C', '/home/julian/Projects/nanocrick', 'diff', '-U0', '8834ce61', '6f4a22e4', '--', 'docs'], capture_output=True, text=True).stdout
new = {re.search(r'\*\*(NC-GYM-CARD-[A-Z-]+\d+)\*\*', l)[1] for l in diff.split('\n') if re.match(r'\+- \[.\] \*\*', l)}
with contextlib.redirect_stdout(io.StringIO()): found = fd.facts()
def look(d, doc):
    with contextlib.redirect_stdout(io.StringIO()): return fd.lines(d) + fd.told(d, found) + (fd.mutants(d) if doc.startswith('proof') else [])
print('lines new or changed in the round:', len(new), '; the text as it is:', look(docs, 'proof'))
seen = 0
for doc, i, a, b in PL:
    l = next(l for l in docs[doc].split('\n') if re.match(r'- \[.\] \*\*NC-GYM-CARD-(?:RULES-|ENGINE-)?%s\*\*' % i, l))
    assert l.count(a) >= 1, (i, l[:900])
    changed = any(x.endswith(i) for x in new); q = l.replace(a, b, 1)
    err = look({**docs, doc: docs[doc].replace(l, q)}, doc); seen += bool(err)
    print('noticed' if err else 'SILENT ', i, '(changed in the round)' if changed else '(line of version 10)', '|', a[:60], '->', b[:60], '|', *[str(e)[:90] for e in err[:1]], flush=True)
print(len(PL), 'planted,', seen, 'noticed')
