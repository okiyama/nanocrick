"""How many due tests an exchange can meet: every cycle day, order day, TICK gap up to 45 days before the applying step, ANSWER_DAYS 50, silence.
A calendar simulation: one statement a month, cut at the end of the step that closes the cycle day, due by HR of the 21 days."""
import sys; sys.dont_write_bytecode=True
from cardrules import dom, epoch_day, civil
def due(cut,cyc):
    e=cyc+23 if cyc<=5 else cyc-5; u=cut+21
    while dom(u)!=e: u+=1
    return u
def tests(start,cyc,g0,A,ad):
    """steps: daily, but one step closes g0..A; order applied at A."""
    last=None; n=[]; E=A+ad; cred=None; d=start; 
    while d<=E+40:
        hi=A if d==g0 else d
        S=hi+1; applied = hi>=A
        for x in range(d,hi+1):
            openx = applied and x<E
            if x==E: cred=last and last[0]
            if last and last[1]==x and (openx or (x>=E and cred==last[0])): n.append(last[0])
            if dom(x)==cyc: last=(0 if last is None else last[0]+1, due(S,cyc))
        d=hi+1
    return n
worst={}
for y in (2027,2028):
    for cyc in range(1,29):
        for off in range(0,62,1):
            A=epoch_day(y,3,1)+off if False else epoch_day(y,1,20)+off
            for g in (0,1,5,9,10,11,15,20,28,31,40,45):
                t=tests(epoch_day(y,1,20)-100,cyc,A-g,A,50); k=len(t)
                if k>=worst.get(g,(0,))[0] and k>worst.get(g,(0,))[0]: worst[g]=(k,y,cyc,civil(A),t)
print(*worst.items(),sep='\n')
