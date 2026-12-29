"""compare.py BASE_LOG NEW_LOG: every test of the leg by target and name, its state at the base and now."""
import re,sys
def read(path):
    target='?'; states={}
    for l in open(path,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+) \((?:\S*/build/([^/]+)/)?',l)
        if m: target=f'{m.group(2)}: {m.group(1)}'; continue
        m=re.search(r'Doc-tests (\S+)',l)
        if m: target='doc '+m.group(1); continue
        m=re.match(r'test (.+?)(?: - should panic)? \.\.\. (.*)$',l)
        if m:
            s=m.group(2); key=(target,m.group(1))
            if key in states: print('twice:',key)
            states[key]='red' if s.startswith('FAILED') else 'ignored' if s.startswith('ignored') else 'green' if s.startswith('ok') else 'unclear: '+s
    return states
b,n=read(sys.argv[1]),read(sys.argv[2])
c=lambda d:{s:sum(v==s for v in d.values()) for s in sorted(set(d.values()))}
print('base:',len(b),c(b)); print('new: ',len(n),c(n))
red_b={k for k,v in b.items() if v=='red'}; red_n={k for k,v in n.items() if v!='green' and v!='ignored'}
def show(t,ks):
    print(f'\n{t}: {len(ks)}'); [print('  ',*k) for k in sorted(ks)]
show('red or unclear now and not red at the base',red_n-red_b)
show('red at the base and green now',{k for k in red_b if n.get(k)=='green'})
show('red at the base and absent now',{k for k in red_b if k not in n})
show('red at both',red_n&red_b)
show('at the base and no longer there (green or ignored then)',{k for k in b if k not in n and k not in red_b})
show('new',{k for k in n if k not in b})
show('green at the base and ignored now',{k for k in b if b[k]=='green' and n.get(k)=='ignored'})
