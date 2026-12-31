"""After the runs: the section of version 3 in RESULTS.md and the table of the README. Arguments: revision, date, outputs directory."""
import re,sys
H,D,O=sys.argv[1:4]; G='/home/julian/Projects/nanocrick-v3/gym/card-year/'
rows=[]
for f,cmd,ver in [('jan3','card-year run --rules-version 3',3),('year2','card-year run --world year',2),('year3','card-year run --world year --rules-version 3',3),('year3k','card-year run --world year --rules-version 3 --kill-seed 7',3)]:
    t=open(f'{O}/{f}.txt').read()
    assert t.rstrip().endswith('[exit 0]'),f
    rec,ep=re.search(r'^stream\s+(\d+) records, (\d+) epochs',t,re.M).groups()
    fee=re.search(r'^fees\s+(\d+) charged',t,re.M); dig=re.findall(r'^digest\s+([0-9a-f]{64})',t,re.M)[-1]
    rows.append(f'| {D} | {H} | release | `{cmd}` | {rec} | {ep} | {fee[1] if fee else "-"} | `{dig}` |')
    if f=='year2': assert dig=='4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c'
    if f=='year3': y=dig
    if f=='year3k': assert dig==y
p=G+'RESULTS.md'; t=open(p).read()
sec=f'''## Runs of rules version 3

January 2028 and the year under rules version 3, with the default late fees of 3,000 and 4,100 cents, and the year at version 2 beside them. The digest of that one is the digest of the measurements above, from another revision and another machine. Fees are the cents charged as late fees. These runs were not timed; they were made on the laptop that *Attack runs* names. No suite compares a year at version 3 with the oracle at every savepoint.

| Date (UTC) | Revision | Build | Command | Records | Epochs | Fees | Digest |
|---|---|---|---|---|---|---|---|
'''+'\n'.join(rows)+'\n\n'
assert t.count('## Attack runs\n')==1 and '## Runs of rules version 3' not in t
t=t.replace('## Attack runs\n',sec+'## Attack runs\n')
a='The rows of `e95ce4820f36` were made on a laptop:'; assert t.count(a)==1
t=t.replace(a,f'The rows of `e95ce4820f36` and of `{H}` were made on a laptop:')
new=[l for l in t.split('\n') if l.startswith('| ') and f'| {H} | release | `card-year attack ' in l]
assert len(new)==22 and all(l.endswith('| pass |') for l in new),len(new)
open(p,'w').write(t)
p=G+'README.md'; t=open(p).read()
for a,b in [('All rows are passes, and they come from two revisions, each run on one machine:', 'All rows are passes, and they come from three revisions, each run on one machine:'), ('| Revision | Machine | `fast` | `release` | `long` |\n|---|---|---|---|---|\n', '| Revision | Machine | `fast` | `release` | `long` |\n|---|---|---|---|---|\n| `@REV@` | the laptop of the next line | all but `mutants` | all but `mutants` | none |\n'), ('The engine and the oracle are the same at both revisions; the start checks, the world generator and the harness are not. That engine overwrites a savepoint image in place at the first commit after a restart, where the engine here replaces the file (B-072), so no row is a run of the engine here.', 'Only the rows of `@REV@` are of the engine and the oracle as they are here. At the two older revisions the oracle knows no version 3, and the engine overwrites a savepoint image in place at the first commit after a restart, where the engine here replaces the file (B-072). The list of `mutants` has grown from the 52 of its rows to 90; the 38 new ones were run by themselves, once ([*Surviving mutants*](BREAKS.md#surviving-mutants)).')]:
    assert t.count(a)==1,a[:60]; t=t.replace(a,b)
assert t.count('@REV@')>=2; open(p,'w').write(t.replace('@REV@',H))
