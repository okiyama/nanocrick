import sys; sys.path.insert(0,'.')
import joined_a,joined_b,joined_examples as X
pages=sys.argv[1:] or ['payments-examples.md']
for n,M in (('A',joined_a.Model),('B',joined_b.Model)):
    for p in pages:
        o=X.play(p,lambda par:M(**par)); bad=[x for x in o if x[2]]
        print(n,p,len(o),sum(x[1] for x in o),'bad',len(bad)); 
        for x in bad[:6]: print('  ',x[0],str(x[2][:3])[:400])
