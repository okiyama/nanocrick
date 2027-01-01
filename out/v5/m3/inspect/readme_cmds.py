# Runs the README's commands on versions 4 and 5 and looks for every shown line, in order, in what the program prints.
# usage: readme_cmds.py REPO   (the release binary must be built)
import re,subprocess as s,sys,shutil
R=sys.argv[1]; B=f"{R}/target/release/card-year"; t=open(f"{R}/gym/card-year/README.md").read()
for d in "demo-expiry late demo-limits demo-change".split(): shutil.rmtree(f"{R}/target/card-year/{d}",ignore_errors=True)
part=t[t.index("## Rules version 4: the expiry"):]
steps=[]
for b in re.findall(r"```console\n(.*?)```",part,re.S):
    for c in re.split(r"^\$ ",b,flags=re.M)[1:]:
        cmd,_,out=c.partition("\n"); steps.append((cmd.split(" -- ",1)[1].split(),[l for l in out.split("\n") if l.strip()]))
# `check` of demo-change is said to stand between its two `run` commands
k=next(i for i,(c,_) in enumerate(steps) if c[0]=="check"); ck=steps.pop(k)
j=next(i for i,(c,_) in enumerate(steps) if "--stop-at-epoch" in c); steps.insert(j+1,ck)
bad=0
for c,want in steps:
    r=s.run([B,*c],cwd=R,capture_output=True,text=True); got=[l.rstrip() for l in r.stdout.split("\n")]; at=0; miss=[]
    for w in want:
        if w=="…": continue
        try: at=got.index(w.rstrip(),at)+1
        except ValueError: miss.append(w)
    bad+=bool(miss); print("exit",r.returncode,"MISSING" if miss else "ok",len([w for w in want if w!="…"]),"lines:"," ".join(c)); [print("    ",m) for m in miss]
for a in (["run","--world","expiry","--kill-seed","7","--dir","target/card-year/demo-expiry"],["run","--world","fees","--hold-days","5","--dir","target/card-year/refused"],["run","--world","fees","--uncleared-permille","5","--dir","target/card-year/refused"]):
    r=s.run([B,*a],cwd=R,capture_output=True,text=True); print("exit",r.returncode," ".join(a),"|",([l for l in r.stdout.split("\n") if l.startswith("digest")] or r.stderr.strip().split("\n"))[-1][:160])
print("bad",bad)
