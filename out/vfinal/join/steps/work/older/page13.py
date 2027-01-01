import re
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R={}
for k,c in re.findall(r'^(\S+) exit (\d+)',open(S+'reports/13-checks/ALL').read(),re.M): R[k]=c
bad={k for k in R if R[k]!='0'}-{'numbers-older'}
print('runs',len(R),'bad',bad); assert not bad
head=open(S+'head13.txt').read().strip(); misread=open(S+'misread13.txt').read().strip(); rust=open(S+'rust13.txt').read().strip(); cmp_=open(S+'cmp13.txt').read().strip()
checks='''| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,13,17,20,21 --read` | no errors; 66 lists and 7 sentences, all read |
| `kinds_joined.py` | 82 of 82 at 13, 17 and 20, 8,596 values each; J1 to J3, 62 values; the four older pages as above |
| `kinds_check.py examples`, `raised`, `planted`, `vectors`, `seven`, `due` | 82 of 82 in both models of the lane, 8,596 values; 4,125 numbers raised, each noticed; 19 planted images, each named by its invariant alone; 160 vectors, 0 differences; the version 7 examples as the design says |
| `kinds_check.py compare 200`, `misreadings 60` | '''+cmp_+'; '+misread+''' |
| `kinds_lines.py`, `checks/old_lines_v13.py` | above |
| `kinds_prose.py` | 849 numbers raised, each noticed; planted images, wrong programs and version 7 cases right |
| `kinds_world.py`, `attacks 20` | the stays floor is met; kinds 125 to 135, 20 targets each, as their rows say |
| Scripts of the other versions | '''+', '.join('`%s`'%k for k in R if not k.startswith('kinds'))+''': all right but `numbers-older`, which fails with a missing name as it did at step 21 |
| Rust | '''+rust+' |'
h=open(S+'13-head.md').read().replace('@@CHECKS@@',checks).replace('@@HEAD@@',head)
assert '@@' not in h
open(J+'steps/13.md','w').write(h.rstrip()+'\n\n## Clock\n\nBegun 31 December, 18:23; commit '+open(S+'commit13.txt').read().strip()+'. No suspend in between.\n\n'+open(S+'13-annex.md').read())
