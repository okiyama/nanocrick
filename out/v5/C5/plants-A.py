#!/usr/bin/env python3
"""plants-A.py: the plants of Part A of the closing, applied to a clone (never to the worktree, never committed).
Run in the root of the clone. Each is switched on by the environment variable PLANT; with none set the program is unchanged.
  RUN-SILENT-BESIDE-A-LIFE  `run --check-invariants` prints no line `version` when epochs.tsv holds more than one life (m2 inspector's plant, PROOF-687)
  NO-CAP                    a limit case whose run ends wrong names every miss of the oracle (m2 inspector's plant, PROOF-686)
  CAP-2                     ... names two
  C4-V29-FROM-THE-HEADER    the checker's V29 takes at most 7 days as the term (plant C4 of NOTES/out/v4/whole/PLANTS-main-pc.md; LIFE-032, PROOF-1198)
The plants of the pages need no build; plants-A-pages.sh makes them.
"""
ON='std::env::var("PLANT").is_ok_and(|p| p == "%s")'
plants=[
('gym/card-year/src/proof/probe.rs','            at_version(&self.constants, committed','            if %s && Epochs::read(&self.dir)?.lives.len() > 1 { self.unrecorded = None; }\n            at_version(&self.constants, committed'%(ON%'RUN-SILENT-BESIDE-A-LIFE')),
('gym/card-year/src/proof/compare/payments.rs','list(wrong, FINDINGS_PRINTED)),\n    }\n}','list(wrong, if %s { usize::MAX } else if %s { 2 } else { FINDINGS_PRINTED })),\n    }\n}'%(ON%'NO-CAP',ON%'CAP-2')),
('gym/card-year/src/proof/check.rs','let end = confirmed + term(input.constants);','let end = confirmed + if %s { term(input.constants).min(7 * 86_400) } else { term(input.constants) };'%(ON%'C4-V29-FROM-THE-HEADER')),
]
for f,old,new in plants:
    s=open(f).read(); assert s.count(old)==1,(f,s.count(old)); open(f,'w').write(s.replace(old,new))
