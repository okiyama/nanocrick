import re
D='/home/claude/nc/wt/sk-approval-life/docs/intent/gym/card-year/rules/'
OLD="Provisional: built on the draft's recommended option. Julian has not ruled.\n"
NEW="Provisional: built on the draft's recommended option, except that a posted part or a partial reversal does not renew the term of a hold, where the draft has a posted part renew it (`approval-life-design.md` §9, question 7). Julian has not ruled.\n"
f=D+'approval-life-specs.md'; t=open(f,encoding='utf8').read()
def rep(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:90]); t=t.replace(a,b)
rep(OLD,NEW)
rep("| `SETTLE-032` to `SETTLE-047`, `SETTLE-056` | hold for states 0, 1 and 3; state 4 is added |","| `SETTLE-032` to `SETTLE-047`, `SETTLE-056` | hold for states 0, 1 and 3, `SETTLE-046` for every state; state 4 is added |")
rep("| `INV-008`, `INV-009`, `INV-016` | hold |","| `STMT-025`, `STMT-027` | hold | replaced by \"statements\" |\n| `INV-008`, `INV-009`, `INV-016` | hold |")
rep("and the list of parameters in `INV-021` | replaced by \"invariants\" | the same |","and the list of parameters in `INV-021` | replaced by \"invariants\" | the same |\n| `INV-019`, `INV-020`, `INV-021` | hold for the invariants of `rules-specs.md` that are not replaced; \"invariants\" says the same for those of this document | the same |")
rep("An approval has *ended* when its `state` is 2, 3, 4 or 5.","An approval has *ended* when its `state` is 2, 3, 4 or 5. An approval *stands at* `stands = max(0, request_amount − reversed_amount)`, from the `u32` at bytes 4 and 28 of its slot, on exact integers. A barrier is *clean* when no accepted data record stands between it and the last effective TICK before it, or between it and the start of the stream when no effective TICK precedes it, as in `INV-014`.")
rep("opened through a summarising reader and not as text (`approval-life-design.md` §11).","read only through a summarising reader: nobody has compared a line here with its wording (`approval-life-design.md` §11).")
for i in ("053","054"):
    m=re.search(r'LIFE-%s\*\*.*'%i,t).group(0)
    rep(m,m.replace("each on the slot as the rule before left it,","each on the slot as the rule before left it, all lines of one rule judging their conditions on the slot as it was before that rule,"))
