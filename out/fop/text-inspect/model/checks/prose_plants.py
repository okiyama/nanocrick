"""False sentences and rules put into a copy of the text, one at a time: does front_docs.py (lines, facts, mutants) or standin_docs.py's line check notice?"""
import sys, os
T = sys.argv[1]; sys.path.insert(0, T + '/gym/card-year/third-model/front-of-path')
import io, contextlib, front_docs as fd, front_check as fc, front_examples as ex
D, S, E, P, W, G = fd.D, fd.S, fd.E, fd.P, fd.W_, fd.G
PS, WS, GS, RD, DEC, CD, SD = 'proof/proof-specs.md', 'world/world-specs.md', 'engine/engine-specs.md', 'rules/rules-design.md', 'decisions/front-of-path.md', 'card-year-design.md', 'rules/stand-in-design.md'
PL = [
 ('order: funds before the request limit', D, '| 4 | the request limit refuses it | 5 `DECLINED_LIMIT` | the issuer |\n| 5 | above what is left | 2 `DECLINED_FUNDS` | the issuer |', '| 4 | above what is left | 2 `DECLINED_FUNDS` | the issuer |\n| 5 | the request limit refuses it | 5 `DECLINED_LIMIT` | the issuer |'),
 ('order: overtaken before the presentation when late', D, '| 2 | the leg is refused | **8 `DECLINED_PRESENTATION`** | the network |\n| 3 | overtaken, or above one of the network\'s limits | 7 `STANDIN_DECLINED` | the network |', '| 2 | overtaken, or above one of the network\'s limits | 7 `STANDIN_DECLINED` | the network |\n| 3 | the leg is refused | **8 `DECLINED_PRESENTATION`** | the network |'),
 ('a refused request uses the sum', D, '| `holds_window`, `standin_sum`, `standin_count` | unchanged |', '| `holds_window`, `standin_count` | unchanged |'),
 ('a refused request is emitted', D, '| egress | nothing |', '| egress | the refusal |'),
 ('an advice for a refused request approves it', D, 'sets its bit and has no effect', 'sets its bit and approves the request'),
 ('a clearing for a refused request is not posted', D, 'is posted in full and flagged `NO_APPROVAL`, as for every decline', 'is not posted and flagged `NO_APPROVAL`, as for every decline'),
 ('mcc is covered by the value', D, '| `mcc` | none on the answer. The approval records the category that arrives |', '| `mcc` | the value is wrong: refused |'),
 ('RFC recommends 64 bits', D, 'at least half of the hash and at least 80 bits', 'at least a quarter of the hash and at least 64 bits'),
 ('guess once in 2^32', D, 'once in 2^64 times', 'once in 2^32 times'),
 ('a year can change into version 10', D, '**No year can change into version 10.**', '**A year can change into version 10.**'),
 ('VF4 without its exception', D, 'was routed and refused, and was late or has another code than 3', 'was routed and refused'),
 ('codes VF2 allows', D, 'its code is 0, 3, 4, 8 or 15', 'its code is 0, 3, 4, 7, 8 or 15'),
 ('payload bytes of house rule F12', D, 'payload `20..32` of the authorization legs', 'payload `20..36` of the authorization legs'),
 ('house rule F11 the other way', D, '| HR-F11 | A refused request and the request limit | counted |', '| HR-F11 | A refused request and the request limit | not counted |'),
 ('the invariants of version 6 that change', D, 'VS5 leaves out code 8 beside 4 and 15', 'VS5 leaves out code 8 beside 4'),
 ('bits of the result', D, '| 5, 6 | the result of this `AUTH_RECORD` leg', '| 4, 5 | the result of this `AUTH_RECORD` leg'),
 ('requirement 1: another set of versions', S, None, None),
 ('requirement: late refused gives 7', S, None, None),
 ('requirement: refused in time uses the hold', S, None, None),
 ('decision page: the network does not check', DEC, None, None),
 ('RFC 4231 covers messages of up to 512 bytes', P, 'messages of up to 152 bytes', 'messages of up to 512 bytes'),
 ('kind 69 breaks W14 alone', W, 'The amount rises by one cent | none | W14 where it is cleared, W22 |', 'The amount rises by one cent | none | W14 where it is cleared |'),
 ('kind 73 breaks W3 for all', W, 'W22 for the first six, W3 for the last three', 'W3 for all nine'),
 ('kind 74 breaks nothing', W, 'is inverted on the `AUTH_RECORD` leg alone | none | W9 |', 'is inverted on the `AUTH_RECORD` leg alone | none | none |'),
 ('kind 73 has another reason', W, 'Both legs are dead-lettered with reason 11', 'Both legs are dead-lettered with reason 12'),
 ('P7: runs in a row', P, 'at least three of each, with median', 'one of each, with median'),
 ('P7: (b) takes every value for wrong', P, 'that takes every value present for correct and computes none', 'that takes every value present for wrong and computes none'),
 ('acquirers are part of area 10', CD, 'Acquirers are no part of area 10.', 'Acquirers are part of area 10.'),
 ('response 8 in the rules table', RD, None, None),
 ('engine: who writes presentation', GS, None, None),
 ('engine: the value is computed at every version', GS, None, None),
 ('world: a refused request gets a clearing', WS, None, None),
 ('proof: required refusals only in time', PS, None, None),
]
docs = fd.documents()
import re
def line(doc, *words):
    for l in docs[doc].split('\n'):
        if all(w in l for w in words): return l
    raise SystemExit((doc, words))
def alter(name, doc, words, a, b):
    l = line(doc, *words); assert a in l, (name, l[:300]); return name, doc, l, l.replace(a, b, 1)
AUTO = {}
def au(name, *x): AUTO[name] = alter(name, *x)
if len(sys.argv) > 2: 
    for q in sys.argv[2:]:
        f, *ws = q.split('|')
        for l in docs[f].split('\n'):
            if all(w in l for w in ws): print(f, l[:500]); print()
    sys.exit()
exec(open(os.path.dirname(os.path.abspath(__file__)) + '/prose_auto.py').read())
with contextlib.redirect_stdout(io.StringIO()): found = fd.facts(); base = fd.lines(docs) + fd.told(docs, found) + fd.mutants(docs)
print('text as it is:', base)
silent = 0
for name, doc, a, b in PL:
    if a is None: name, doc, a, b = AUTO[name]
    assert docs[doc].count(a) >= 1, (name, docs[doc].count(a))
    d2 = {**docs, doc: docs[doc].replace(a, b, 1)}
    with contextlib.redirect_stdout(io.StringIO()): err = fd.lines(d2) + fd.told(d2, found) + (fd.mutants(d2) if doc == P else [])
    silent += not err; print('noticed' if err else 'SILENT ', name, '|', doc, *[str(e)[:110] for e in err[:2]], flush=True)
print(len(PL), 'planted,', silent, 'silent')
