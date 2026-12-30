# python3 -I complete.py WORKTREE : fields and codes from the CODE and slot tables, against rows of the mapping
import re,sys
W=sys.argv[1]; R=W+'/docs/intent/gym/card-year/rules/'
m=open(R+'wire-edge-mapping.md').read()
sec={}
for h in re.split(r'^(?=#{2,3} )',m,flags=re.M):
    if h.startswith('#'): sec[h.split('\n')[0]]=h
def first(h): return [c.split('|')[1] for c in sec[h].split('\n') if c.startswith('| ')][1:]
def H(s): return next(h for h in sec if s in h)
want={'AUTH_DECIDE`':'sequence_id timestamp_ns primary_value account_slot approval_slot merchant mcc issuer','CLEARING':'sequence_id timestamp_ns primary_value account_slot approval_slot merchant mcc issuer',
'`ACCOUNT_OPEN':'sequence_id timestamp_ns domain_id primary_value cycle_day','`PAYMENT':'sequence_id timestamp_ns domain_id primary_value account_slot payment_number','LIMIT_SET':'sequence_id timestamp_ns domain_id primary_value','`TICK':'sequence_id timestamp_ns','`CHECKPOINT':'sequence_id timestamp_ns'}
for k,fs in want.items():
    r=' '.join(first(H(k)))
    for f in fs.split():
        if f'`{f}`' not in r: print('no row in',H(k),':',f)
abi=open(W+'/crates/nanocrick-abi/src/lib.rs').read() if 0 else ''
import subprocess
src=subprocess.run(['grep','-rhoPz',r'pub struct WireRecord \{[^}]*\}',W+'/crates/nanocrick-abi/src'],capture_output=True,text=True).stdout
env=re.findall(r'pub (\w+):',src); print('WireRecord',env)
common=' '.join(first(H('What Every Record Has')))+' '.join(first(H('AUTH_DECIDE`')))
for f in env:
    if f'`{f}`' not in common: print('envelope field without row:',f)
lay=open(W+'/gym/card-year/src/wire/layout.rs').read()
known=set(env)|set(re.findall(r'(?:pub fn |=> |, )(?:set_)?([a-z_]\w+)',lay))|set(re.findall(r'`(\w+)`',''.join(open(R+f).read() for f in('rules-design.md','approval-life-design.md','mid-year-rule-design.md'))))
for n in sorted(set(re.findall(r'`([A-Za-z]\w*)`',m))):
    if n not in known: print('name not in rules or code:',n)
for f in('rules-design.md','mid-year-rule-design.md'):
    for c,n in set(re.findall(r'(\d+) `(DECLINED_\w+|APPROVED)`',open(R+f).read())):
        if f'{c} `{n}`' not in sec[H('Response codes')]: print('code missing',c,n)
