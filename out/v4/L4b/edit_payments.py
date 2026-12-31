import sys
stage=sys.argv[1]
def sub(p,*prs):
    s=open(p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w').write(s)
P='payments.rs'
if stage=='stub':
    sub(P,('pub mod calendar;\n','pub mod calendar;\npub mod expiries;\npub mod expiry;\n'),
    ('    /// PROOF-1185.\n    pub const SAVEPOINT: &str = "the savepoint between the payments of T8 holds the sum and the owed number";\n','''    /// PROOF-1185.
    pub const SAVEPOINT: &str = "the savepoint between the payments of T8 holds the sum and the owed number";
    /// PROOF-1207.
    pub const EXPIRY_STREAMS: &str = "33 expiry streams ran through the pipeline and through the oracle";
    /// PROOF-1209.
    pub const EXPIRY_PIPELINE: &str = "the pipeline gives the values stated for the expiry case";
    /// PROOF-1210.
    pub const EXPIRY_ORACLE: &str = "the oracle gives the values stated for the expiry case";
    /// PROOF-1204.
    pub const EXPIRY_INVARIANTS: &str = "the invariant checker reports no violation at any barrier of an expiry case";
    /// PROOF-1213.
    pub const EXPIRY_RESUMED: &str = "a run stopped before the expiry goes on as the uninterrupted one";
    /// PROOF-1214.
    pub const VERSIONS_3_AND_4: &str = "a stream in which nothing expires runs alike under the rules versions 3 and 4";
'''),
    ('''/// The first difference between a run at rules version 2 and one of the same records at version 3, by one program. The
/// tables of the pipeline differ in the run tag, which comes from the manifest; the oracle has one tag for both.
''','''/// The first difference between a run at the rules version before that of `later` and one of the same records at that of
/// `later`, by one program. The tables of the pipeline differ in the run tag, which comes from the manifest; the oracle has
/// one tag for both.
'''),
    ('pub fn versions_2_and_3(program: &str, three: &EdgeStream,','pub fn neighbouring_versions(program: &str, later: &EdgeStream,'),
    ('difference_but_for(&three.constants(1)?, a, b, 0, but);\n    Ok(difference.map(|d| format!("{program}: rules version 2 against 3: {d}")))','difference_but_for(&later.constants(1)?, a, b, 0, but);\n    let version = later.rules_version;\n    Ok(difference.map(|d| format!("{program}: rules version {} against {version}: {d}", version - 1)))'),
    ('versions_2_and_3("pipeline", &three, &a.outputs','neighbouring_versions("pipeline", &three, &a.outputs'),
    ('versions_2_and_3("oracle", &three, &oracle_a','neighbouring_versions("oracle", &three, &oracle_a'))
    t=open('payments/tests/worked.rs').read().replace('versions_2_and_3(','neighbouring_versions(').replace('comparison_of_the_neighbouring_versions(','comparison_of_the_versions_2_and_3(')
    open('payments/tests/worked.rs','w').write(t)
    open('payments/expiries.rs','w').write('// lane: proof-compare\n//! The worked examples L1 to L32 and X1 of `approval-life-examples.md`, as constants.\n')
    open('payments/expiry.rs','w').write('''// lane: proof-compare
//! The worked examples of an approval's expiry (`proof-design.md` §9.5).

use super::worked::WorkedCase;
use super::EdgeStream;

/// The expiry streams, in the order of the page.
pub fn expiry_cases() -> Vec<WorkedCase> {
    vec![]
}

/// The stream of the example with this name, such as `L26`.
pub fn expiry_stream(_id: &str) -> Option<EdgeStream> {
    None
}
''')
if stage=='code':
    sub(P,('    /// A case of overtaken payments of `rules-design.md` §10.4.\n    Overtaken(WorkedCase),\n','''    /// A case of overtaken payments of `rules-design.md` §10.4.
    Overtaken(WorkedCase),
    /// An example of `approval-life-examples.md`.
    Expiry(WorkedCase),
    /// The records of L1 or of F0 at the rules versions 3 and 4, with a term that outlasts the run.
    WithoutExpiry(&'static str),
'''),
    ('/// The fee streams the suite has to run, and the streams of overtaken payments.\nconst FEE_STREAMS: usize = 28;\nconst OVERTAKEN_STREAMS: usize = 17;\n','/// The fee streams the suite has to run, the streams of overtaken payments and the expiry streams.\nconst FEE_STREAMS: usize = 28;\nconst OVERTAKEN_STREAMS: usize = 17;\nconst EXPIRY_STREAMS: usize = 33;\n'),
    ('const P0_WITHOUT_CHARGE: &str = "P0-versions-2-3";\n','const P0_WITHOUT_CHARGE: &str = "P0-versions-2-3";\nconst L1_WITHOUT_EXPIRY: &str = "L1-versions-3-4";\nconst F0_WITHOUT_EXPIRY: &str = "F0-versions-3-4";\n/// The longest term, in days.\nconst LONGEST_TERM: u32 = 3_660;\n'),
    ('.chain(further).chain(of_version_3).collect()','.chain(further).chain(of_version_3).chain(of_version_4).collect()'),
    ('        let of_version_3 = of_version_3.chain(worked::overtaken_cases().into_iter().map(EdgeCase::Overtaken));\n','''        let of_version_3 = of_version_3.chain(worked::overtaken_cases().into_iter().map(EdgeCase::Overtaken));
        let of_version_4 = expiry::expiry_cases().into_iter().map(EdgeCase::Expiry);
        let of_version_4 = of_version_4.chain([EdgeCase::WithoutExpiry(L1_WITHOUT_EXPIRY), EdgeCase::WithoutExpiry(F0_WITHOUT_EXPIRY)]);
'''),
    ('EdgeCase::Versions(id) | EdgeCase::WithoutCharge(id) => id,','EdgeCase::Versions(id) | EdgeCase::WithoutCharge(id) | EdgeCase::WithoutExpiry(id) => id,'),
    ('EdgeCase::Fee(case) | EdgeCase::Overtaken(case) => case.id,','EdgeCase::Fee(case) | EdgeCase::Overtaken(case) | EdgeCase::Expiry(case) => case.id,'),
    ('assertion::OVERTAKEN_INVARIANTS, assertion::RESUMED],\n        };','assertion::OVERTAKEN_INVARIANTS, assertion::RESUMED],\n            EdgeCase::Expiry(_) => &[AGREES, assertion::EXPIRY_PIPELINE, assertion::EXPIRY_ORACLE, assertion::EXPIRY_INVARIANTS, assertion::EXPIRY_RESUMED],\n            EdgeCase::WithoutExpiry(_) => &[AGREES, assertion::VERSIONS_3_AND_4],\n        };'),
    ('''                let three = if id == F8_WITHOUT_CHARGE { worked::f8() } else { stream_of("P0").with_late_fees([0, 0]) };
                let two = three.at_version(2);
                let (a, b) = (pipeline(&format!("{id}-2"), &two)?, pipeline(&format!("{id}-3"), &three)?);
                count(&a);
                count(&b);
                let (oracle_a, oracle_b) = (programs.oracle(&two)?, programs.oracle(&three)?);
                let engine = neighbouring_versions("pipeline", &three, &a.outputs, &b.outputs)?;
                let oracle = neighbouring_versions("oracle", &three, &oracle_a, &oracle_b)?;
''','''                let three = if id == F8_WITHOUT_CHARGE { worked::f8() } else { stream_of("P0").with_late_fees([0, 0]) };
                let two = three.at_version(2);
                both_versions(&two, &three)?
            }
            EdgeCase::WithoutExpiry(_) => {
                let three = if id == L1_WITHOUT_EXPIRY { expiry::expiry_stream("L1").expect("a worked example").at_version(3) } else { worked::f0() };
                both_versions(&three, &three.with_hold_days(LONGEST_TERM))?
            }
'''),
    ('''                vec![disagreements(&a, &oracle_a, &b, &oracle_b), engine.into_iter().chain(oracle).collect()]
            }
            EdgeCase::Overtaken(case) => {''','''            EdgeCase::Overtaken(case) => {'''),
    ('''            violated.extend(unsound(&ran));
            Ok(ran)
        };
''','''            violated.extend(unsound(&ran));
            Ok(ran)
        };
        // The same records at two neighbouring rules versions, each against the oracle, then each program against itself.
        let mut both_versions = |before: &EdgeStream, later: &EdgeStream| -> Result<Vec<Vec<String>>, ProofError> {
            let [a, b] = [before, later].map(|stream| pipeline(&format!("{id}-{}", stream.rules_version), stream));
            let (a, b) = (a?, b?);
            count(&a);
            count(&b);
            let (oracle_a, oracle_b) = (programs.oracle(before)?, programs.oracle(later)?);
            let engine = neighbouring_versions("pipeline", later, &a.outputs, &b.outputs)?;
            let oracle = neighbouring_versions("oracle", later, &oracle_a, &oracle_b)?;
            Ok(vec![disagreements(&a, &oracle_a, &b, &oracle_b), engine.into_iter().chain(oracle).collect()])
        };
'''),
    ('resumed_failures(&case.stream.constants(1)?, &ran, &resumed),\n                ];\n                if id == T8 {','resumed_failures(&case.stream.constants(1)?, STOPPED_AMONG_OVERTAKEN, &ran, &resumed),\n                ];\n                if id == T8 {'),
    ('''fn resumed_failures(constants: &RunConstants, ran: &Ran,''','''fn resumed_failures(constants: &RunConstants, epoch_id: u64, ran: &Ran,'''),
    ('// @spec NC-GYM-CARD-PROOF-1184\nfn resumed_failures','// @spec NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1213\nfn resumed_failures'),
    ('&resumed.outputs, &ran.outputs, STOPPED_AMONG_OVERTAKEN, &[]);','&resumed.outputs, &ran.outputs, epoch_id, &[]);'),
    ('// @spec NC-GYM-CARD-PROOF-1184\n    fn resumed(','// @spec NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1213\n    fn resumed('),
    ('// @spec NC-GYM-CARD-PROOF-1081, NC-GYM-CARD-PROOF-1082\n','// @spec NC-GYM-CARD-PROOF-1081, NC-GYM-CARD-PROOF-1082, NC-GYM-CARD-PROOF-1214, NC-GYM-CARD-PROOF-1215\n'),
    ('// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1180\nfn streams_ran','// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1180, NC-GYM-CARD-PROOF-1207\nfn streams_ran'),
    ('// @spec NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1183\nfn unsound','// @spec NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1183, NC-GYM-CARD-PROOF-1204\nfn unsound'),
    ('NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1185\npub fn attack','NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1185, NC-GYM-CARD-PROOF-1204, NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1208, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210, NC-GYM-CARD-PROOF-1213, NC-GYM-CARD-PROOF-1214, NC-GYM-CARD-PROOF-1236\npub fn attack'),
    ('pub const STOPPED_AMONG_OVERTAKEN: u64 = 11;\n','''pub const STOPPED_AMONG_OVERTAKEN: u64 = 11;

/// The barrier at which an expiry case is stopped once: its fifth, and of the three of L30 the second. For L26 this is the
/// stop that the example describes.
// @spec NC-GYM-CARD-PROOF-1213
fn stopped_before_expiry(id: &str) -> u64 {
    if id == "L30" { 2 } else { 5 }
}
'''),
    ('let (mut fee_streams, mut overtaken_streams) = (0, 0);','let (mut fee_streams, mut overtaken_streams, mut expiry_streams) = (0, 0, 0);'),
    ('            EdgeCase::Overtaken(_) if judged.is_ok() => overtaken_streams += 1,\n','            EdgeCase::Overtaken(_) if judged.is_ok() => overtaken_streams += 1,\n            EdgeCase::Expiry(_) if judged.is_ok() => expiry_streams += 1,\n'),
    ('OVERTAKEN_STREAMS, overtaken_streams);\n','OVERTAKEN_STREAMS, overtaken_streams);\n        streams_ran(&mut report, assertion::EXPIRY_STREAMS, EXPIRY_STREAMS, expiry_streams);\n'))
    s=open(P).read()
    a='''                judged
            }
        })
    }
}
'''
    assert s.count(a)==1
    s=s.replace(a,'''                judged
            }
            EdgeCase::Expiry(case) => {
                let (ran, oracle) = (programs.pipeline(id, &case.stream)?, programs.oracle(&case.stream)?);
                count(&ran);
                let epoch_id = stopped_before_expiry(id);
                let resumed = programs.resumed(id, &case.stream, epoch_id)?;
                vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                    resumed_failures(&case.stream.constants(1)?, epoch_id, &ran, &resumed),
                ]
            }
        })
    }
}
''')
    open(P,'w').write(s)
    sub('payments/worked.rs',("/// The stream of F8, whose payment is in time.\n","""/// The stream of F0 and F1.
pub(super) fn f0() -> EdgeStream {
    stream(&fee_examples()[0])
}

/// The stream of F8, whose payment is in time.
"""),('// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1072, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1182\npub fn value_failures','// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1072, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1182, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210, NC-GYM-CARD-PROOF-1211'))
