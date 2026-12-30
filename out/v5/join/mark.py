#!/usr/bin/env python3
"""mark.py TREE: sets the lines the join shows to [x]."""
import re, sys
D = sys.argv[1] + '/docs/intent/gym/card-year/'
W = {
 'engine/engine-specs.md': ('ENGINE-RUN', '037 045 136 210 211 212 213 214 215 216 217 218 219 220 221 222 223 224 225 226 227'),
 'rules/mid-year-rule-specs.md': ('RULES-SWITCH', '001 002 003 004 005 006 008 009 010 011 037 038 039 043 053'),
 'rules/approval-life-specs.md': ('RULES-LIFE', '003'),
 'rules/rules-specs.md': ('RULES-WIRE', '143'),
 'proof/proof-specs.md': ('PROOF', '206 597 1065 1205 1206 575 577 646 666 1050 1191 1192 1193 1194 1195 1237 1238 1239 1240 1241 1243 1245 1246 1247 1248 1249 1250 1251 1252 1253 1314'),
}
for f, (p, ns) in W.items():
    s = open(D + f).read()
    for n in ns.split():
        k = f'- [ ] **NC-GYM-CARD-{p}-{n}**'
        if s.count(k) != 1: print('not open:', p, n); continue
        s = s.replace(k, k.replace('[ ]', '[x]'))
    open(D + f, 'w').write(s)
