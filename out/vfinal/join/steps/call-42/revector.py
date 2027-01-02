"""Plays the records of the committed vectors.json of credit-balance/ again on both models of that folder, requires them equal, and changes the slots and the
hash of the table alone. Run in the folder: python3 revector.py"""
import sys, json, hashlib; sys.path.insert(0,'.')
import credit_check as k
import credit_judge as j
five=k.five; d=json.load(open('vectors.json')); n=0
for v in d['vectors']:
    recs=[bytes.fromhex(r).ljust(128,b'\0') for r in v['records']]
    runs=[j.ex.five.play(make,v['params'],recs,[(v['params']['R'],None)]) for make in (k.new_a,k.new_b)]
    assert runs[0]==runs[1],v['name']
    new=five.pack(runs[0],recs,v['params'],v['name']); odd={x for x in new if new[x]!=v[x]}
    assert odd<={'slots','table_sha256'} and new.keys()==v.keys(),(v['name'],odd); n+=bool(odd); v.update(new)
t=open('vectors.json').read(); head=t[:t.index('"vectors": [\n')]
open('vectors.json','w').write(head+'"vectors": [\n'+',\n'.join(json.dumps(v,separators=(',',':')) for v in d['vectors'])+'\n]}\n'); print(len(d['vectors']),'vectors,',n,'with other slots')
