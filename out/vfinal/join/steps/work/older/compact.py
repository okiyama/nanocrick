import re
def c(t):
    t=re.sub(r' \(`(u8|u16|u32|u64|i64|i32)` at (record )?bytes? [\d` ,to]+\)','',t)
    t=re.sub(r'Where the run parameter `R` is ([^,]*),',lambda m:'['+m[1].replace(' or higher','+').replace(' or lower','-')+']',t)
    t=t.replace('when a CHECKPOINT is accepted in any stream (a barrier),','BAR').replace('the card year shall','SHALL').replace('When an effective TICK (an accepted TICK whose timestamp is after the last effective one) is applied','TICK').replace('when an effective TICK is applied','TICK').replace('approval','appr').replace('APPROVAL.','A.').replace('settlement step','step')
    return t
