import hashlib,glob,re
D='/tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/run/target/tmp/'
d=[p for p in glob.glob(D+'*/generate-5-0/ingress.manifest')][0]
L=dict(l.split(' = ',1) for l in open(d).read().splitlines() if ' = ' in l); order=[l.split(' = ')[0] for l in open(d).read().splitlines()]
L['accounts']='1000'; L['end_date']='2028-01-31'
base=order[order.index('seed'):order.index('prompt_max_s')+1]
pay=['payer_classes','payment_lead_weights','payment_late_max_days','payment_stop_max','payment_over_max','payment_split_permille','payment_edge_permille']
fee=['late_fee_first','late_fee_repeat']; hold=['hold_days','uncleared_permille']; lim=['request_limit_permille','request_limit_min','request_limit_max','request_limit_first_day','request_limit_spread_days']
print({k:L[k] for k in pay+fee+hold+lim}, len(base), L['generator_version'])
def name(v,extra=''):
    ks=base+(pay if v>=2 else [])+(fee if v>=3 else [])+(hold if v>=4 else [])+(lim if v>=5 else [])
    t=''.join(f'{k} = {L[k]}\n' for k in ks)+f"generator_version = {L['generator_version']}\n"+(f'rules_version = {v}\n' if v>=2 else '')+extra
    return hashlib.sha256(t.encode()).hexdigest()[:16]
for v in range(1,6): print(v,name(v))
