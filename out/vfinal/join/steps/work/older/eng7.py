import re
R='/tmp/claude-1000/s/932045526554/scratchpad/join/line7/docs/intent/gym/card-year/'
def load(p): return open(R+p,encoding='utf-8').read()
class F:
    def __init__(s,p): s.p=p; s.t=load(p)
    def r(s,a,b,n=1):
        assert s.t.count(a)==n,(s.p,s.t.count(a),a[:90]); s.t=s.t.replace(a,b)
    def c(s,start,b):   # the conflict whose HEAD side begins with start
        ms=[m for m in re.finditer(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n.*?=======\n.*?>>>>>>> [^\n]*\n',s.t,re.S) if m[1].startswith(start)]
        assert len(ms)==1,(s.p,start,len(ms)); m=ms[0]
        s.t=s.t[:m.start()]+(b(m[1]) if callable(b) else b)+s.t[m.end():]
    def end(s): assert '<<<<<<<' not in s.t,s.p; open(R+s.p,'w',encoding='utf-8').write(s.t)

d=F('engine/engine-design.md')
def x(t,*ab):
    for a,b in ab:
        assert t.count(a)==1,a; t=t.replace(a,b)
    return t
d.c('**The addressed slots.**',lambda t:x(t,('or at `R >= 6` of an `ADVICE` (`NC-GYM-CARD-ENGINE-SETTLE-089`), and the id','at `R >= 6` also of an `ADVICE` (`NC-GYM-CARD-ENGINE-SETTLE-089`) and at `R >= 7` of a `REVERSAL` (`NC-GYM-CARD-ENGINE-SETTLE-111`), and the id')))
d.c('pub const RULES_VERSIONS','pub const RULES_VERSIONS: RangeInclusive<u32> = 1..=7;\n')
d.c('- **Kinds.** Code 5',lambda t:x(t,('for versions 2 to 6 and `None`','for versions 2 to 7 and `None`'),('for versions 5 and 6 alone, code 7 `Some(RecordKind::Advice)` for version 6 alone.','for versions 5 to 7 alone, code 7 `Some(RecordKind::Advice)` for versions 6 and 7 alone. What version 7 adds is in §11.4.'),('because bytes `16..20` are reserved for a `CLEARING` and an `ADVICE` at every version and for the authorization legs below version 6.','because bytes `16..20` are reserved for an `ADVICE` at every version, for the authorization legs below version 6, and for a `CLEARING` below version 7.')))
d.c('- `../rules/rules-design.md`;','- `../rules/rules-design.md`; `../rules/mid-year-rule-design.md`; `../rules/year-change-design.md`; `../rules/approval-parts-design.md`; `../decisions/intake-and-settlement.md`; `../world/world-design.md`; `../proof/proof-design.md`\n')
# the table of versions
d.r("| | `R = 1` | `R = 2` | `R = 3` | `R = 4` | `R = 5` | `R = 6` |\n|---|---|---|---|---|---|---|","| | `R = 1` | `R = 2` | `R = 3` | `R = 4` | `R = 5` | `R = 6` | `R = 7` |\n|---|---|---|---|---|---|---|---|")
for a,b in (('the others keep names, masks and scratch | as at 5 |','as at 5'),('lets an answer time stand on the authorization legs |','as at 6, and checks 8 as a `REVERSAL` and lets a clearing name its part (§11.1)'),
            ('within limits it counts on AUTH `32..39` (§3.2) |','as at 6'),('notes its result for the issuer (§3.5) | as at 5 |','as at 6'),
            ('where there is one, and takes the advice |','as at 6, and takes parts and reversals (§11.1)'),('a step that closes a day sets two counters on AUTH to 0 (§4.3) |','as at 6, but posts part by part and releases what is left or taken back (§11.2)')):
    d.r(a+'\n',a+' '+b+' |\n')
d.r("| `card.edge` | rejects `category_code` 5 and 6 |","| `card.edge` | rejects `category_code` 5 to 8 |") if False else None
d.r("A run of version 7 has the chain, names, masks and scratch of version 5. `card.edge`, `card.issuer` and settlement do more in it; §11 has all of it.\n\n","")
d.r("It needs nothing of the engine that version 5 does not.\n","It needs nothing of the engine that version 5 does not.\n\nA run of version 7 has the chain, names, masks and scratch of version 6. `card.edge`, `card.issuer` and settlement do more in it; §11 has all of it.\n")
d.r("| `CLEARING` | §5.5 there | `DROP` |\n","| `CLEARING` | §5.5 there; at `R >= 7` `../rules/approval-parts-design.md` §6 | `DROP` |\n")
d.r("(`NC-GYM-CARD-ENGINE-OPS-092`) | `DROP` (`NC-GYM-CARD-ENGINE-OPS-093`) |\n","(`NC-GYM-CARD-ENGINE-OPS-092`) | `DROP` (`NC-GYM-CARD-ENGINE-OPS-093`) |\n| `REVERSAL` at `R >= 7` | `../rules/approval-parts-design.md` §6 (§11.1) | `DROP` |\n")
d.r("an `AUTH_RECORD`, a `CLEARING`, in version 7 also a `REVERSAL`, or, at `R >= 6`, an `ADVICE` addressed to it,","an `AUTH_RECORD`, a `CLEARING`, at `R >= 6` an `ADVICE` or at `R >= 7` a `REVERSAL` addressed to it,")
d.r("**Which approvals can be due.** An approval is *due* when, after the window close, the confirm or the post rule of `rules-design.md` §6.3 applies to it.","**Which approvals can be due.** An approval is *due* when, after the window close, the confirm or the post rule of `rules-design.md` §6.3 applies to it; for `R >= 7` §11.3 has two rules more.")
d.r("**Versions 5 and 7** have no run parameter of their own, so nothing travels but `R`. Limits, parts and reversals come as records.","**Versions 5 and 7** bring no run parameter of their own. Limits, parts and reversals come as records.")
d.r("one with rules version 6 also the parameters of stand-in, and no other does","one with rules version 6 or higher also the parameters of stand-in, and no other does")
d.r("is one whose `params.rules` is `Rules::of(7)`, for example.","is one whose `params.rules` is `Rules::of(8)`, for example.")
d.r("For any number but 1 to 6 the answers are those for 1. For the other kinds of slots they answer for 5 and 6 as for 4. For 7 they answer as for 5, but for the APPROVAL fields of §11.4.","For any number but 1 to 7 the answers are those for 1. For the other kinds of slots they answer for 5 and 6 as for 4. For 7 they answer as for 6, but for the APPROVAL fields of §11.4.")
d.r("/// The kinds of a rules version in code order: seven for 6, six for 5,","/// The kinds of a rules version in code order: eight for 7, seven for 6, six for 5,")
# section 11
d.r("The chain, the partitions, the masks and the scratch bytes are those of version 5. Version 6 is no version of the program: `run_constants` refuses it like any other unknown number (`NC-GYM-CARD-ENGINE-RUN-274`).","The chain, the partitions, the masks and the scratch bytes are those of version 6, and so is all that the network does for a late issuer. The program runs the versions 1 to 7 (`NC-GYM-CARD-ENGINE-RUN-274`).")
d.r("| the checks of version 5, but `part` can be 0 to 31 and `more` 0 or 1 (`NC-GYM-CARD-ENGINE-OPS-111`) | the checks of an `AUTH_RECORD` |","| the checks of version 6, but `part` can be 0 to 31 and `more` 0 or 1 (`NC-GYM-CARD-ENGINE-OPS-111`) | the checks of an `ADVICE` |")
d.r("For every other kind the four do what they do at `R = 5` (","For every other kind the four do what they do at `R = 6` (")
d.r("- **Nothing remembered.** Which parts were taken","- **An advice after a part or a reversal.** It sets its bit and leaves the rest of the slot, as at `R = 6`. What follows for an approval by the network is settlement's (`../rules/approval-parts-design.md` §7).\n- **Nothing remembered.** Which parts were taken")
d.r("At `R <= 5` it applies the two rules of `rules-design.md` §6.3 and the expiry, and what version 7 adds","*Confirm* is that of version 6, so an approval by the network waits for its advice. At `R <= 6` the handler applies the two rules of `rules-design.md` §6.3 and the expiry, and what version 7 adds")
d.r("It writes the bytes that it writes at `R = 5`: `state`,","It writes the bytes that it writes at `R = 6`: on APPROVAL and LEDGER `state`,")
d.r("- Until the next step an approval becomes due only by an `AUTH_RECORD`, a `CLEARING` or a `REVERSAL` addressed to it,","- Until the next step an approval becomes due only by an `AUTH_RECORD`, a `CLEARING`, an `ADVICE` or a `REVERSAL` addressed to it,")
d.r("At `R >= 7` an approval is due when one of the first four rules would change it (`NC-GYM-CARD-ENGINE-SETTLE-112`).","At `R >= 7` an approval is due when one of the first four rules would change it (`NC-GYM-CARD-ENGINE-SETTLE-112`). An approval by the network that waits for its advice is not, also when a reversal is in its slot: no rule changes it before the advice or a part comes.")
d.r("pub mod approval_legs { // bits 0 and 1, and from rules version 7 on:","pub mod approval_legs { // bits 0 to 2, and from rules version 7 on:")
d.r("pub enum RecordKind { /* 1 to 6 */ Reversal = 8 }","pub enum RecordKind { /* 1 to 7 */ Reversal = 8 }")
d.r("- **Kinds.** Code 8 names `Reversal` for version 7, code 7 no kind at any version (`NC-GYM-CARD-ENGINE-RUN-277`). `Reversal` is addressed to `SlotKind::Approval` and its name is `REVERSAL`. `RecordKind::all(7)` holds the six kinds of version 5 and `Reversal`.","- **Kinds.** Code 8 names `Reversal` for version 7 and no kind for any other number (`NC-GYM-CARD-ENGINE-RUN-277`). `Reversal` is addressed to `SlotKind::Approval` and its name is `REVERSAL`. `RecordKind::all(7)` holds the seven kinds of version 6 and `Reversal`.")
d.r("- **Payload.** `reserved_is_zero()` of a `LegPayload` looks at payload bytes 16 to 63 at every version. For a `CLEARING` at version 7 `card.edge` looks at 18 to 63 and at the two values.","- **Payload.** `reserved_is_zero()` of a `LegPayload` looks for a `CLEARING` at version 7 at payload bytes 18 to 63, and `card.edge` judges the two values before them. For a `REVERSAL` it looks at 16 to 63.")
d.r("No change of version to or from 7 is defined, so","A year can change its version from 4 to 5 or from 5 to 6 (§5.7, §5.8), and no change to or from 7 is defined. So")
d.r("| **Noted kinds** | 3, 4 and 8 |","| **Noted kinds** | 3, 4, 7 and 8 |")
d.r("| **`RULES_VERSIONS`** | A list with a gap | A range `1..=7` with a refusal of 6 beside it | One place says which versions exist. |\n","")
d.end()

s=F('engine/engine-specs.md')
s.r("A line that names no value of `R` holds for all six.","A line that names no value of `R` holds for all seven.")
s.r("A slot is *noted* when a `pull` of that source returned a record with `category_code` 3 or 4, or where `R` is 6 or higher 7, whose `domain_id` is that APPROVAL slot; at `R` 7 or higher `NC-GYM-CARD-ENGINE-SETTLE-111` adds a `category_code`, and `NC-GYM-CARD-ENGINE-SETTLE-112` says which approvals are due there. Below that an approval is *due* when,","A slot is *noted* when a `pull` of that source returned a record with `category_code` 3 or 4, or where `R` is 6 or higher 7, whose `domain_id` is that APPROVAL slot. Where `R` is 7 or higher, `NC-GYM-CARD-ENGINE-SETTLE-111` adds a `category_code` and `NC-GYM-CARD-ENGINE-SETTLE-112` says which approvals are *due*. Where it is lower, an approval is *due* when,")
def line(i,a,b):
    ls=s.t.split('\n'); k=[n for n,l in enumerate(ls) if l[6:].startswith('**NC-GYM-CARD-ENGINE-%s**'%i)]
    assert len(k)==1,i; assert ls[k[0]].count(a)==1,(i,a,ls[k[0]]); ls[k[0]]=ls[k[0]].replace(a,b); s.t='\n'.join(ls)
for i in ('OPS-021','OPS-113','OPS-119','TICK-064','RUN-273'): line(i,'Where `R` is 5 or lower','Where `R` is 6 or lower')
line('OPS-096','Where `R` is 6 or higher','Where `R` is 6'); line('TICK-045','Where `R` is 6 or higher','Where `R` is 6')
for i in ('OPS-112','OPS-118'): line(i,'at `R` = 5','at `R` = 6')
line('TICK-039','and `../rules/stand-in-design.md` §6 prescribe','`../rules/stand-in-design.md` §6 and, where `R` is 7 or higher, `../rules/approval-parts-design.md` §7 prescribe')
line('RUN-229','with `R` = 6 and one','with `R` 6 or higher and one')
line('RUN-232','whose rules version 6 manifest differs','whose manifest has rules version 6 or higher and differs')
line('RUN-274','If `run_constants` is given a `Manifest` whose rules version is 6, then it shall return `CARD-E-MANIFEST` (exit code 65).','`RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 7 and no other.')
line('RUN-277',', and `None` for code 7 at every version from 1 to 7.','.')
line('RUN-278','as at rules version 5.','as at rules version 6.')
s.end()

c=F('card-year-design.md')
c.c('| 2 | Transaction',lambda t:x(t,("rules 2.2.2 and 2.3 and the definition of stand-in read as text, for the global text and that of the United States Region; rules 2.7 to 2.9, 2.10.1.1 and 2.11.2 read as a summary of the global text","rules 2.2.2 and 2.3 and the definition of stand-in read as text, for the global text and that of the United States Region; rules 2.7 to 2.11.2 and 3.15.1 read as text")))
c.c('Retrieval date',"Retrieval date of tier 3: 2026-12-23; of the 2024 rule, the two orders of 2024, 1026.14, 1026.60 and Supplement I as of 2024-05-01: 2026-12-25. Tiers 0 to 2: listings read on 2026-12-25; no document retrieved and no SHA-256 obtained, but for the Mastercard rules. The rules named above were read as text on 2026-12-30, in the document of 9 June 2026 with SHA-256 `bba82793625e3e41747beca388ff5e7260c55571000c685f98ea9faa15e910fa`.\n")
c.r(" *Read as text*: the text of the named rules was read in a saved copy of the document, by rule number; what it does not say is stated where it is used.","")
c.r("cited by rule number and paraphrased, never copied into the repository, and without a claim of conformance.","cited by rule number and paraphrased, never copied into the repository, and without a claim of conformance; what it does not say is stated where it is used.")
c.r("reversal and clearing in parts are rules version 7 (`rules/approval-parts-design.md`, `decisions/approval-life.md`).","reversal and clearing in parts are rules version 7 and stand on version 6 (`rules/approval-parts-design.md`, `decisions/approval-life.md`).")
c.end()
a=F('decisions/approval-life.md')
a.r("**Reversal and clearing in parts are rules version 7**, which stands on version 5. The number 6 is held for stand-in.","**Reversal and clearing in parts are rules version 7**, which stands on version 6. A part or a reversal can reach the issuer before the advice of an approval that the network gave. The part is posted and ends the approval, and the reversal waits for the advice (`../rules/approval-parts-design.md`).")
a.end()
print('ok')
