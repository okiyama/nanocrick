"""Scratch: the rules of version 7 (parts_a) under those of version 17 (complete_a), to play the printed examples."""
import sys
T=sys.argv[1]+'/gym/card-year/third-model/'
sys.path[:0]=[T+d for d in ('stand-in-complete','stand-in','approval-parts','mid-year-rule','approval-life')]
import complete_a as C, parts_a as P, complete_examples as ex
class J(P.Model,C.Model):
    def __init__(self,R=17,**kw): C.Model.__init__(self,R=R,**kw)
    def settle_approval(self,s,led,now,closes):
        if self.R<7: return C.Model.settle_approval(self,s,led,now,closes)
        return P.Model.settle_approval(self,s,led,now,closes)
    def confirm(self,s,led,now):
        if s.state==0 and s.response==6 and s.legs&5!=5: return
        if s.state==0 and s.legs&1 and s.response in (6,12):
            s.state,s.hold,s.settled_s=1,s.request_amount,now; led.confirmed_holds+=s.hold; return
        P.Model.confirm(self,s,led,now)
def make(p):
    return J(**p)
if __name__=='__main__':
    n=0
    for s in ex.sections():
        c,e=ex.example(s,make) if s.split('.')[0] not in ex.SPECIAL else (0,[])
        n+=c
        for x in e: print(s.split('.')[0],x)
    print(n)
    k,c,e=ex.older(make); print(k,c)
    for x in e: print(x)
