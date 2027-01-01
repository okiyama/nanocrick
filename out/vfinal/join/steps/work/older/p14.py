import sys; sys.path.insert(0,'.')
import joined_examples as x, joined_a, joined_b
M={'a':joined_a.Model,'b':joined_b.Model}[sys.argv[1]]
page=sys.argv[2]; only=sys.argv[3:]
R=x.play(page, lambda par: M(**par)); bad=0; n=0
for name,c,err in R:
    c,err=(c,err) if isinstance(c,int) else (err,c)
    n+=c if isinstance(c,int) else 0
    if err and (not only or name in only):
        bad+=1; print(name,c,str(err[:3])[:400])
print(len(R),'examples',n,'values',bad,'differ')
