import pickle,difflib,collections,sys,re
bas,old,acq,new,ach,achg,ch=pickle.load(open('/home/julian/projects/cy-scratch/reader19.XaEJ/ids.pkl','rb'))
def ed(a,b):
    a,b=a.split(' '),b.split(' ')
    o=[]
    for t,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
        if t!='equal': o.append('['+' '.join(a[i:j])+' => '+' '.join(b[k:l])+']')
    return ' '.join(o)
mode=sys.argv[1]
if mode=='world':
    g=collections.defaultdict(list)
    for k in ch:
        if 'WORLD' in k: g[ed(old[k][0][1],new[k][0][1])].append(k[13:])
    for e,ks in sorted(g.items(),key=lambda x:-len(x[1])): print(len(ks),' '.join(ks[:6]),'::',e[:1500])
if mode=='other':
    for k in ch:
        if 'WORLD' not in k and 'RULES' not in k: print(k[13:],'::',ed(old[k][0][1],new[k][0][1])[:2500])
if mode=='unch':
    for k in achg:
        if k in old and new[k]==old[k]: print(k[13:],'::',ed(bas[k][0][1],acq[k][0][1])[:600],'\n    LINE NOW:',new[k][0][1][:260])
if mode=='ach':
    for k in ach: print(k[13:],'::',ed(acq[k][0][1],new[k][0][1])[:2500])