rep("as the hold, also when `APPROVAL.reversed_amount` (`u32` at byte 28) is not 0.","as the hold, also when `APPROVAL.reversed_amount` (`u32` at byte 28) is not 0, in which case the release rule of the same step lowers it.")
rep("when a settlement step applies the confirm rule to an approval, the card year shall set `APPROVAL.settled_s`","when the confirm rule of a settlement step moves an approval from `APPROVAL.state` (`u8` at byte 48) 0 to 1 or 3, the card year shall set `APPROVAL.settled_s`")
rep("is other than 1 (`OPEN`), so that an approval without its `AUTH_RECORD` record stays `PENDING`.","is other than 1 (`OPEN`), so that the expiry rule leaves an approval without its `AUTH_RECORD` record in the state in which it finds it.")
SR=" The manual was read only through a summarising reader."
rep("*Source: Transaction Processing Rules 2.8 and 2.10.1.1: the period runs from the approval, and a partial presentment does not restart it.*","*Source: house rule, provisional (`approval-life-design.md` §9, question 7). Transaction Processing Rules 2.8 and 2.10.1.1, read only through a summarising reader, are reported to count the period from the approval and to keep every part within it; that a part does not restart the period is inferred from that report.*")
rep("*Source: Transaction Processing Rules 2.8 and 2.9: only a further preauthorization extends the period.*","*Source: house rule, provisional (`approval-life-design.md` §9, question 7). Transaction Processing Rules 2.8 and 2.9, read only through a summarising reader, are reported to let a further preauthorization extend the period; that a partial reversal does not is inferred from that report.*")
rep("act as `SETTLE-032` to `SETTLE-048` and `SETTLE-056` state. *Source: house rule.*","act as `SETTLE-032` to `SETTLE-047` and `SETTLE-056` state. *Source: house rule.*\n- [ ] **NC-GYM-CARD-RULES-LIFE-122** — Where the run parameter `R` is 4, when the post rule reaches an approval whose `APPROVAL.posted` (`u32` at byte 56) is not 0, the card year shall change nothing on its behalf by this rule, whatever its `APPROVAL.state` (`u8` at byte 48). *Source: house rule, as `SETTLE-046`.*")
rep("## LIFE: the release rule (version 5)\n\n`stands = max(0, request_amount − reversed_amount)`, from the `u32` at bytes 4 and 28 of the slot, on exact integers, is what the approval still stands at. `rest`","## LIFE: the release rule (version 5)\n\nIn the lines of this section `rest`")
rep("nothing from `APPROVAL.posted` (`u32` at byte 56) on its account.","nothing from `APPROVAL.posted` (`u32` at byte 56) because of that `REVERSAL`; a `PAYMENT` to the account is credited as without it.")
rep("greater than `stands`, the card year shall set bit 1","greater than `stands = max(0, request_amount − reversed_amount)` (the `u32` at bytes 4 and 28), the card year shall set bit 1")
rep("when the over-clearing rule reaches an approval for which one of these conditions does not hold, the card year","when the over-clearing rule reaches an approval with `APPROVAL.state` (`u8` at byte 48) 0, 1 or 3, or with bit 0 (`NO_APPROVAL`) of its `flags` set, or with `APPROVAL.posted` (`u32` at byte 56) at most `max(0, request_amount − reversed_amount)` (the `u32` at bytes 4 and 28), the card year")
rep("## LIFE: what does not depend on order","""## LIFE: statements (version 5)

- [ ] **NC-GYM-CARD-RULES-LIFE-120** — Where the run parameter `R` is 5, when a cycle closes for an account, the card year shall write into `STATEMENT.purchases` (`i64` at byte 8) the sum of the amounts `d` that the post rule added to `APPROVAL.posted` (`u32` at byte 56) of the account's approvals in the settlement steps after the one that cut the account's previous statement, up to and including the current one (for the first statement: in all steps so far; for a statement cut in the same step as the previous one: 0), so that an approval posted to in two cycles gives each statement only what that cycle added, whatever the timestamps of its `CLEARING` records. *Source: house rule, as `STMT-025` and `STMT-027`.*
- [ ] **NC-GYM-CARD-RULES-LIFE-121** — Where the run parameter `R` is 5, when a cycle closes for an account, the card year shall write into `STATEMENT.purchase_count` (`u16` at byte 36) the number of pairs of an approval of the account and a settlement step in which the post rule added an amount greater than 0 to that approval, over the same steps as for `STATEMENT.purchases`, so that several parts of one approval posted by one step count once. *Source: house rule, as `STMT-025`.*

## LIFE: what does not depend on order""")
rep("the second and the third read the table of an earlier barrier as well. *Clean* is used as in `INV-014`.","`LIFE-101`, `LIFE-102` and `LIFE-119` read the table of an earlier barrier of the same stream as well.")
rep("or `START_NS` when that is 0, and `settled_s` the `u32` at byte 60: no open approval","or `START_NS` when that is 0, and `settled_s` the `u32` at byte 60, evaluated on exact integers, so that a negative difference satisfies it: no open approval")
rep("greater than at the earlier one: no hold expires too soon. *Source: house rule.*","greater than at the earlier one: no hold expires too soon. *Source: house rule.*\n- [ ] **NC-GYM-CARD-RULES-LIFE-119** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each approval with `APPROVAL.state` (`u8` at byte 48) 1 (`OPEN`) both at an earlier barrier of the stream and at this one shall have the same `APPROVAL.settled_s` (`u32` at byte 60) at both, also when its `APPROVAL.posted` (`u32` at byte 56) or its `APPROVAL.hold` (`u32` at byte 52) differs: nothing renews the term. *Source: house rule, provisional (`approval-life-design.md` §9, question 7).*")
rep("and no approval is cleared for more than it stands at at the end of the stream,","and no approval has at the end of the stream an `APPROVAL.clearing_amount` (`u32` at byte 16) greater than `max(0, request_amount − reversed_amount)` (the `u32` at bytes 4 and 28),")
m=re.search(r'- \[ \] \*\*NC-GYM-CARD-RULES-LIFE-118\*\*.*',t).group(0)
P="- [ ] **NC-GYM-CARD-RULES-LIFE-%d** — "
new=[
(123,"If at least one accepted data record, whether or not it changed a slot, stands between a barrier (accepted CHECKPOINT) and the last effective TICK before it, or between the barrier and the start of the stream when no effective TICK precedes it, then a checker of the card year's invariants shall not report `LIFE-107`, `LIFE-109` or `LIFE-112` as violated at that barrier. *Source: house rule, as `INV-019`.*"),
(124,"If a checker of the card year's invariants is given a table without its stream and without a statement that its barrier is clean, then it shall not report `LIFE-107`, `LIFE-109` or `LIFE-112` as violated. *Source: house rule, as `INV-020`.*"),
(125,"Where the run parameter `R` is 4, when a checker of the card year's invariants is given the bytes of one table and the run parameters of `LIFE-116`, and nothing else, it shall evaluate the invariants that `INV-021` names for `R = 3`, except `INV-011` and `INV-013`, and `LIFE-100`, `LIFE-103`, `LIFE-104`, `LIFE-105` and `LIFE-115`. *Source: house rule.*"),
(126,"Where the run parameter `R` is 5, when a checker of the card year's invariants is given the bytes of one table and the run parameters of `LIFE-116`, and nothing else, it shall evaluate the invariants that `INV-021` names for `R = 3`, except `INV-008`, `INV-009`, `INV-011` and `INV-013`, and `LIFE-100`, `LIFE-104`, `LIFE-106`, `LIFE-108`, `LIFE-110`, `LIFE-111`, `LIFE-113`, `LIFE-114` and `LIFE-115`. *Source: house rule.*"),
(127,"If a checker of the card year's invariants is given no table of an earlier barrier of the same stream, then it shall not report `LIFE-101`, `LIFE-102` or `LIFE-119` as violated. *Source: house rule.*"),
(128,"Where the run parameter `R` is 4, a checker of the card year's invariants shall evaluate none of `LIFE-106` to `LIFE-114` and name none of them, neither as evaluated nor as skipped; where `R` is 5, it shall do the same with `LIFE-103`, `LIFE-105`, `INV-008`, `INV-009` and `INV-016`. *Source: house rule, as `INV-038`.*"),
]
rep(m,"\n".join(P%i+x for i,x in new)+"\n"+m)
# say at each citation of rules 2.8 to 2.10 how the manual was read
out=[]
for l in t.split('\n'):
    if l.startswith('- [ ]') and re.search(r'Transaction Processing Rules 2\.',l) and 'summarising reader' not in l:
        assert l.endswith('.*'),l[-80:]; l=l[:-1]+SR+'*'
    out.append(l)
t='\n'.join(out)
open(f,'w',encoding='utf8').write(t)
ids=re.findall(r'^- \[ \] \*\*NC-GYM-CARD-RULES-LIFE-(\d+)',t,re.M)
print(len(ids),sorted(map(int,ids))==list(range(1,129)), t.count(SR.strip()))
for g in ('approval-life-design.md','approval-life-examples.md'):
    s=open(D+g,encoding='utf8').read(); assert s.startswith(OLD); open(D+g,'w',encoding='utf8').write(NEW+s[len(OLD):])
