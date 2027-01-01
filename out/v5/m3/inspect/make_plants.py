# Writes one patch per plant into plants/, from a clean checkout. usage: make_plants.py REPO OUT
import subprocess as s,sys,re
R,O=sys.argv[1:3]; G='gym/card-year/'
def g(*a): return s.run(["git","-C",R,*a],capture_output=True,text=True,check=True).stdout
def plant(name,*subs):
    for f,a,b,n in subs:
        t=open(f"{R}/{f}").read(); assert t.count(a)==n,(name,f,a[:50],t.count(a)); open(f"{R}/{f}","w").write(t.replace(a,b))
    open(f"{O}/{name}.patch","w").write(g("diff")); g("checkout","-q","--",".")
assert not g("status","--short")
EXP="1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f"; LIM="a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142"
S=G+'src/proof/measure/section.rs'; P=G+'src/wire/plan.rs'; T=G+'src/settle/settlement.rs'; RM=G+'README.md'
plant("p01-version-line-only-at-2",(S,"if report.rules_version >= 2 {","if report.rules_version == 2 {",1))
plant("p02-version-line-stops-at-4",(S,"if report.rules_version >= 2 {","if (2..=4).contains(&report.rules_version) {",1))
plant("p03-hold-term-only-at-4",(P,"if self.params.rules_version >= 4 {","if self.params.rules_version == 4 {",1))
plant("p04-late-clearing-only-at-4",(T,"state::EXPIRED if rules_version >= 4 =>","state::EXPIRED if rules_version == 4 =>",1))
plant("p05-limit-stage-from-4",(G+'src/ops/chain.rs',"rules_version >= 5","rules_version >= 4",1),(G+'src/ops/chain.rs',"rules_version() >= 5","rules_version() >= 4",1))
plant("p06-readme-limits-digest-altered",(RM,LIM,"b"+LIM[1:],2))
plant("p07-readme-expiry-digest-altered",(RM,EXP,"2"+EXP[1:],1))
t=open(f"{R}/{RM}").read(); open(f"{R}/{RM}","w").write(t.replace(EXP,"@@").replace(LIM,EXP).replace("@@",LIM))
open(f"{O}/p08-readme-two-digests-swapped.patch","w").write(g("diff")); g("checkout","-q","--",".")
plant("p09-readme-late-fixture-digest-altered",(RM,"4f4c0a5d87d3","5f4c0a5d87d3",1))
K=G+'src/proof/kills.rs'
plant("p10-l26-no-oracle-after-a-wrong-value",(K,"    if let Err(e) = compare_and_remove(run, killed,","    if !run.end.failed.is_empty() {\n        return;\n    }\n    if let Err(e) = compare_and_remove(run, killed,",1))
plant("p11-mutant-rows-without-the-holds",(G+'tests/proof-evidence/mutants.rs',".chain(&OWED_MUTANTS).chain(&HOLD_MUTANTS)",".chain(&OWED_MUTANTS)",1))
t=open(f"{R}/{G}BREAKS.md").read(); m=re.search(r'^## B-105 .*?(?=^## )',t,re.M|re.S); open(f"{R}/{G}BREAKS.md","w").write(t[:m.start()]+t[m.end():])
open(f"{O}/p12-breaks-without-b105.patch","w").write(g("diff")); g("checkout","-q","--",".")
t=open(f"{R}/{G}RESULTS.md").read(); m=re.search(r'^## Runs of rules version 4.*?(?=^## )',t,re.M|re.S); open(f"{R}/{G}RESULTS.md","w").write(t[:m.start()]+t[m.end():])
open(f"{O}/p13-results-without-version-4.patch","w").write(g("diff")); g("checkout","-q","--",".")
plant("p14-oracle-hold-only-at-4",(G+'oracle/src/settle.rs',"(params.rules_version >= 4)","(params.rules_version == 4)",1))
