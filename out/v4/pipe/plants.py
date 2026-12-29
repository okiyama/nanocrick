import subprocess,os,shutil,sys
W='/home/julian/Projects/nanocrick-v4-pipe/'; C=W+'gym/card-year/'
S='src/settle/settlement.rs'; P='src/wire/plan.rs'; K='src/wire/consts.rs'; Y='src/wire/layout.rs'; N='src/ops/network.rs'
EX='''            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {
                self.end_holds(account, hold_days);
            }
'''
plants=[
('term-greater',S,'approval.settled_s()) >= term','approval.settled_s()) > term'),
('every-tick',S,'(false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days())','(_, Some(hold_days)) = (closed.is_empty(), self.k.hold_days())'),
('ledger-keeps-hold',S,'                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));\n                approval.set_hold(0);\n                approval.set_state(state::EXPIRED)','                approval.set_hold(0);\n                approval.set_state(state::EXPIRED)'),
('slot-keeps-hold',S,'                approval.set_hold(0);\n                approval.set_state(state::EXPIRED)','                approval.set_state(state::EXPIRED)'),
('old-settled-second',S,'                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(second);\n','                approval.set_state(state::EXPIRED);\n'),
('request-amount-released',S,'                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));\n                approval.set_hold(0);\n                approval.set_state(state::EXPIRED)','                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));\n                approval.set_hold(0);\n                approval.set_state(state::EXPIRED)'),
('flag-at-expiry',S,'                approval.set_state(state::EXPIRED);\n','                approval.set_state(state::EXPIRED);\n                approval.set_flags(flags::AFTER_END);\n'),
('expiry-before-post','ORDER',None,None),
('expiry-after-open-to-buy','LATE',None,None),
('unsigned-age',S,'i64::from(second) - i64::from(approval.settled_s()) >= term','i64::from(second.wrapping_sub(approval.settled_s())) >= term'),
('due-ones-expire-too',S,'if over && !is_due(&approval)','if over'),
('declined-expires',S,'approval.state() == state::OPEN && i64::from(second)','matches!(approval.state(), state::OPEN | state::DECLINED) && i64::from(second)'),
('pending-expires',S,'approval.state() == state::OPEN && i64::from(second)','matches!(approval.state(), state::OPEN | state::PENDING) && i64::from(second)'),
('one-day-too-late',S,'let (second, term) = (self.k.stored_second(self.now), i64::from(hold_days)','let (second, term) = (self.k.stored_second(self.now), i64::from(hold_days + 1)'),
('end-of-the-closed-day',S,'let (second, term) = (self.k.stored_second(self.now),','let (second, term) = (self.k.stored_second(self.now) / DAY_S * DAY_S,'),
('last-approval-left-out',S,'        for n in 0..self.k.approvals() {\n            let mut approval = self.approval(account, n);\n            // The second','        for n in 0..self.k.approvals() - 1 {\n            let mut approval = self.approval(account, n);\n            // The second'),
('one-expiry-per-account',S,'                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(second);\n','                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(second);\n                break;\n'),
('late-post-clears',S,'            approval.set_flags(flags::AFTER_END | over);','            approval.set_flags(flags::AFTER_END | over);\n            approval.set_state(state::CLEARED);'),
('late-post-one-flag',S,'            approval.set_flags(flags::AFTER_END | over);','            approval.set_flags(flags::AFTER_END);'),
('late-post-over-at-equal',S,'let over = if amount > approval.request_amount() { flags::OVER_CLEARED } else { 0 };\n            approval.set_flags(flags::AFTER_END','let over = if amount >= approval.request_amount() { flags::OVER_CLEARED } else { 0 };\n            approval.set_flags(flags::AFTER_END'),
('late-post-takes-holds',S,'            approval.set_flags(flags::AFTER_END | over);','            approval.set_flags(flags::AFTER_END | over);\n            ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));'),
('version-5-accepted',K,'RangeInclusive<u32> = 1..=4;','RangeInclusive<u32> = 1..=5;'),
('late-mark-at-version-3',S,'state::EXPIRED if rules_version >= 4 =>','state::EXPIRED if rules_version >= 3 =>'),
('term-at-version-3',P,'if self.params.rules_version >= 4 {','if self.params.rules_version >= 3 {'),
('term-to-3659',K,'HOLD_DAYS_RANGE: core::ops::RangeInclusive<u32> = 1..=3_660','HOLD_DAYS_RANGE: core::ops::RangeInclusive<u32> = 1..=3_659'),
('term-from-0',K,'HOLD_DAYS_RANGE: core::ops::RangeInclusive<u32> = 1..=3_660','HOLD_DAYS_RANGE: core::ops::RangeInclusive<u32> = 0..=3_660'),
('term-judged-at-3',P,'let hold_days = if p.rules_version >= 4','let hold_days = if p.rules_version >= 3'),
('no-late-fee-at-4',P,'if self.params.rules_version >= 3 {','if self.params.rules_version == 3 {'),
('overtaken-lost-at-4',N,None,None),
('look-only-in-the-window',S,'        for n in 0..self.k.approvals() {\n            let mut approval = self.approval(account, n);\n            // The second','        for n in self.window(account) {\n            let mut approval = self.approval(account, n);\n            // The second'),
('no-expiry-in-a-first-step',S,'(false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days())','(false, Some(hold_days)) = (closed.is_empty() || listed.is_none(), self.k.hold_days())'),
('state-name-missing',K,'            EXPIRED => "EXPIRED",\n',''),
('layout-of-3-lost-at-4',Y,'        3 | 4 => 2,\n','        3 => 2,\n'),
('late-post-refused',S,'if approval.legs() & legs::CLEARING == 0 || approval.posted() != 0 {','if approval.legs() & legs::CLEARING == 0 || approval.posted() != 0 || (rules_version >= 4 && approval.state() == state::EXPIRED) {'),
('late-post-old-second',S,'            if confirmed || posted {\n                approval.set_settled_s(second);','            if confirmed || posted {\n                if approval.state() != state::EXPIRED { approval.set_settled_s(second); }'),
('age-from-the-request',S,None,None),
]
s=open(C+N).read()
only=set(sys.argv[2:]); kind=sys.argv[1]
os.makedirs(W+'target/lane/bin/plants-'+kind,exist_ok=True)
env=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin:')+os.environ['PATH'],CARGO_BUILD_JOBS='4')
for name,f,a,b in plants:
    if only and name not in only: continue
    g=S if f in('ORDER','LATE') else f; orig=open(C+g).read(); t=orig
    if f=='ORDER':
        t=t.replace(EX,''); m='            if let Some(listed) = listed'
        i=t.index('                self.settle_approvals(account, 0..self.k.approvals(), &mut settled);'); i=t.rindex('            if ',0,i); t=t[:i]+EX+t[i:]; assert t.count('if over && !is_due(&approval)')==1; t=t.replace('if over && !is_due(&approval)','if over')
    elif f=='LATE':
        t=t.replace(EX,''); m='        if COMPARED_WITH_THE_SCAN && listed.is_some()'; assert t.count(m)==1
        t=t.replace(m,'        for account in 0..self.k.accounts() {\n'+EX+'        }\n'+m)
    elif name=='age-from-the-request':
        a='i64::from(approval.settled_s())'; assert t.count(a)==1; t=t.replace(a,'i64::from(approval.request_s())')
    elif name=='overtaken-lost-at-4':
        import re; n=len(re.findall(r'>= 3',t)); assert n>=1,n; t=t.replace('>= 3','== 3',1)
    else:
        assert orig.count(a)==1,(name,orig.count(a)); t=orig.replace(a,b)
    assert t!=orig,name
    open(C+g,'w').write(t)
    try:
        cmd=['cargo','test','-p','nc-gym-card','--no-run']+(['--release','--test','settle'] if kind=='rel' else ['--test','settle','--test','wire','--test','ops']+(['--test','run-start'] if name=='version-5-accepted' else []))
        r=subprocess.run(cmd,cwd=C,env=env,capture_output=True,text=True)
        if r.returncode: print('DOES NOT BUILD',name,[l for l in r.stderr.splitlines() if l.startswith('error')][:3]); continue
        import re
        for p in re.findall(r'Executable.*\((.*)\)',r.stderr):
            d=W+f'target/lane/bin/plants-{kind}/{name}'; os.makedirs(d,exist_ok=True); shutil.copy(p,d+'/'+os.path.basename(p).split('-')[0])
        print('built',name,flush=True)
    finally: open(C+g,'w').write(orig)
