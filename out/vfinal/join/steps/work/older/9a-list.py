import json,difflib,re
L=json.load(open('9a-log.json'))
def short(o,n):
    i=0
    while i<min(len(o),len(n)) and o[i]==n[i]: i+=1
    j=0
    while j<min(len(o),len(n))-i and o[-1-j]==n[-1-j]: j+=1
    i=max(0,i-50); j=max(0,j-25)
    a,b=o[i:len(o)-j],n[i:len(n)-j]
    f=lambda s:(s if len(s)<520 else s[:500]+' […]').replace('\n',' / ').strip()
    return f(a),f(b)
head='''# Step 9, part (a): the rules leaf

Files: `docs/intent/gym/card-year/rules/` of `join/line9`, and no other. 20 conflicts settled. 12 new requirement lines, REFUND-084 to -095 (table: `reports/9-new-lines.md`). 17 interest lines now end at 8. No RULE MISSING. No model number was changed.

## Conflicts (20)

| Place | Settled how |
|---|---|
| approval-parts-design, change of version | the line's text, "nor to or from version 8 or 9" |
| approval-parts-specs LIFE-059, -072, -096 | the line's, "is 7" (8: INTEREST-018, -019, -040; 9: REFUND-024, -034, -056) |
| mid-year-rule-specs LIMIT-042 | the line's, "is 5" (6 on: STANDIN-072; 8: INTEREST-039; 9: REFUND-054) |
| rules-design, Extended by; scope; marks "version n"; zone `32..40`; bytes a step and a leg change; list of examples; HR-18; HR-24 | the line's text with version 9's part added; 1 to 9, none left out |
| rules-design, payload row 16 | the line's text, and the sentence that points to the payload of a `REFUND` |
| rules-design §12, bytes held | the line's rows; byte 51 of APPROVAL is taken by version 9; payload `16..64` of a `REFUND` held for the acquirer |
| rules-specs WIRE-023 | 7: LIFE-059, 8: INTEREST-018, 9 or higher: REFUND-024 |
| rules-specs INV-002, INV-003, INV-013, INV-031 | the line's: they end at 7 (8: INTEREST-066, -067, -068, -070; 9: REFUND-062, -063, -065, -066) |

## To be read (7 of `rules/` in line-9.md)

All right as they stand: approval-parts-design, skipped invariants; rules-design, range of `R`; run parameters of each version; list of kinds in §3.4; HR-19; WIRE-124; WIRE-013. The lines that git merged without a mark ("8 or lower", "3 to 8", LIFE-051, LIFE-056, INV-004, INV-036, INV-037) were read against version 8: right.

`joined_check.py --read`: no error; it prints 10 places of `rules/`, each looked at: bytes, times, codes, fields of one version, or true sentences.

## Changed sentences, beside the conflicts

"Where …" lines that only changed "8 or higher" to "is 8": INTEREST-012, -018, -019, -020, -021, -028, -032, -039, -040, -065, -066, -067, -068, -070, -072, -075, -077. Why: version 9 has a line of its own.

'''
out=[head]
for f,o,n,w in L:
    if o.startswith('CONFLICT') or w.startswith('bound:') or o==n: continue
    a,b=short(o,n) if o!='(none)' else (o,n)
    out.append(f'- **{f}.** {w}\n  - old: {a or "(nothing)"}\n  - new: {b}\n')
tail=open('9a-tail.md').read()
open('reports/9-rules.md','w').write(''.join(out)+tail)
