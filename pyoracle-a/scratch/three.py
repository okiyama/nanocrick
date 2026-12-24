import sys, os, random; sys.path.insert(0, os.path.expanduser('~/projects/card-year-run/pyoracle-a'))
import fuzz as f; o = f.o
for k in (170, 674, 698):
    rng = random.Random(5*1_000_003+k); i = k % len(f.SHAPES); t = f.manifest(f.SHAPES[i], i); p = o.read_params(f.edited(t, b'').encode())
    d = f.stream(rng, p, rng.choice((300,1500,4000) if p.A < 10 else (6000,20000,40000))); r = f'runs/x{k}'; os.makedirs(r)
    open(r+'/ingress.bin','wb').write(d); open(r+'/ingress.manifest','w').write(f.edited(t, d))
    q = f.sh(f.B,'run','--dir',r,'--keep-images','all'); m = f.sh('python3','oracle.py',r,'--out',f'out/x{k}','--epochs','all'); c = f.sh('./compare.sh',r,f'out/x{k}')
    print(k, 'run exit', q.returncode, '|', c.stdout.splitlines()[-1], '| digests equal:', [l for l in q.stdout.splitlines() if l[:6]=='digest']==[l for l in m.stdout.splitlines() if l[:6]=='digest'], '|', [l for l in open(r+'/ingress.manifest') if 'records_checkpoint' in l])
