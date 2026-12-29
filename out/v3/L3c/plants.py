"""plants.py N: plants defect N in the worktree; the caller restores the files from git."""
import sys
W='/home/julian/Projects/nanocrick-v3-world/gym/card-year/src/world/'
def ed(f,*pairs):
    s=open(W+f).read()
    for a,b in pairs:
        assert s.count(a)==1,(f,s.count(a),a); s=s.replace(a,b)
    open(W+f,'w').write(s)
P={
1:('the writer puts the late fee lines after identity',lambda: ed('manifest.rs',
  ('        for (name, value) in self.params.fields() {\n            line(name','        for (name, value) in self.params.fields().into_iter().filter(|(name, _)| !name.starts_with("late_fee")) {\n            line(name'),
  ('.expect("a String takes every write");\n        text.into_bytes()','.expect("a String takes every write");\n        for (name, value) in self.params.fields().into_iter().filter(|(name, _)| name.starts_with("late_fee")) {\n            writeln!(text, "{name} = {value}").expect("a String takes every write");\n        }\n        text.into_bytes()'))),
2:('the reader completes a version 3 manifest without the late fee lines with the defaults',lambda: ed('manifest.rs',
  ('            let value = lines.value(name)?;\n','            if name.starts_with("late_fee") && !lines.rest.clone().next().is_some_and(|l| l.starts_with(name)) {\n                continue;\n            }\n            let value = lines.value(name)?;\n'),
  ('        if manifest.lines_before_identity().as_bytes() != stated {','        if rules_version != 3 && manifest.lines_before_identity().as_bytes() != stated {'))),
3:('the set fees has nobody who pays late or too little, so no late fee',lambda: ed('params.rs',
  ('payer_classes: payer_classes([4, 4, 1, 1, 1, 2, 1]),\n            payment_stop_max: 2,\n            payment_edge_permille: 250,','payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],\n            payment_stop_max: 2,\n            payment_edge_permille: 0,'))),
4:('the oracle of the generator gets no late fee amounts',lambda: ed('model.rs',
  ('            late_fee_first,\n            late_fee_repeat,','            late_fee_first: late_fee_first * 0,\n            late_fee_repeat: late_fee_repeat * 0,'))),
5:('version 2 made of version 3 gets the default payment settings',lambda: ed('params.rs',
  ('            2 => Rules::V2(payments()),','            2 if self.rules.version() == 3 => Rules::of(2),\n            2 => Rules::V2(payments()),'))),
6:('an amount of 65,536 is accepted',lambda: ed('params.rs',
  ('within(name, cents, 0..=u32::from(u16::MAX))','within(name, cents, 0..=1 + u32::from(u16::MAX))'))),
7:('mutate reads a version 3 base by the kinds of version 1',lambda: ed('mutate/targets.rs',
  ('rules_version: params.rules.version_of_kinds(),','rules_version: if params.rules.version() == 2 { 2 } else { 1 },'))),
8:('the checker judges version 3 as version 1',lambda: ed('check.rs',
  ('rules_version: params.rules.version_of_kinds(),','rules_version: if params.rules.version() == 2 { 2 } else { 1 },'))),
9:('the reader passes over late fee lines at version 2',lambda: ed('manifest.rs',
  ('        params.validate_settings().map_err','        while rules_version == 2 && lines.rest.clone().next().is_some_and(|l| l.starts_with("late_fee")) {\n            lines.rest.next();\n        }\n        params.validate_settings().map_err'),
  ('        if manifest.lines_before_identity().as_bytes() != stated {','        if rules_version != 2 && manifest.lines_before_identity().as_bytes() != stated {'))),
10:('the break itself: 3 is an unknown version',lambda: ed('params.rs',
  ('            3 => Rules::V3(PaymentParams::default(), LateFeeParams::default()),\n',''))),
}
n=int(sys.argv[1]); print(P[n][0]); P[n][1]()
