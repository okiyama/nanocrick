"""The plants of the fix round: name, file, edits, test programs. Builds each in a tree of its own; `run` runs them."""
import json,os,re,shutil,subprocess,sys
D='/tmp/claude-1000/s/932045526554/scratchpad/v5fix.3k15/'; R=D+'plant/'; T=D+'plant-target'; O=D+'plants/'
L='src/ops/limit.rs'; S='src/settle/settlement.rs'; C='src/proof/run_cmd.rs'; I='src/run/inputs.rs'
RL=['request-limit']; ST=['settle']; PC=['proof-core','limits']
N="n < u64::from(auth.limit_next())"
P=[
("I24 count set back only for a limited account",S,[("        if self.k.rules_version() >= 5 {\n            self.auth(account).set","        if self.k.rules_version() >= 5 && self.auth(account).request_limit() != 0 {\n            self.auth(account).set")],ST),
("I28 settlement lowers a count above the limit",S,[("            let closes","            if self.k.rules_version() >= 5 && self.auth(account).cycle_requests() > self.auth(account).request_limit() {\n                let limit = self.auth(account).request_limit();\n                self.auth(account).set_cycle_requests(limit);\n            }\n            let closes")],ST),
("I51 numbers compared as signed 16 bits",L,[(N,"(n as i16) < auth.limit_next() as i16")],RL),
("I52 compared by the sign of the 16-bit difference",L,[(N,"((n as u16).wrapping_sub(auth.limit_next()) as i16) < 0")],RL),
("I53 limit_next kept in 15 bits",L,[("auth.set_limit_next((n as u16).wrapping_add(1));","auth.set_limit_next((n as u16).wrapping_add(1) & 0x7FFF);")],RL),
("I54 number 65,534 is refused",L,[("n > u64::from(u16::MAX) ||","n >= 65_534 ||")],RL),
("J02 a stream judged by the version of the flags",C,[("Ok(manifest) => manifest.rules_version(),","Ok(_) => generate_cmd::params(&args.world)?.rules.version(),"),('            Err(e) if e.code == "NC-E-USAGE" => return Err(e.into()),\n',"            Err(e) if e.code == \"NC-E-USAGE\" => generate_cmd::params(&args.world)?.rules.version(),\n")],PC),
("J03 partition not judged before the look at standard output",'src/proof/cli.rs',[("            generate_cmd::validate(&args.world)?;\n            super::run_cmd::check_partitions(args)\n","            generate_cmd::validate(&args.world)\n")],PC),
("J04 partition not judged in run_with",C,[("    check_partitions(args)?;\n","")],PC),
("F01 the misfit that check_inputs finds is left for later",C,[('            Err(e) if e.code == "NC-E-USAGE" => return Err(e.into()),\n',"")],PC),
("F02 a refusal of the manifest is returned at once",C,[('Err(e) if e.code == "NC-E-USAGE" =>','Err(e) if e.code != "" =>')],PC),
("F03 the plans are not judged",C,[("    plans.iter().try_for_each(|plan| {","    plans.iter().take(0).try_for_each(|plan| {")],PC),
("F04 only the partition of the run asks for the look",C,[("args.topology.partition.is_none() && plans.is_empty()","args.topology.partition.is_none()")],PC),
("F05 a version without its parameters is followed",I,[(" && !matches!(Rules::of(rules_version), Rules::Unknown(_))","")],['run-start','proof-core','lib']),
]

def build():
    env=dict(os.environ,CARGO_TARGET_DIR=T,CARGO_BUILD_JOBS='4'); os.makedirs(O,exist_ok=True); runs=[]
    for name,file,edits,tests in P:
        id=name.split()[0]; f=R+'gym/card-year/'+file; src=open(f).read(); new=src
        for a,b in edits:
            assert new.count(a)==1,(name,new.count(a),a); new=new.replace(a,b)
        open(f,'w').write(new)
        try:
            for t in tests:
                r=subprocess.run(['cargo','test','-p','nc-gym-card','--no-run','--message-format=json',*(['--lib'] if t=='lib' else ['--test',t])],cwd=R,env=env,capture_output=True,text=True)
                arts=[json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
                if r.returncode: print(name,'NOBUILD',[a['message']['message'] for a in arts if a.get('reason')=='compiler-message' and a['message']['level']=='error'][:2]); break
                exe=[a['executable'] for a in arts if a.get('executable') and a['profile']['test']]; assert len(exe)==1
                d=O+id+'-'+t; shutil.copy(exe[0],d)
                # the program a test starts stands at one path, so each plant keeps its own copy
                shutil.copy(T+'/debug/card-year',O+id+'.bin'); runs.append((name,t,d))
        finally: open(f,'w').write(src)
    json.dump(runs,open(O+'runs.json','w')); print(len(runs),'runs built')
def run():
    out=open(D+'plants-fix.tsv','w')
    for name,t,d in json.load(open(O+'runs.json')):
        shutil.copy(O+name.split()[0]+'.bin',T+'/debug/card-year.new'); os.replace(T+'/debug/card-year.new',T+'/debug/card-year')
        flt={'proof-core':['args::','versions::','a_manifest_that_is_refused','a_broken_input','a_partition_that_fits'],'lib':['run::']}.get(t,[])
        r=subprocess.run([d,*flt],cwd=R+'gym/card-year',capture_output=True,text=True,timeout=900)
        red=re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M); n=re.search(r'\d+ passed; \d+ failed',r.stdout)
        out.write(f"{name}\t{t}\t{'CAUGHT' if red else 'SURVIVED'}\t{n and n[0]}\t{', '.join(red)}\n"); out.flush()
{'build':build,'run':run}[sys.argv[1]]()
