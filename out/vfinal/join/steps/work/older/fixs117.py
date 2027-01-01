def ed(f,*prs):
    s=open(f).read()
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: print('ERR',f,s.count(a),a[:90]); continue
        s=s.replace(a,b)
    open(f,'w').write(s)
T='gym/card-year/third-model/stand-in-complete/'; P='docs/intent/gym/card-year/rules/stand-in-complete-'
ed(T+'complete_a.py',"        if not self.application(rec[:20] + b'\\2' + rec[21:]):   # formed like the AUTH_DECIDE it answers\n",
"        amount = rec[24:32] if any(rec[24:32]) else b'\\1' + bytes(7)      # 0 answers an extension for 0 (LIFE-218)\n        if not self.application(rec[:20] + b'\\2' + rec[21:24] + amount + rec[32:]):    # formed like the AUTH_DECIDE it answers\n")
ed(T+'complete_b.py',"2 if self.late else cat, val, sec, flags)","2 if self.late else cat, val or int(self.late), sec, flags)")
ed(P+'examples.md',"| 1 Jan 09:30 | amount 0 | dead letter, reason 11 |","| 1 Jan 09:30 | amount 0, as the answer to an extension for 0 has it (`LIFE-218`) | dropped |")
ed(P+'design.md',"A record with a wrong slot, amount or byte is a dead letter with reason 11, as for the other kinds (`STANDIN-104` to `STANDIN-108`; example S117).","A record with a wrong slot, amount or byte is a dead letter with reason 11, as for the other kinds (`STANDIN-104` to `STANDIN-108`; example S117); the amount 0 is a good one, since an extension can ask for 0 (`LIFE-218`).")
