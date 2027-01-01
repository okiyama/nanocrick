import json,subprocess,re,sys
sys.path.insert(0,'.')
root=sys.argv[1]
def end(t,i):
    d=0
    while True:
        if t[i] in '{[(': d+=1
        if t[i] in '}])':
            d-=1
            if d==0 and t[i]=='}': return i+1
        if t[i]==';' and d==0: return i+1
        i+=1
while True:
    out=subprocess.run(['cargo','check','-p','nc-gym-card','--lib','--message-format=json'],cwd=root,capture_output=True,text=True).stdout
    found={}
    for l in out.splitlines():
        m=json.loads(l)
        if m.get('reason')!='compiler-message': continue
        m=m['message']
        if m['level']=='error': print(m['rendered']); sys.exit(1)
        if (m.get('code') or {}).get('code')!='dead_code': continue
        for s in m['spans']:
            if '/proof/change' in s['file_name'] and s['is_primary']: found.setdefault(s['file_name'],set()).add((s['line_start'],m['message'][:60]))
    if not found: break
    for f,rows in found.items():
        p=f'{root}/{f}'; t=open(p).read(); lines=t.split('\n')
        for n,msg in sorted(rows,reverse=True):
            l=lines[n-1]
            if 'field' in msg: del lines[n-1]; continue
            a=n-1
            while a>0 and re.match(r'\s*(///|//|#\[)',lines[a-1]): a-=1
            rest='\n'.join(lines[n-1:]); e=end(rest,0); after=rest[e:].split('\n')
            lines=lines[:a]+after[1:] 
        open(p,'w').write('\n'.join(lines))
    print({f:len(r) for f,r in found.items()})
