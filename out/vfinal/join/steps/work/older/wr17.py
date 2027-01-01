import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
import subs; from subs import sub,line
R='rules/'; C=R+'stand-in-complete-specs.md'; G='RULES-'
H='`R` is 12 or higher'; B='`R` is 12 to 16'
# older lines that 17 contradicts: they end at 16
for i in 'TOKEN-021 TOKEN-023 TOKEN-042 TOKEN-043 TOKEN-059 TOKEN-060 TOKEN-061 TOKEN-062 TOKEN-076 TOKEN-077'.split(): line(R+'tokens-specs.md',G+i,H,B)
line(R+'interest-specs.md',G+'INTEREST-014','`R` is 8 or higher','`R` is 8 to 16')
for i in 'LIFE-099 LIFE-101 LIFE-105 LIFE-112 LIFE-113'.split(): line(R+'approval-parts-specs.md',G+i,'`R` is 7 or higher','`R` is 7 to 16')
# lines that go on, with what 17 changes in them
line(R+'tokens-specs.md',G+'TOKEN-002','If the run parameter `R` is 12 and','If the run parameter `R` is 12 or higher and')
line(R+'tokens-specs.md',G+'TOKEN-073','bytes 48 to 63 of every AUTH slot excepted,','bytes 48 to 63 of every AUTH slot excepted and, where `R` is 17 or higher, bytes 28 to 29 of every LEDGER slot and 32 to 35 of the WORLD slot,')
line(R+'refunds-specs.md',G+'REFUND-056','leave every byte of its LEDGER slot unchanged','leave every byte of its LEDGER slot unchanged, its bytes 28 to 29 excepted where `R` is 17 or higher')
line(R+'approval-parts-specs.md',G+'LIFE-055','"an accepted `ADVICE` was received"','"an accepted `ADVICE` was received" (where `R` is 17 or higher, one to which `STANDIN-135` applies)')
# clauses about 17 on lines that end below it
line(R+'approval-life-specs.md',G+'LIFE-026',', its bytes 28 to 29 excepted where `R` is 17 or higher','')
line(R+'rules-specs.md',G+'INV-013',', its bytes 32 to 35 excepted where the run parameter `R` is 17 or higher','')
line(R+'rules-specs.md',G+'INV-013',', its bytes 28 to 29 excepted where `R` is 17 or higher','')
line(R+'stand-in-specs.md',G+'STANDIN-027',' was received", where `R` is 17 or higher one to which `STANDIN-135` applies, and keep',' was received", and keep')
sub(R+'rules-specs.md',("A line here, in `approval-life-specs.md` or in `stand-in-specs.md` that says \"where `R` is 16 or lower\", \"4 to 16\" or \"6 to 16\" has a counterpart there, and that file says how a line on `APPROVAL.flags` reads; every other line that holds at version 6 holds at version 17 as well.","A line here or in the file of another version that ends at `R` = 16 has a counterpart there, and that file says how a line on `APPROVAL.flags` or `AUTH.standin_count` reads; every other line that holds at version 12 holds at version 17 as well."))
sub(R+'tokens-specs.md',('These are the lines of rules version 12.','These are the lines of rules version 12. One that says "is 12 to 16" has its counterpart in `stand-in-complete-specs.md`, and a line that cites it means that one where `R` is 17 or higher.'))
sub(R+'interest-specs.md',('every other line here that holds at version 8 holds at version 9 as well.','every other line here that holds at version 8 holds at version 9 as well. `INTEREST-014` ends at 16; its counterpart is `STANDIN-114` in `stand-in-complete-specs.md`.'))
sub(R+'approval-parts-specs.md',('Every other line here that holds at version 7 holds at versions 8 and 9 as well.','Every other line here that holds at version 7 holds at versions 8 and 9 as well. One that says "is 7 to 16" has its counterpart in `stand-in-complete-specs.md`.'))
sub(R+'approval-parts-specs.md',('`STANDIN-058` to `STANDIN-064`, `LIFE-074` and `LIFE-117` state','`STANDIN-058` to `STANDIN-064`, `STANDIN-142` to `STANDIN-145`, `LIFE-074` and `LIFE-117` state'))
# the head of version 17's own file
sub(C,('- `AUTH.standin_count` in a line of `stand-in-specs.md` is the low five bits of AUTH byte 38 (`STANDIN-113`).','- `AUTH.standin_count` in a line of another file, "`u8` at byte 38" there, is the low five bits of AUTH byte 38 (`STANDIN-113`).'),
 ('`LIFE-015`, `LIFE-023`, `STANDIN-062`, `STANDIN-065`, `STANDIN-066`)','`LIFE-015`, `LIFE-023`, `STANDIN-062`, `STANDIN-065`, `STANDIN-066`, `LIFE-079`, `LIFE-099`, `LIFE-105`, `LIFE-119`)'),
 ('A line there that ends at version 16 has its counterpart here (the table at the end), and a line that cites such a line means the counterpart where `R` is 17 or higher.','A line there that ends at version 16 has its counterpart here (the table at the end), and a line that cites such a line, or one that ended earlier and leads to it, means the counterpart where `R` is 17 or higher.'))
