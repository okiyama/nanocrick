import sys
which,R=sys.argv[1:3]; C=R+'/gym/card-year/src/proof/'
def sub(p,*prs):
    s=open(p).read()
    for a,b,n in prs:
        assert s.count(a)==n,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w').write(s)
if which=='tests':
    sub(C+'compare/payments/tests.rs',('(88, 1)','(123, 1)',2),(' | "F0-versions-3-4" => "2 x 61".to_owned(),',' => "2 x 61".to_owned(),\n            "F0-versions-3-4" => "2 x 92".to_owned(),',1))
    sub(C+'compare/payments/tests/expiry.rs',
     ('("the egress", |_, r| r.outputs.egress.clear())','("the egress", |_, r| r.outputs.egress.extend([0; 128]))',1),
     ('        assert_eq!(manifest.records.checkpoint, savepoints(id)','        // A manifest is refused whose clearings can come later than the end of the term.\n        assert!(term.is_none_or(|t| manifest.params.clearing_lag_weights.len() <= t as usize), "{id}");\n        assert_eq!(manifest.records.checkpoint, savepoints(id)',1))
    sub(R+'/docs/intent/gym/card-year/proof/proof-design.md',("that states the example's `hold_days` and an `uncleared_permille` of 0.","that states the example's `hold_days`, an `uncleared_permille` of 0 and no more `clearing_lag_weights` than the term has days, since the world leaf refuses a manifest that has more (`NC-GYM-CARD-WORLD-385`).",1))
elif which=='judged':
    sub(C+'check/tests.rs',('        image_judged(&mut report, &name, 7, checked);\n        assert_eq!(report.passed(), passes,','        image_judged(&mut report, &name, 7, checked);\n        report.floor(&name("image judged"), 1);\n        assert_eq!(report.passed_with(&[]), passes,',1))
else:
    sub(C+'compare/payments.rs',('''        let params = WorldParams {
            rules,''','''        let mut params = WorldParams {
            rules,''',1),('''            ..WorldParams::slice()
        };
        // No generator made''','''            ..WorldParams::slice()
        };
        // The world leaf refuses a term below the longest delay of a clearing, and these records draw none.
        if let Some(holds) = params.rules.holds() {
            params.clearing_lag_weights.truncate(holds.hold_days as usize);
        }
        // No generator made''',1))
