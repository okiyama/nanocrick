# listplants.py CLONE : plants in the list and in the design, which the tests read at run time.
import subprocess,sys,re
C=sys.argv[1]; L=C+'/gym/card-year/mutants/mutants.txt'; D=C+'/docs/intent/gym/card-year/proof/proof-design.md'
A='mutants::the_list_holds_each_mutant_of_the_expiry_of_the_design_with_the_case_named_there_as_its_test'
B='mutants::the_rows_of_the_expiry_mutants_name_the_cases_of_the_table_of_the_design'
M='mutants::each_mutant_that_decides_from_its_own_memory_is_listed_with_its_case_without_a_restart'
O='mutants::every_fragment_of_the_list_occurs_once_in_its_file_and_every_named_test_exists_and_runs'
def t(n):
    r=subprocess.run(['cargo','test','-p','nc-gym-card','--test','proof-evidence','--','--exact',n],cwd=C,capture_output=True,text=True)
    m=re.search(r'panicked at.*\n(.*\n.*)',r.stdout); return '1 passed' in r.stdout,(m[1][:160] if m else '')
ent=re.search(r'# The term is seven days.*?\n\n(?=#)',open(L).read(),re.S)[0]
P=[('ENTRY-GONE','PROOF-1231',A,L,ent,''),('OTHER-CASE','PROOF-1231',A,L,'expiry_case_l20_holds','expiry_case_l1_holds'),
('OTHER-CHANGE','PROOF-1231',A,L,'second / DAY_S * DAY_S) - i64::from(approval.settled_s','second) - 1 - i64::from(approval.settled_s'),
('SEVENTH-FRAGMENT-GONE','PROOF-376',O,L,'|            let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term;\nreplace\n|            let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) > term;','|            let gone = 1;\nreplace\n|            let gone = 2;'),
('DESIGN-CASE','PROOF-1231',B,D,'| The term is a constant of 7 days | L20 |','| The term is a constant of 7 days | L1 |'),
('DESIGN-ROW-GONE','PROOF-1231',B,D,'| The term is a constant of 7 days | L20 |\n',''),
('SILENT-GONE','PROOF-1232',M,L,'silent nc-gym-card proof-compare the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs\n',''),
('SILENT-L26','PROOF-1232',M,L,'the_expiry_case_l26_without_a_stop_holds_of','expiry_case_l26_holds_of')]
bad=0
for n in (A,B,M,O): print('without a plant',t(n)[0],n)
for p,line,n,f,a,b in P:
    s=open(f).read(); assert s.count(a)==1,(p,s.count(a)); open(f,'w').write(s.replace(a,b)); ok,why=t(n); open(f,'w').write(s); bad+=ok; print('BAD ' if ok else 'ok  ',line,p,n,why.replace('\n',' / '),flush=True)
for n in (A,B,M,O): ok=t(n)[0]; bad+=not ok; print('after',ok,n)
print('bad',bad); sys.exit(bool(bad))
