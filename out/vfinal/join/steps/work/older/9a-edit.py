# applies the edits of part (a); prints each change to a log
import re,sys,json
D='/tmp/claude-1000/s/932045526554/scratchpad/join/line9/docs/intent/gym/card-year/rules/'
T={};LOG=[]
def t(f):
    if f not in T: T[f]=open(D+f,encoding='utf-8').read()
    return T[f]
def r(f,old,new,why='',n=1):
    s=t(f); c=s.count(old)
    if c!=n: print('MISS',f,c,repr(old[:110])); return
    T[f]=s.replace(old,new); LOG.append((f,old,new,why))
def conf(f,key,new):
    """conflict block whose HEAD part holds key -> new (or 'HEAD')"""
    s=t(f)
    for m in re.finditer(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',s,re.S):
        if key in m[1]:
            T[f]=s[:m.start()]+(m[1] if new=='HEAD' else new(m[1]) if callable(new) else new)+s[m.end():]
            LOG.append((f,'CONFLICT '+key,'HEAD' if new=='HEAD' else 'joined','')); return
    print('NOCONF',f,key)
def one(a,b):
    def g(h):
        assert h.count(a)==1,(h.count(a),a); return h.replace(a,b)
    return g
G='rules-design.md'; S='rules-specs.md'; P='approval-parts-specs.md'; I='interest-specs.md'; F='refunds-specs.md'; H='refunds-design.md'; J='interest-design.md'

# ---- conflicts
conf(G,'Extended by',one('(rules version 8, interest)','(rules version 8, interest), `refunds-design.md` (rules version 9, merchant refunds)'))
conf(G,'The scope is',one("when the issuer's is late, and, from version 8 on, interest at one rate for each account.","when the issuer's is late, from version 8 on interest at one rate for each account, and from version 9 on the money that a merchant sends back."))
conf(G,'Each version contains',one(', and "version 8" every run with `R >= 8`',', "version 8" every run with `R >= 8`, and "version 9" every run with `R >= 9`'))
conf(G,'| 16 | 48',lambda h:h+'\nThat of a `REFUND` (version 9) is in `refunds-design.md` §4.\n')
conf(G,'| `32..40` |',one('nothing on APPROVAL |','nothing on APPROVAL, where settlement writes the first four bytes in version 9 |'))
conf(G,'Up to version 6 `settled_s`',lambda h:one('`approval-parts-design.md` §7 in version 7 and `interest-design.md` §6 in version 8.','`approval-parts-design.md` §7 in version 7, `interest-design.md` §6 in version 8 and `refunds-design.md` §7 in version 9.')(one('names in version 7, and `AUTH.rate` in version 8.','names in version 7, `AUTH.rate` in version 8, and those that `refunds-design.md` §6 names in version 9.')(h)))
conf(G,'The examples of version 4',one('those of version 8 in `interest-examples.md`.','those of version 8 in `interest-examples.md`, those of version 9 in `refunds-examples.md` and `refunds-interest-examples.md`.'))
conf(G,'| HR-18 |',lambda h:one('`R` 1, 2, 3, 4, 5, 6, 7 or 8;','`R` 1, 2, 3, 4, 5, 6, 7, 8 or 9;')(one('`stand-in-design.md` §2 |','`stand-in-design.md` §2; in version 9 `F` 0 to 65,535 |')(h)))
conf(G,'| HR-24 |',one('8, with these and interest |','8, with these and interest; 9, with these and merchant refunds |'))
conf(G,'A later area that keeps',lambda h:one('APPROVAL `1`, `51` |','APPROVAL `1` |')(one('WORLD `32..64` |','WORLD `32..64`; payload `16..64` of a `REFUND`, for the acquirer |')(h)))
conf(S,'WIRE-023',one('for 8 or higher `INTEREST-018`)','for 8 `INTEREST-018`, for 9 or higher `REFUND-024`)'))
for k in 'INV-002','INV-003','INV-013','INV-031': conf(S,k+'**','HEAD')
for k in 'LIFE-059','LIFE-072','LIFE-096': conf(P,k+'**','HEAD')
conf('mid-year-rule-specs.md','LIMIT-042','HEAD')
conf('approval-parts-design.md','A change of version',one('nor to or from version 8 |','nor to or from version 8 or 9 |'))

# ---- rules-design
r(G,'No change to or from version 7 or 8 is defined.','No change to or from version 7, 8 or 9 is defined.','decision 10')
r(G,'| 9 | version 7 and `refunds-design.md`:','| 9 | version 8 and `refunds-design.md`:','decision 1')
r(G,'the sections here name them where they join.\n\nIn a version 1 run','the sections here name them where they join.\n\nVersion 9 takes in the money that a merchant sends back for a purchase. All of its rules are in `refunds-design.md`, with the form that some rules of interest take beside them.\n\nIn a version 1 run','every other version has such a paragraph')
r(G,'when every opening has a rate of 0 (`interest-design.md` §1).\n','when every opening has a rate of 0 (`interest-design.md` §1). One with `R = 8` and one with `R = 9` and `F = 0` differ in `APPROVAL.last_cycle_posted` and `APPROVAL.last_cycle` alone (`refunds-design.md` §1).\n','decision 1')
r(G,'and V13 has one in version 8. In a run','and V13 has one in version 8 and one in version 9. In a run','REFUND-065')
r(G,'with V2, V3, V4, V13, V20, V24 and V25 in the form of that version. In a run with `R <= 8`','with V2, V3, V4, V13, V20, V24, V25, VI2 and VI5 in the form of that version. In a run with `R <= 8`','REFUND-094, -095')
r(G,'all of version 9, with V2, V3, V4, V13, V20, V24 and V25 in the form of that version and VR1 to VR8;','all of version 9, with the form that the lines of interest take beside refunds, V2, V3, V4, V13, V20, V24, V25, VI2 and VI5 in the form of that version, and VR1 to VR8;','REFUND-084 to -095')

# ---- rules-specs
r(S,'A line here, in `approval-life-specs.md`, `mid-year-rule-specs.md` or `approval-parts-specs.md` that says "where `R` is 8 or lower", or gives a range that ends with 8, has a counterpart there for 9 and higher; every other line that holds at version 7 holds at version 9 as well. No rules on this tree have the number 8.','A line here, in `approval-parts-specs.md` or in `interest-specs.md` that says "where `R` is 8 or lower" or "is 8", or gives a range that ends with 8, has a counterpart there for 9 and higher; every other line that holds at version 8 holds at version 9 as well.','decision 1; no line of approval-life-specs or mid-year-rule-specs ends at 8')

# ---- approval-parts-specs
r(P,'`STANDIN-…` and `INTEREST-…` abbreviate','`STANDIN-…`, `INTEREST-…` and `REFUND-…` abbreviate','header')
r(P,'have their counterparts for 8 and higher in `interest-specs.md`: `LIFE-040` in `INTEREST-001`, `LIFE-059` in `INTEREST-018`, `LIFE-070` in `INTEREST-012`, `LIFE-072` in `INTEREST-019` and `LIFE-096` in `INTEREST-040`. Every other line here that holds at version 7 holds at version 8 as well.','have their counterparts for 8 in `interest-specs.md` and for 9 and higher in `refunds-specs.md`: `LIFE-040` in `INTEREST-001` and `REFUND-003`, `LIFE-059` in `INTEREST-018` and `REFUND-024`, `LIFE-070` in `INTEREST-012` and `REFUND-028`, `LIFE-072` in `INTEREST-019` and `REFUND-034`, and `LIFE-096` in `INTEREST-040` and `REFUND-056`. `LIFE-051` and `LIFE-056` end at 8; their counterparts for 9 and higher are `REFUND-017` and `REFUND-023`. Every other line here that holds at version 7 holds at versions 8 and 9 as well.','the INTEREST lines end at 8')

# ---- mid-year, stand-in
M='mid-year-rule-specs.md'
r(M,'`SWITCH-…` and `INTEREST-…` abbreviate','`SWITCH-…`, `INTEREST-…` and `REFUND-…` abbreviate','header')
r(M,'`INTEREST-001` and `INTEREST-012` in `interest-specs.md`. Every line of `LIMIT` that says "5 or higher" holds at 6, 7 and 8.','`INTEREST-001` and `INTEREST-012` in `interest-specs.md`. For version 9 `LIMIT-001`, `LIMIT-006` and `LIMIT-037` have `REFUND-003`, `REFUND-017` and `REFUND-028` in `refunds-specs.md`. Every line of `LIMIT` that says "5 or higher" holds at 6, 7, 8 and 9.','the counterparts at 8 end at 8')
Z='stand-in-specs.md'
r(Z,'`STANDIN-…` and `INTEREST-…` abbreviate','`STANDIN-…`, `INTEREST-…` and `REFUND-…` abbreviate','header')
r(Z,'every other line here holds at versions 7 and 8 as well.','every other line here holds at versions 7, 8 and 9 as well.','decision 1')
r(Z,'but for what `INTEREST-039` states where `R` is 8 or higher.','but for what `INTEREST-039` states where `R` is 8 and `REFUND-054` where it is 9 or higher.','REFUND-054 speaks from 9 on')
r(Z,'`INTEREST-001` and `INTEREST-012` take their place where `R` is 8 or higher. Every other counterpart holds at version 8 as well.','`INTEREST-001` and `INTEREST-012` take their place where `R` is 8, and `REFUND-003` and `REFUND-028` where it is 9 or higher. `LIFE-051` and `LIFE-056` end at version 8; `REFUND-017` and `REFUND-023` take their place from 9 on. Every other counterpart holds at versions 8 and 9 as well.','the INTEREST lines end at 8')
r('stand-in-design.md','and for V13 version 8 (`interest-design.md` §8); the rest holds there as well.','and for V13 versions 8 (`interest-design.md` §8) and 9 (`refunds-design.md` §8); the rest holds there as well.','REFUND-065')
r('stand-in-examples.md','| `R = 9` | refused |','| `R = 10` | refused |','decision 13')
r('approval-parts-examples.md','| 9 | 4 | 7 | refused |','| 10 | 4 | 7 | refused |','decision 13')
r('approval-life-examples.md','| 7 | 7 | refused |','| 10 | 7 | refused |','decision 13; version 7 is accepted')

# ---- interest-specs
r(I,'`STANDIN-…` and `INTEREST-…` abbreviate','`STANDIN-…`, `INTEREST-…` and `REFUND-…` abbreviate','header')
r(I,'Every line of `stand-in-specs.md` that says "6 or higher" holds beside the lines here.','Every line of `stand-in-specs.md` that says "6 or higher" holds beside the lines here. A line here that says "`R` is 8" has its counterpart for 9 and higher in `refunds-specs.md`, whose last table names it, and a line that cites it means that counterpart where `R` is 9 or higher; every other line here that holds at version 8 holds at version 9 as well.','decision 2')
r(I,'It *fails* when `z.new_balance` (`i64` at byte 16) is greater than `LEDGER.cycle_payments` (`i64` at byte 48).','It *fails* when `z.new_balance` (`i64` at byte 16) is greater than `LEDGER.cycle_payments` (`i64` at byte 48); where `R` is 9 or higher `REFUND-088` says when it fails.','decision 2, full-balance test')
r(I,'`INTEREST-075` compares the table with a count from the ingress before the barrier. Of an account `a`:','`INTEREST-075` compares the table with a count from the ingress before the barrier. Where `R` is 9 or higher `REFUND-095` does so, with the refunds taken in as the paragraph *The recount with refunds* of `refunds-specs.md` says. Of an account `a`:','decision 5')
r(I,'`INTEREST-075` then asks nothing of LEDGER.','`INTEREST-075` then asks nothing of LEDGER, nor does `REFUND-095`.','decision 5')
bound=[]
for n in '012 018 019 020 021 028 032 039 040 065 066 067 068 070 072 075 077'.split():
    r(I,f'**NC-GYM-CARD-RULES-INTEREST-{n}** — Where the run parameter `R` is 8 or higher,',f'**NC-GYM-CARD-RULES-INTEREST-{n}** — Where the run parameter `R` is 8,','bound: version 9 has a line of its own')

# ---- interest-design
r(J,'APPROVAL is untouched: bytes 32 to 47 and 51 stay reserved and zero.','APPROVAL is untouched: at `R = 8` its bytes 32 to 47 and 51 stay reserved and zero. Version 9 uses 32 to 35 and 51 (`refunds-design.md` §5.2).','false at 9 (REFUND-022)')
r(J,"The rules of §5 and §6 stay as they are; each area says to which amounts they are applied.","The rules of §5 and §6 stay as they are; each area says to which amounts they are applied.",'')
a=t(J).index('**Merchant refunds** lower a balance'); b=t(J).index('**Returned payments.**')
old=T[J][a:b]
new='''**Merchant refunds** are version 9. They lower a balance and are no payment. A refund counts on every day that the step crediting it closes, as a payment does. Three places have a form of their own for it, and no cent of a refund enters two of them (`refunds-design.md` §11):

1. *The day's addition.* In a charged cycle `posted_balance` has the refund in it. In a free cycle the refunds of purchases of this cycle come off `cycle_purchases`, never below 0. What a step posts and gives back at once is left out of the days before it once and not twice.
2. *The full-balance test.* It compares `cycle_payments` with what is left of `z`: `z.new_balance − r`, never below 0, `r` being what refunds since the cut have taken from the statement: all of a refund that is not for a purchase of the running cycle. What exceeds the rest of the statement does not pass over to the first place.
3. *The unpaid part*: what is left of `z` less `cycle_payments`, times `z.due_day + 1 − z.cut_day`.

A closed cycle is not opened again: a refund gives back no interest that was charged earlier. The recount takes the refunds from the ingress, as it takes the payments (`refunds-design.md` §8.1).

'''
r(J,old,new,'decision 2; left is never below 0, and need 7 was missing')
r(J,'`LIFE-059`, `LIFE-072` and `LIFE-096`.\n','`LIFE-059`, `LIFE-072` and `LIFE-096`. The lines of `interest-specs.md` that end at version 8 because of refunds are in the last table of `refunds-specs.md`.\n','decision 2') if '`LIFE-059`, `LIFE-072` and `LIFE-096`.\n' in t(J) else print('J15?')

exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/9a-edit2.py',encoding='utf-8').read())

for f,s in T.items():
    assert '<<<<<<<' not in s and '>>>>>>>' not in s,f
    if '--write' in sys.argv: open(D+f,'w',encoding='utf-8').write(s)
if '--write' in sys.argv: json.dump(LOG,open('/tmp/claude-1000/s/932045526554/scratchpad/join/9a-log.json','w'),ensure_ascii=False)
print(len(LOG),'edits',sorted(T))
