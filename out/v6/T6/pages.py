"""pages.py: writes REOPENED.md from classify.py's sets"""
import re,collections,io,contextlib
import classify as c
from specs3 import *
S=lambda i:i[len(P):].replace('RULES-','').replace('ENGINE-','')
fam=lambda i:re.match(r'(.*)-\d+$',i[len(P):])[1]
rows=[l.rstrip('\n').split('\t') for l in open('reopened.txt')]
def why(i,cls,fr,to,w):
    if w: return w
    if cls=='edge': return 'draws the border between known and unknown versions, text at 21, program at 5'
    if cls=='open-ended': return '"N or higher" without an end; text as on version 5'
    x=c.txt(P+i)
    if to=='no end': return '"N or higher" without an end, or "at every `R`"'
    if to=='see text': return 'names version 6 or later for a part of what it says'
    return f'its versions now end at {to}' if to!='21' else 'lists the versions one by one up to 21'
n=collections.Counter(r[1] for r in rows)
out=[f'''# Lines of `cc/v6` that went back to `[ ]`

{len(rows)} of the 2,451 lines that `cc/v5` (`e09a6038`) has as `[x]`. They were opened in one commit of their own, `cebabd99`, so the choice can be taken back whole or by class (`markers.py`, `reopened.txt`). On `cc/v6` 2,021 lines stay `[x]` and 4,207 are open. Each opened line holds at versions 1 to 5 as it did: what is missing is the program and the evidence above 5.

**The rule.** A marked line goes back when its text requires something at a version that is not built: by a number (6 or above), by an end above 5 ("9 or lower", "lower than 15"), without an end ("3 or higher", "at every `R`"), or by a parameter, a record kind or a document section that only a later version has. It stays when it ends at 5 or below, or when the later version stands in it only as an exception ("unchanged but, where `R` is 13 or higher, ..."), because it then asks no more of the program than it did.

| Class | Lines | What it is | To take it back |
|---|---|---|---|
| reworded | {n['reworded']} | the line's text names an unbuilt version, where version 5's had none, "or higher" or a list up to 5 | would be wrong: the text was changed for those versions |
| open-ended | {n['open-ended']} | text untouched by the merge, and it says "N or higher" | possible: these claimed it before the merge as well. Opened because the brief names them, and as the merges into version 5 did with lines whose tests stopped at the version before |
| edge | {n['edge']} | "none of 1 to 18, 20 and 21": the text treats 6 as known, the program refuses it. The tests have 0 and `u32::MAX` too, so the evidence is not gone, but each of them also asserts that 6 is refused | possible, same commit as W6 |

**First** is the lowest unbuilt version that the line claims, **up to** the last one. 418 lines claim version 6 and are version 6's to prove. 10 begin later (`7`, `11`, `13`, `15`) and two belong to the year change: version 6 has nothing to do there, and they stay open beyond it.

## A question for the coordinator: when does a line that goes beyond 6 close?

Of the 418 only {sum(1 for r in rows if r[2]=='6' and r[3]=='6')} end at 6. The others go to 7, 14, 21 or have no end.

- **(a)** `[x]` means "proved at every version that is built". The line closes with version 6 and is opened again when 7 is built.
- **(b)** `[x]` means "proved at every version the text names". Then 389 lines stay open beyond version 6, most of them to the last version, and the count of open lines says little.

**Recommendation: (a)**, which is what versions 3 to 5 did in fact (`LIFE-011` was `[x]` at version 5 with "4 or higher"). Then this list is the work list of each version, made again by `classify.py` with the number raised. Cheaper to reverse is what stands now: open, with the list.

## Whose work

| Leaf | Lines | First proof at 6 comes from |
|---|---|---|''']
cf=collections.Counter(fam(P+r[0]) for r in rows)
lane=lambda f:{'WORLD':'G6','PROOF':'J6a (command line, `report`, `run`), C6 (checker), X6 (`compare`, oracle cases)','ENGINE-RUN':'E6','ENGINE-OPS':'E6','ENGINE-TICK':'E6','ENGINE-SETTLE':'E6','RULES-INV':'C6 (the checker at 6), O6 for the table'}.get(f,'O6 and E6, each for its program; closed where both are joined (J6a)')
out+=[f'| {f} | {k} | {lane(f)} |' for f,k in sorted(cf.items())]
out+=['','Most of them need no new code: the same test one version higher. What is new is in the lines whose counterpart at 6 the line added.','',
'## Not opened, but false for a time','''
W6 makes the program take a manifest of version 6, and the checker follows 6 only from C6 on. In between it evaluates nothing at 6, so lines that say without a version what the checker does are not met there. When version 5 was merged these were opened; here they stay `[x]`, because today no program takes a version 6 stream:

`PROOF-183` to `-187`, `-189` to `-193`, `-545`, `-559`, `-702`, `-1013`, `-188`; `INV-001`, `-005` to `-007`, `-012`, `-015`, `-018`, `-029`.

**Recommendation:** whoever joins E6 before C6 (J6a) opens them, and C6 closes them.
''','## The lines','','| Line | Class | First | Up to | Why |','|---|---|---|---|---|']
out+=[f'| {S(P+r[0]) if not r[0].startswith("ENGINE-SETTLE") else r[0]} | {r[1]} | {r[2]} | {r[3]} | {why(r[0],*r[1:])} |' for r in rows]
out+=['',f'`SETTLE-`, `STMT-`, `AUTH-`, `WIRE-`, `INV-`, `LIFE-` and `LIMIT-` are of the rules leaf; `ENGINE-SETTLE-` is written out.','','## Reworded and still `[x]`',
'',f'{len(c.LOW)} end at version 5 or below, or hold for the versions before the named ones ("none of 5, 6, ..." are 1 to 4; their tests use 6 as one of the others, so W6 has to change them):','',
', '.join('`%s`'%i[len(P):] for i in sorted(c.LOW)),'',f'{len(c.EXC)} got an exception or the word "ordinary" and ask no more than before:','',', '.join('`%s`'%i[len(P):] for i in sorted(c.EXC)),'',
'Doubtful among these, for the reader: `WIRE-020` (names kinds 7, 12 and 14 as not summed), `ENGINE-OPS-062` to `-064` (`card.limit` beside later kinds), `INV-023`, `STMT-025` (reworded throughout, the same at one clearing an approval), `PROOF-186` (its part without a version also speaks at 6).','',
'## Marked lines that defer to a changed section','','74 lines that stay `[x]` name no later version but refer to a section of a design page to which the merge added text (`cites.txt`). I read the lines (not their sections) of about 40 that defer to the proof, world and engine pages: each names its own rows, kinds, set or version, or is about a file at hand. Of those that defer to `rules-design.md`, `ENGINE-OPS-006` and `-007` were opened (they name the checks for "the run\'s `R`"); the others bound their versions or carry an exception, or speak of no version (`ENGINE-RUN-002`, `-038`, `-050` and `-098`: what the section derives from the parameters, to which the merge added slots of later versions).']
open('REOPENED.md','w').write('\n'.join(out)+'\n')
