"""design_merge.py WORKTREE: settles the conflict hunks of the design pages (diff3 marks; v5 = HEAD, line = 6a00c67e). Stops when a text is not there exactly once."""
import re,sys
W=sys.argv[1]+'/docs/intent/gym/card-year/'
H=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
def rep(s,*prs):
    for a,b in prs: assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
    return s
def settle(f,picks):
    s=open(W+f).read(); n=len(H.findall(s)); assert n==len(picks),(f,n,len(picks)); it=iter(picks)
    s=H.sub(lambda m:next(it)(m[1],m[3]),s); assert '<<<<<<<' not in s; open(W+f,'w').write(s)
rows=lambda s:s.splitlines(True)
# card-year-design.md §8.1
grades=lambda o,t: rep(t,
  (' cited by rule number for substance, never for wording. A figure from a source graded as reported or as a summary may',
   ' cited by rule number for substance, never for wording. *Read in part, as text*: the passages named were read in the publisher\'s own words, the rest was not; cited for what those passages say. *Names from a generated copy*: element names, types and lengths taken from code that a third party generated from the publisher\'s schemas; cited for names only. *Secondary*: a description by someone other than the publisher, outside the tiers; cited for names and lengths, never for a behaviour. A figure from a source graded *reported, not opened* or *read as a summary* may'))
tpr=lambda o,t: rep(t,('3.14 to 3.15.1 read as text |','3.14 to 3.15.1 read as text; read in part, as text, for the message types and data elements that `rules/wire-edge-mapping.md` marks M |'),
  ('the reported time limit named in `decisions/intake-and-settlement.md` |','the reported time limit named in `decisions/intake-and-settlement.md`; `rules/wire-edge-mapping.md` |'))
dates=lambda o,t: rep(t,('opened on 2026-12-30, and for the Mastercard rules.','opened on 2026-12-30, for the three packages that `rules/wire-edge-mapping.md` uses, read on 2026-12-30, and for the Mastercard rules.'),
  ('`bba82793625e3e41747beca388ff5e7260c55571000c685f98ea9faa15e910fa`.','`bba82793625e3e41747beca388ff5e7260c55571000c685f98ea9faa15e910fa`; `rules/wire-edge-mapping.md` cites a text extraction of that document, with SHA-256 `2ee30b7d18da09651e96b8057e3d350ebccf29fc6d33fece00d1dcc165ea370f`.'))
settle('card-year-design.md',[grades,tpr,dates])
settle('decisions/regulation-z-gaps.md',[lambda o,t: rows(o)[0]+rows(t)[1]+rows(o)[2]])
settle('engine/engine-design.md',[lambda o,t: rep(t,('equal the values derived from its parameters |','equal the values derived from its parameters; and `run_constants` accepts those parameters, so that every run constant can be derived before anything is written or removed |'))])
settle('rules/rules-design.md',[lambda o,t: t+o])
which=lambda o,t: t[:t.index('**Which version judges')]+rep(o,
  ('At a version other than 5 no two lives apply different versions, so','Under a successor manifest the image of `change_epoch` is the one exception: the first part committed it in another directory, and it is judged with the older version whatever `epochs.tsv` holds (§2.4, `NC-GYM-CARD-PROOF-1405`). At a version other than 5 no two lives of a directory apply different versions, so'))
skipped=lambda o,t: rep(t,('Skipped invariants do not change its exit code: it was asked for what the image allows.','Skipped invariants do not change the exit code of a judgement that evaluated at least one: it was asked for what the image allows.'))+rep(o[o.index('\n**A rules version the checker'):],
  ('The checker follows the versions 1 to 5, which are all that a manifest can name: the reader of the manifest refuses any other (65), before an image is read.','A version that the rules do not have never comes that far: the reader of the manifest refuses it (65), before an image is read.'))
runck=lambda o,t: rep(t,('whose run was resumed or already finished, `run` exits 2','whose run was resumed or already finished or at a rules version the checker does not follow, `run` exits 2'),('(`NC-GYM-CARD-PROOF-1476`) from rules version 8','(`NC-GYM-CARD-PROOF-1476`), from rules version 8'))
new=lambda o,t: t[:-1]+o[o.index(' `rules-design.md` §2.1 says that a run with a bad parameter'):]
cases=lambda o,t: rep(t,('ring capacity: 28 cases.','ring capacity: 48 cases.'),("version 2. `limits` runs","version 2. Five streams have version 3: `fees`, `hostile-fees`, and three of §9.4, which are `calendar-fees`, in which an account of every cycle day is charged; `T5`, with a payment for each of the five owed numbers; and `F17`, in which a step over many days charges a fee. `limits` runs"),('That makes 84.','That makes 104.'))
trow=lambda o,t: rep(t,('`hostile-payments`, `limits`','`hostile-payments`, `fees`, `hostile-fees`, `limits`'))
att=lambda o,t: rep(t,('over seven streams of the rules versions 1 and 2, ignored TICKs among them, one of each version from 5 to 10 and one of version 12,','over twelve streams of the rules versions 1, 2 and 3, with ignored TICKs and late fees among them, and one of each version from 5 to 16, of version 20 and of version 21,'))
every=lambda o,t: rep(t,('over fourteen streams','over twenty-six streams'))
S='the streams of §11.4 have the rules versions 1, 2, 5 to 16, 20 and 21.'
fee=lambda o,t: rep(t,('late fee |','late fee, above rules version 3 |'),('at versions 3 and 4: '+S+' In those','there. At version 3 streams of §11.4 charge one, none has version 4, and in those'))
hold=lambda o,t: rep(rows(t)[0],('their end |','their end, from rules version 5 on |'),('at version 4: '+S+' In those from version 5 on no check','there. A test of `tests/alloc.rs` does it at version 4. In the streams of §11.4 from version 5 on no check'))+o
settle('proof/proof-design.md',[which,skipped,runck,new,cases,trow,att,every,fee,hold])
settle('proof/proof-specs.md',[lambda o,t: rep(o,('are the 52 of','are the 104 of'))])
