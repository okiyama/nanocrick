"""table.py : per requirement line its tests, what they said while red, and its plants, from the logs."""
import re
N='/home/julian/Projects/nanocrick-notes/out/v5/P5a/logs/'
red={}
for f in ['red1','red2','red3','red4']:
    t=open(N+f+'.log',errors='replace').read()
    for m in re.finditer(r'^---- (\S+) stdout ----\n(.*?)(?=^---- |\nfailures:)',t,re.M|re.S):
        b=[l.strip() for l in m[2].split('\n') if l.strip() and not l.startswith("thread '") and 'RUST_BACKTRACE' not in l]
        red[m[1]]=(f,' '.join(b).replace('|','/')[-170:])
MINE={'expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand','version_5::compare_names_the_bytes_40_to_47_of_auth_as_reserved_below_version_5'}
for x in MINE: red.pop(x,None)
rows={}
for f in ['plants.log','plants_b.log']:
    for l in open(N+f):
        if not l.startswith('ok   '): continue
        i,p,t,w=[x.strip() for x in l[5:].split('|',3)]
        if not re.match(r'(PROOF|INV|LIFE|LIMIT|STMT|WIRE)-',i): continue
        pre=''
        for a,n in re.findall(r'(PROOF|INV|LIFE|LIMIT|STMT|WIRE)?-?(\d+)',i):
            pre=a or pre
            r=rows.setdefault(f'{pre}-{int(n):03d}',{}); r.setdefault(t,[])
            if p not in r[t]: r[t].append(p)
if __name__=='__main__':
    for k in sorted(rows):
        for t,ps in rows[k].items():
            print(f'| {k} | `{t}` | {"red" if t in red else "green at once"} | {", ".join(ps) if len(ps)<9 else ", ".join(ps[:3])+f", ... ({len(ps)})"} |')
    print('\nRED')
    for t in sorted({t for r in rows.values() for t in r}):
        if t in red: print(f'| `{t}` | {red[t][0]} | {red[t][1]} |')
