import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
sub('DISP-163',"plus the approval's *new money*, and in a cycle that is free on `q` the new money alone, which is what was posted","plus the approval's *new money*, and where a line takes only the disputes with `shown_on = j`, as `DISP-092` and `DISP-098` do for a free cycle, the new money alone; this is what was posted")
# --- lines of other files that end at version 10
to10=[('REFUND-%03d'%i) for i in (2,8,20,24,34,39,46,47,48,50,52,56,59,62,63,64,66,67,84,85,88,89,94,95)]
for i in to10: sub(i,"`R` is 9 or higher","`R` is 9 or 10")
for i in ('REFUND-017','REFUND-054','REFUND-065'): sub(i,"`R` is 9 to 11","`R` is 9 or 10")
sub('REFUND-065',", and its byte 1 where `R` is 10 or higher,",", and its byte 1 where `R` is 10,")
sub('REFUND-056',", its bytes 28 to 29 excepted where `R` is 17 or higher","")
sub('REFUND-012',"(`1 + A × (2 + C + N) ..= slot_count − 1`)","(`1 + A × (2 + C + N) ..= A × (2 + C + N + F)`)")
sub('REFUND-049',"by `REFUND-048`,","by `REFUND-048`, or by `DISP-100` where `R` is 11 or higher,")
sub('REFUND-051',"take into the required amount every refund","take into the required amount, or into `Q` of `DISP-087` where `R` is 11 or higher, every refund")
sub('REFUND-055',"and bytes 0 to 47, 51 and 60 to 63 of every REFUND slot unchanged","and bytes 0 to 47, 51 and 60 to 63 of every REFUND slot unchanged, bytes 28 to 31 of a REFUND slot excepted where `R` is 11 or higher (`DISP-156`)")
sub('REFUND-087',"into the additions of `REFUND-084` and `REFUND-085`","into the additions of `REFUND-084` and `REFUND-085`, or of `DISP-097` and `DISP-098` where `R` is 11 or higher,")
sub('REFUND-090',"take into what is left of the statement every refund","take into what is left of the statement, or into `B` of `DISP-086` where `R` is 11 or higher, every refund")
sub('REFUND-091',"until the account's next cycle close, also when nothing is left of the statement after the refund","until the account's next cycle close, also when nothing is left of the statement after the refund, unless `DISP-091` or `DISP-093` changes it where `R` is 11 or higher")
sub('REFUND-092',"falls by the refund's amount alone","falls by the refund's amount alone, less its `debit` where `R` is 11 or higher (`DISP-157`)")
sub('REFUND-083',"so that no waiting and no unnamed refund lowers it; no rule of version 9 asks for it","so that no waiting and no unnamed refund lowers it; no rule of version 9 or 10 asks for it")
sub('FRONT-043',"`R` is 10 or 11","`R` is 10"); sub('FRONT-051',"`R` is 10 or 11","`R` is 10")
sub('WIRE-007',"if the `slot_count` of the run, `1 + A × (2 + C + N)` where the run parameter `R` is 10 or lower and `1 + A × (2 + C + N + D)` where it is 11 or higher, evaluated","if `1 + A × (2 + C + N)`, evaluated")
f='rules/refunds-specs.md'
txt(f,"their counterparts for 10 and higher are in `front-of-path-specs.md`, and a line that cites one of them means the counterpart where `R` is 10 or higher.","their counterparts for 10 and higher are in `front-of-path-specs.md`, and a line that cites one of them means the counterpart where `R` is 10 or higher. A line that says \"is 9 or 10\" has its counterpart for 11 and higher in `disputes-specs.md`, where a refund meets a dispute (`DISP-146`).")
save()