def L(i,*p):
    for a,b in p: line(C,G+'STANDIN-'+i,a,b)
L('096',('exists at `R = 6` other','exists at `R = 12` other'),('that `STANDIN-005` gives,','that `TOKEN-001` gives, `(A − 1) div I <= 99,999,999`,'))
L('100',('`R` is 6 in one','`R` is 12 in one'))
L('105',('2, 3, 4, 5, 6, 7 and 17','2, 3, 4, 5, 6, 7, 8, 11, 12 and 17'))
L('113',('as `STANDIN-026` states it, but','as `TOKEN-023` states it, but'))
L('114',('as `WIRE-104` states it, but for bytes 28 to 31,','as `INTEREST-014` states it, but for bytes 28 to 31,'))
L('117',('7 `STANDIN_DECLINED`, 12','7 `STANDIN_DECLINED`, 9 `DECLINED_CREDENTIAL`, 10 `DECLINED_CONTROL`, 12'))
L('118',('and byte 38 of the slot alone,','byte 38 and, where the record carries a number, bytes 48 to 55 of the slot alone,'),('`AUTH.standin_sum` (`u32` at byte 32) byte 38','`AUTH.standin_sum` (`u32` at byte 32), byte 38'))
L('121',('when a routed, late `AUTH_DECIDE` record has','when an accepted `AUTH_DECIDE` record is one of those of `TOKEN-041` and has'))
L('124',('is routed and in time, `STANDIN-051`','is routed and in time and carries no token that is not good, `STANDIN-051`'),('whichever of the codes 1, 2, 3 and 5 the credit decision gives','whichever of the codes 1, 2, 3, 5, 9 and 10 the issuer gives'))
L('125',('is not routed, or is in time while','is not routed, or carries a token that is not good, or is in time while'))
L('127',('the entries 0, 1 to 5, 7 and 12','the entries 0, 1 to 5, 7, 9, 10 and 12'))
L('138',('those that `STANDIN-057` names','those that `TOKEN-062` names'),('as an AUTH, a LIMIT or a STANDIN line states','as an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND, a FRONT or a TOKEN line states'))
L('146',('applies the post rule or the expiry rule to','applies the post rule, the release rule, the over-clearing rule or the expiry rule to'))
L('147',('2 to 5, 7 to 11 or 13 to 15 (8 to 11, 13 and 14, which','2 to 5, 7 to 11 or 13 to 15 (8, 11, 13 and 14, which'))
L('151',('as the confirm, post and expiry rules of the same step left them','as the rules of the same step for approvals (`LIFE-072`) left them'))
L('157',('those that `STANDIN-072` names for `R = 6`','those that `TOKEN-059` names for `R = 12`'),('as a SETTLE, STMT, LIFE, LIMIT or STANDIN line states','as a SETTLE, STMT, LIFE, LIMIT, STANDIN, INTEREST, REFUND or TOKEN line states'))
L('160',('the routed `AUTH_DECIDE` records in time whose `n`','the routed `AUTH_DECIDE` records in time that carry no token that is not good and whose `n`'),('and the days that each effective TICK closes,','which token is good as the `CREDENTIAL` records and the effective TICKs before the record make it (`TOKEN-029`, VT2), and the days that each effective TICK closes,'))
L('163',('other than 4 and 15','other than 4, 9 and 15'))
L('164',('shall satisfy `STANDIN-079` with','shall satisfy `LIFE-099` with'))
L('166',('shall satisfy `STANDIN-081` with','shall satisfy `LIFE-101` with'))
L('169',('where the clearings of a stream satisfy the conditions of `STANDIN-085`, `APPROVAL.flags` (`u8` at byte 50) of every APPROVAL slot shall be 0','for an APPROVAL slot of a stream that satisfies the conditions of `LIFE-112`, `APPROVAL.flags` (`u8` at byte 50) shall be 0'),('and 0, 1, 32 or 33 where it is 6','and 0, 1, 5, 32, 33 or 37 where it is 6'))
L('170',('what `STANDIN-086` names for `R = 6`, with VS7','what `TOKEN-077` names for `R = 12`, with VS7'),('in the forms of `STANDIN-164`, `STANDIN-165`, `STANDIN-166` and `STANDIN-168`, and name','in the forms of `STANDIN-164`, `STANDIN-165`, `STANDIN-166` and `STANDIN-168` and VP2 in that of `STANDIN-179`, name as skipped what `TOKEN-077` does but for VS3, VS4 and VS6, and name'))
L('173',('(`INV-013`) alone','(`INV-013`, `INTEREST-068`, `REFUND-065` or `TOKEN-073`) alone'))
s=open(subs.D+C,encoding='utf-8').read()
k=s.index('- [ ] **NC-GYM-CARD-RULES-STANDIN-167**')
s=s[:k]+"- [ ] **NC-GYM-CARD-RULES-STANDIN-179** — Where the run parameter `R` is 17 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each APPROVAL slot with `APPROVAL.state` (`u8` at byte 48) 5 (`REVERSED`) shall satisfy `LIFE-105` with a `response` of 12 allowed beside 1 (VP2).\n"+s[k:]
open(subs.D+C,'w',encoding='utf-8').write(s)
T=[('| `WIRE-104` | `STANDIN-114` |','| `INTEREST-014` | `STANDIN-114` |'),('| `STANDIN-018` | `STANDIN-105` |','| `TOKEN-021` | `STANDIN-105` |'),('| `STANDIN-026` | `STANDIN-113` |','| `TOKEN-023` | `STANDIN-113` |'),('| `STANDIN-028` | `STANDIN-117` |','| `TOKEN-060` | `STANDIN-117` |'),('| `STANDIN-034` | `STANDIN-118` |','| `TOKEN-043` | `STANDIN-118` |'),('| `STANDIN-039` | `STANDIN-121` |','| `TOKEN-042` | `STANDIN-121` |'),('| `STANDIN-057` | `STANDIN-138` |','| `TOKEN-062` | `STANDIN-138` |'),('| `STANDIN-063` | `STANDIN-147` |','| `TOKEN-061` | `STANDIN-147` |'),('| `STANDIN-072` | `STANDIN-157` |','| `TOKEN-059` | `STANDIN-157` |'),('| `STANDIN-077` | `STANDIN-163` |','| `TOKEN-076` | `STANDIN-163` |'),('| `STANDIN-079` | `STANDIN-164` |','| `LIFE-099` | `STANDIN-164` |'),('| `STANDIN-081` | `STANDIN-166` |','| `LIFE-101` | `STANDIN-166` |\n| `LIFE-105` | `STANDIN-179` |'),('| `STANDIN-085` | `STANDIN-169` |','| `LIFE-112` | `STANDIN-169` |'),('| `STANDIN-086` | `STANDIN-170` |','| `LIFE-113`, `TOKEN-077` | `STANDIN-170` |')]
sub(C,*T)
print('bad',subs.bad)
