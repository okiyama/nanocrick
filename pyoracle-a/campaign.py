"""Damaged streams and odd worlds: pipeline, then model, then every epoch compared. campaign.py LOG SECONDS SALT"""
import os, random, shutil, subprocess, sys, time
R = os.path.expanduser('~/projects/card-year-run'); B = f'{R}/redteam/bin/card-year'; H = f'{R}/pyoracle-a'
os.chdir(H)
KINDS = '''duplicate_leg duplicate_message drop_leg swap_legs swap_messages split_by_tick split_by_checkpoint corrupt_record corrupt_tick
corrupt_checkpoint clear_crc_flag amount_out_of_range unknown_kind wrong_slot_kind slot_out_of_plan wrong_account request_number_repeated
request_number_beyond_log request_number_foreign orphan_clearing early_clearing bad_timestamp status_alert status_poison status_unknown
reserved_nonzero layout_unknown layout_catalogue checkpoint_repeated control_nonzero wrong_issuer clearing_above_approval drop_opening
payment_repeated payment_numbers_exchanged payment_number_ahead payment_number_unusable payment_amount_out_of_range payment_wrong_account
payment_bad_timestamp payment_after_tick payment_before_opening payment_without_opening payment_before_statement payment_flood'''.split()
P2 = ['--world', 'payments']
WORLDS = {
  'payments': (2, P2), 'short': (1, ['--fixture', 'short']),
  'pay-late': (2, P2+['--accounts','24','--payer-classes','late:1','--payment-late-max-days','31','--seed','00000000000000a1']),
  'pay-wide': (2, P2+['--accounts','29','--issuers','7','--cycle-day-min','1','--cycle-day-max','28','--settlement-period-s','43200','--start-date','2027-11-15','--end-date','2028-03-14','--approvals-per-account','512','--seed','00000000000000a2']),
  'pay-daily': (2, P2+['--accounts','11','--settlement-period-s','86400','--cycle-day-min','1','--cycle-day-max','6','--payment-edge-permille','1000','--seed','00000000000000a3']),
  'burst': (1, ['--world','slice','--accounts','12','--burst-permille','500','--burst-size-min','10','--burst-size-max','40','--burst-gap-max-s','20','--approvals-per-account','2048','--seed','00000000000000a4']),
}
log = open(sys.argv[1], 'a'); end = time.monotonic() + int(sys.argv[2]); rng = random.Random(int(sys.argv[3]))
def say(*a): print(*a, file=log, flush=True)
def sh(*a): return subprocess.run(a, capture_output=True, text=True)
def base(w):
    d = f'base/{w}'
    if not os.path.exists(d + '/ingress.manifest'):
        args = WORLDS[w][1]
        q = sh(B, 'generate', *args, '--dir', d)
        if q.returncode: say('BASE', w, q.stderr.strip()[-300:]); return None
    return d
done = 0
def case(name, w, muts, seed):
    global done
    r, o = f'runs/{name}', f'out/{name}'
    b = base(w)
    if b is None: return
    muts = dict(muts)
    if muts:
        while True:
            q = sh(B, 'mutate', '--from', b, '--dir', r, *[x for k, c in muts.items() for x in ('--mutation', f'{k}:{c}')], '--mutation-seed', f'{seed:016x}')
            if q.returncode == 0: break
            shutil.rmtree(r, ignore_errors=True)
            if q.returncode != 64: say(name, 'MUTATE', q.returncode, q.stderr.strip()[-200:]); return
            if all(c == 1 for c in muts.values()): say(name, 'no target:', q.stderr.strip()[-160:]); return
            muts = {k: (c + 1) // 2 for k, c in muts.items()}
    else:
        os.makedirs(r, exist_ok=True)
        for f in ('ingress.bin', 'ingress.manifest'): shutil.copy(f'{b}/{f}', r)
    q = sh(B, 'run', '--dir', r, '--keep-images', 'all')
    if q.returncode: say(name, w, muts, 'PIPELINE', q.returncode, q.stderr.strip()[-300:]); return
    m = sh('python3', 'oracle.py', r, '--out', o, '--epochs', 'all')
    c = sh('./compare.sh', r, o)
    dg = [[l for l in t.splitlines() if l.startswith('digest')] for t in (q.stdout, m.stdout)]
    ok = m.returncode == 0 and c.returncode == 0 and dg[0] == dg[1]
    dlq = next(l for l in q.stdout.splitlines() if l.startswith('dlq')).split('  ')[-1]
    world = next(l for l in q.stdout.splitlines() if l.startswith('world')); flags = next(l for l in q.stdout.splitlines() if l.startswith('flags'))
    say('equal' if ok else 'DIFFERENT', name, w, ','.join(f'{k}:{n}' for k, n in muts.items()) or '-', f'seed {seed:x}', c.stdout.splitlines()[-1] if c.stdout else c.stderr[-300:], '| dlq', dlq, '|', world, '|', flags)
    if ok: shutil.rmtree(r); shutil.rmtree(o)
    else: say(m.stderr[-500:], '\n'.join(l for l in c.stdout.splitlines() if 'equal to' not in l)[:1500])
    done += 1
jobs = [(f'w-{w}', w, {}, 0) for w in WORLDS]
jobs += [(f'all-{w}', w, {k: 2 for k in (KINDS if WORLDS[w][0] == 2 else KINDS[:33])}, 7) for w in WORLDS]
singles = [(f'k-{w}-{k}', w, {k: 12}, rng.getrandbits(40)) for w in ('payments', 'short') for k in (KINDS if w == 'payments' else KINDS[:33])]
if int(sys.argv[3]) == 1: jobs += singles
else: jobs = []
k = 0
while time.monotonic() < end:
    if jobs: j = jobs.pop(0)
    else:
        k += 1; w = rng.choice(list(WORLDS)); ks = KINDS if WORLDS[w][0] == 2 else KINDS[:33]
        pick = rng.sample(ks, rng.randint(2, 12)); pick.sort(key=ks.index)
        j = (f'mix-{sys.argv[3]}-{k}', w, {x: rng.choice((1, 3, 8, 20)) for x in pick}, rng.getrandbits(63))
    case(*j)
say(f'-- {done} streams compared, salt {sys.argv[3]}')
