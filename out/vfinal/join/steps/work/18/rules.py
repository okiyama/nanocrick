"""Step 18: the rules files.  usage: rules.py CLONE"""
import re,sys
R=sys.argv[1]+'/docs/intent/gym/card-year/rules/'; bad=0
def ed(f,*p):
    global bad
    t=open(R+f,encoding='utf-8').read()
    for a,b in p:
        if t.count(a)!=1: bad+=1; print('!!',f,t.count(a),a[:130]); continue
        t=t.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(t)
def line(f,i,*p):
    global bad
    t=open(R+f,encoding='utf-8').read(); m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-RULES-%s\*\*.*$'%i,t,re.M); l=m[0]
    for a,b in p:
        if l.count(a)!=1: bad+=1; print('!!',i,l.count(a),a[:120]); continue
        l=l.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(t[:m.start()]+l+t[m.end():])
def after(f,i,*new):
    t=open(R+f,encoding='utf-8').read(); m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-RULES-%s\*\*.*\n'%i,t,re.M)
    open(R+f,'w',encoding='utf-8').write(t[:m.end()]+''.join('- [ ] **NC-GYM-CARD-RULES-%s** — %s\n'%x for x in new)+t[m.end():])
S='account-openings-specs.md'; W='Where the run parameter `R` is 18 or higher, '
# lines of the versions before
line('stand-in-complete-specs.md','STANDIN-113',('and 5, 6 and 7 for day 1, 2 and 3 of a marked block.','and 5, 6 and 7 for day 1, 2 and 3 of a marked block, and, where `R` is 18 or higher, for bytes 46 to 47 (`OPEN-026`).'))
line('stand-in-complete-specs.md','STANDIN-114',('and reserved bytes 30 to 31,','and bytes 30 to 31, reserved where `R` is 17 and `LEDGER.opening_day` (`OPEN-002`) where it is higher,'))
line('stand-in-complete-specs.md','STANDIN-138',('bytes 16 to 23 and 28 to 31, and, where `R` is 14','bytes 16 to 23 and 28 to 31, and, where `R` is 18 or higher, for an `ACCOUNT_OPEN` bytes 46 to 47, and, where it is 14'),('a DISP or a TOKEN line','a DISP, a TOKEN or an OPEN line'))
line('stand-in-complete-specs.md','STANDIN-157',('bytes 28 to 29 of LEDGER slots and','bytes 28 to 29 and, where `R` is 18 or higher, 30 to 31 of LEDGER slots and'),('DISP or TOKEN line','DISP, TOKEN or OPEN line'))
line('entry-limits-specs.md','ENTRY-026',('as `STANDIN-113` states at `R = 17`','as `STANDIN-113` states at `R = 18`'))
line('entry-limits-specs.md','ENTRY-039',('names for its kind at `R = 17`','names for its kind at `R = 18`'),('a TOKEN or an ENTRY line','a TOKEN, an OPEN or an ENTRY line'))
line('entry-limits-specs.md','ENTRY-040',('bytes 32 to 45 and 48 to 63 of an AUTH slot','bytes 32 to 45 and 48 to 63 of an AUTH slot, its bytes 46 to 47 by an `ACCOUNT_OPEN`,'))
line('entry-limits-specs.md','ENTRY-041',('names for `R = 17`','names for `R = 18`'),('TOKEN or ENTRY line','TOKEN, OPEN or ENTRY line'))
line('entry-limits-specs.md','ENTRY-051',('names for `R = 17`','names for `R = 18`'),('so that 46 to 47 are the reserved bytes of an AUTH slot (V13)','so that an AUTH slot has no reserved byte (V13)'))
line('tokens-specs.md','TOKEN-063',('48 to 63 of an AUTH slot and,','48 to 63 of an AUTH slot, where `R` is 18 or higher its bytes 46 to 47 by an `ACCOUNT_OPEN`, and,'))
line('tokens-specs.md','TOKEN-073',('and 32 to 35 of the WORLD slot and,','and 32 to 35 of the WORLD slot and, where it is 18 or higher, bytes 30 to 31 of every LEDGER slot and 46 to 47 of every AUTH slot and,'),('so that 39 and 46 to 47 are the reserved','so that 39 and, where `R` is 17 or lower, 46 to 47 are the reserved'))
line('disputes-specs.md','DISP-045',('its bytes 28 to 29 excepted where `R` is 17 or higher.','its bytes 28 to 29 excepted where `R` is 17 or higher and 30 to 31 where it is 18 or higher.'))
line('disputes-specs.md','DISP-148',('and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks;','and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks, and where it is 18 or higher no `ACCOUNT_OPEN`, for which `OPEN-010` speaks;'))
line('interest-specs.md','INTEREST-030',('Where the run parameter `R` is 8 or higher and','Where the run parameter `R` is 8 to 17 and'))
line('second-rate-specs.md','OFFER-058',('or of an `ACCOUNT_OPEN` included.','or of an `ACCOUNT_OPEN` included, where `R` is 18 or higher but for the days that `OPEN-033` leaves out.'))
# its own
ed(S,('`LIFE-…`, `LIMIT-…`, `SWITCH-…` and `OPEN-…` abbreviate','`LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `DISP-…`, `PAY-…`, `OFFER-…` and `OPEN-…` abbreviate'),
 ('Every line of `rules-specs.md`, `approval-life-specs.md`, `mid-year-rule-specs.md` and `approval-parts-specs.md` that','Every line of the files of versions 1 to 17 that'))
