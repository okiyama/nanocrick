"""How often does a limit in PAYOUT-143 bite? Counts, on drawn runs of rdense.py, take-backs whose stays is cut above (to what the refund takes off) or below (to -debit)."""
import rdense,cured,sys,collections
n=collections.Counter(); seen=[]
old="max(-r.debit, min(r.refund_amount - r.debit, stays))"
M=cured.make((old,"SEE(r, stays, max(-r.debit, min(r.refund_amount - r.debit, stays)))"))
def SEE(r,raw,cut): n['all']+=1; n['above']+=raw>cut; n['below']+=raw<cut; raw!=cut and seen.append((seed,raw,cut)); return cut
M.__init__.__globals__['SEE']=SEE
for seed in range(int(sys.argv[1]),int(sys.argv[1])+int(sys.argv[2])): rdense.run(rdense.draw(seed),M)
print(dict(n),seen[:20])
