import subprocess, os, re, sys, json, time
X='/tmp/claude-1000/s/932045526554/scratchpad/insp-l3a.0hiY/x'; S=X+'/gym/card-year/oracle/src/'; W='/tmp/claude-1000/s/932045526554/scratchpad/insp-l3a.0hiY/'
L,T,P='legs.rs','settle.rs','plan.rs'
orig={f:open(S+f).read() for f in (L,T,P)}
assert subprocess.run(['git','-C',X,'diff','--quiet','--','gym/card-year/oracle/src']).returncode==0
IN='        if owed_numbers {\n            owed.after_passing_to(number)\n'
OOT='    } else if owed.contains(number) {\n        owed.without(number)\n'
LOST='    } else {\n        return;\n    };\n    // The sum wraps'
CR='    let credit = (stored - owed) as i64;'
Z={
'01 reach four':[(L,'const REACH: u32 = 5;','const REACH: u32 = 4;')],
'02 reach six':[(L,LOST,'    } else if owed_numbers && next - number == 7 {\n        owed.bits\n'+LOST)],
'03 bit stays set':[(L,OOT,OOT.replace('owed.without(number)','owed.bits'))],
'04 step clears owed':[(T,'PAYMENTS_WINDOW, owed);','PAYMENTS_WINDOW, 0);')],
'05 bits credited as money':[(T,CR,'    let credit = stored as i64;'),(T,'PAYMENTS_WINDOW, owed);','PAYMENTS_WINDOW, 0);')],
'06 lost payment credited':[(L,LOST,LOST.replace('        return;','        owed.bits'))],
'07 late credit takes back the fee':[(L,OOT,'    } else if owed.contains(number) {\n        let fee = i64::from(u16::from_le_bytes(slot.read(58)));\n        let b = i64::from_le_bytes(slot.read(0));\n        slot.write(0, (b - fee).to_le_bytes());\n        slot.write(56, [0; 4]);\n        owed.without(number)\n')],
'08 late credit moves payment_next':[(L,OOT,OOT.replace('        owed.without(number)','        slot.write(38, (number + 1).to_le_bytes());\n        owed.without(number)'))],
'09 older owed numbers forgotten':[(L,'number >= self.next || self.contains(number)','number >= self.next')],
'10 the highest until now owed':[(L,'number >= self.next || self.contains(number)','number + 1 >= self.next && self.next > 0 || self.next == 0 || self.contains(number)')],
'11 version 2 as well':[(P,'owed_numbers: params.rules_version >= 3','owed_numbers: params.rules_version >= 2')],
'12 numbers below 0 owed':[(L,'            owed.after_passing_to(number)\n','            owed.after_passing_to(number) | (0..5).filter(|k| u32::from(number) < k + 1).map(|k| 1 << k).sum::<u64>()\n')],
'13 fifth bit is money':[(T,'0b11111 << 43','0b01111 << 43')],
'14 look back stops at the year':[(T,'.any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0)','.any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0 && (civil(u64::from(t.u32(plan.statement(a, c), statement::CLOSING_DAY))).month + 2) / 12 == (civil(u64::from(t.u32(plan.statement(a, current - 1), statement::DUE_DAY))).month + 2) / 12)')],
'15 second amount named first':[(P,'                ("LATE_FEE_FIRST", params.late_fee_first),\n                ("LATE_FEE_REPEAT", params.late_fee_repeat),','                ("LATE_FEE_REPEAT", params.late_fee_repeat),\n                ("LATE_FEE_FIRST", params.late_fee_first),')],
'16 last statement without the fee':[(T,'            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))\n','            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE)) - u32::from(u16::from_le_bytes(read(table, slot, statement::LATE_FEE)))\n')],
'I1 a jump of seven or more marks nothing':[(L,IN,'        if owed_numbers && number - next >= 6 {\n            0\n        } else if owed_numbers {\n            owed.after_passing_to(number)\n')],
'I2 the sum runs into the bits':[(L,'u64::from(amount)) & ((1 << sum_bits) - 1);','u64::from(amount));')],
'I3 a step with an empty window clears the bits':[(T,CR,CR+'\n    let owed = if credit == 0 { 0 } else { owed };')],
'I4 a cycle close clears the bits':[(T,'    t.add_u16(ledger, ledger::CYCLES_CLOSED, 1);\n','    t.add_u16(ledger, ledger::CYCLES_CLOSED, 1);\n    t.set_u48(ledger, ledger::PAYMENTS_WINDOW, 0);\n')],
'I5 no payment out of turn while past due':[(L,'} else if owed.contains(number) {','} else if owed.contains(number) && slot.0[56] == 0 {')],
'I6 an account that is not open owes nothing':[(T,'    let owed = if plan.version_3() {','    let owed = if plan.version_3() && t.u8(plan.auth(a), auth::STATUS) == 1 {'),(T,CR,'    let credit = (if plan.version_3() { stored & !PAYMENTS_OWED } else { stored }) as i64;')],
'I7 a payment out of turn below 256 only by its low byte':[(L,'        let k = u32::from(self.next).checked_sub(2 + u32::from(number))?;','        let k = (u32::from(self.next) & 0xFF).checked_sub(2 + (u32::from(number) & 0xFF))?;')],
'I8 the sum of the window wraps at 32 bits with an owed number':[(L,'    let sum = window','    let window = if owed_numbers && owed.bits != 0 { window & 0xFFFF_FFFF } else { window };\n    let sum = window')],
}
env=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin:')+os.environ['PATH'],CARGO_BUILD_JOBS='4',CARGO_TERM_COLOR='never')
only=sys.argv[1:]
def sh(c): return subprocess.run(c,shell=True,cwd=X,env=env,capture_output=True,text=True)
res={}
try:
  for name,ed in [('00 none',[])]+list(Z.items()):
    if only and name.split()[0] not in only: continue
    cur=dict(orig)
    for f,a,b in ed:
        assert cur[f].count(a)==1,(name,f,cur[f].count(a),a); cur[f]=cur[f].replace(a,b)
    for f in cur: open(S+f,'w').write(cur[f])
    time.sleep(.05)
    r=sh('cargo test -p nc-gym-card-oracle --no-run --message-format=json'); q=sh('cargo build --release -p nc-gym-card-oracle --example oracle_runner')
    if r.returncode or q.returncode: print(name,'DOES NOT BUILD',(r.stderr+q.stderr)[-1500:],flush=True); continue
    d=W+'bins/'+name.split()[0]; os.makedirs(d,exist_ok=True)
    for l in r.stdout.splitlines():
        m=json.loads(l)
        if m.get('executable') and m['profile']['test'] and m['target']['kind']!=['example']: subprocess.run(['cp',m['executable'],d+'/'+m['target']['name']],check=True)
    subprocess.run(['cp',X+'/target/release/examples/oracle_runner',d+'/runner'],check=True); open(d+'/name','w').write(name); print('built',name,sorted(os.listdir(d)),flush=True)
finally:
  for f in orig: open(S+f,'w').write(orig[f])