line(S,'OPEN-001',('`N` is in `1 ..= 2,047` and every other run parameter is in the range that `WIRE-008` and `LIFE-002` give for `R = 4`, `HOLD_DAYS` and `1 + A × (2 + C + N) <= 2^32 − 1` included,','and every other run parameter is in the range that `STANDIN-096` gives for `R = 17`,'))
line(S,'OPEN-002',('as `WIRE-104` says','as `STANDIN-114` says'))
line(S,'OPEN-009',('the order that `LIFE-072` gives,','the order that `PAY-039` gives, or `OFFER-034` where `OFFERS` is 1,'))
line(S,'OPEN-015',('`R` is 7 in one and 18','`R` is 17 in one and 18'),('no account has an `AUTH.cycle_day` (`u8` at byte 1) that is the day of the month of a day `d` which a step of the run closes and for which `p / DAY_NS <= d <= START_DAY + opening_day − 2`,','there is for no account a day `d` which a step of the run closes, for which `p / DAY_NS <= d <= START_DAY + opening_day − 2`, and which comes before the day `START_DAY + opening_day − 2` or has its `AUTH.cycle_day` (`u8` at byte 1) as day of the month,'),('the run with `R = 7`.','the run with `R = 17`.'))
line(S,'OPEN-021',('beside the invariants that `LIFE-113` names, and name VO3','beside what `PAY-102` names for version 17, and name VO3'))
line(S,'OPEN-024',('violation of V13 (`INV-013`) alone','violation of V13 (`INV-013`, `INTEREST-068`, `REFUND-065`, `DISP-116` or `TOKEN-073`) alone'))
after(S,'OPEN-014',('OPEN-033',W+'when a settlement step processes a closed day `d` with `d < START_DAY + opening_day − 2` for the `LEDGER.opening_day` (`u16` at byte 30) of an account, the card year shall take the account as not open on that day in `PAY-049`, `PAY-050`, `PAY-133`, `PAY-134`, `DISP-097`, `DISP-098` and `OFFER-054` to `OFFER-057`, so that the days before the opening day bear no interest.'))
ed(S,('which bind the invariant checker.','which bind the invariant checker.') if 0 else ('## OPEN: cycle closes','## OPEN: cycle closes and the days that count'))
print('bad',bad)
