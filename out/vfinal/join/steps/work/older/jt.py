"""examples of 11 and 13 on a joined model"""
import sys,os
U='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/gym/card-year/third-model/'
for d in ('approval-parts','approval-kinds','disputes','joined'): sys.path.insert(0,U+d)
import joined_examples as ex, joined_a, joined_b
which=sys.argv[1]; M={'A':joined_a,'B':joined_b}[which].Model
what=sys.argv[2]
if what=='kinds':
    import kinds_joined as K, kinds_examples as own
    K.Model=M
    own.REFUSED.append(sys.modules[M.__module__].Refused)
    for at in map(int,sys.argv[3].split(',')):
        K.Played.at=at; n=v=0; bad=[]
        for s in own.sections():
            c,e=own.example(s,K.Played); n+=1; v+=c
            if e: bad.append((s.split(':')[0],e[:2]))
        print(which,at,n,v,len(bad),*bad[:6],sep='\n  ')
else:
    import disputes_examples as E
    import front_a
    n=v=0; bad=[]
    lanes={}
    for s in E.sections():
        try: c,e=E.example(s,ex.chipped(lambda par:M(**{'F':0,**par,'R':int(sys.argv[3]) if par['R']==11 else par['R']})))
        except Exception as x:
            import traceback; c,e=0,[repr(x),traceback.format_exc()[-400:]]
        n+=1; v+=c
        if e: bad.append((s.split(':')[0],e[:2]))
    print(which,n,v,len(bad),*bad[:int(sys.argv[4]) if len(sys.argv)>4 else 6],sep='\n  ')
