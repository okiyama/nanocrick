def edit(path, pairs):
    s=open(path).read()
    for a,b in pairs:
        assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
    open(path,'w').write(s)
edit('tests/proof-matrix.rs',[
('"dense-hostile", "payments", "fees", "hostile-payments"]);\n    assert_eq!(matrix::streams(Scale::Long), ["golden", "hostile", "dense", "dense-hostile", "payments", "fees", ',
 '"dense-hostile", "payments", "fees", "expiry", "hostile-payments"]);\n    assert_eq!(matrix::streams(Scale::Long), ["golden", "hostile", "dense", "dense-hostile", "payments", "fees", "expiry", '),
('["short", "hostile-short", "payments", "golden", "fees"]','["short", "hostile-short", "payments", "golden", "fees", "expiry"]'),
('["short", "hostile-short", "payments", "golden", "fees", "slice"]','["short", "hostile-short", "payments", "golden", "fees", "expiry", "slice"]'),
('''rules.version(), 3, "{name}");
            } else {''','''rules.version(), 3, "{name}");
            } else if expiry::OF_VERSION_FOUR.contains(&name) {
                assert_eq!(fixture(name).expect(name).params.rules.version(), 4, "{name}");
            } else {'''),
('NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092\n#[test]\nfn each_scale_of_det','NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092, NC-GYM-CARD-PROOF-1229\n#[test]\nfn each_scale_of_det'),
])
s=open('tests/proof-matrix/expiry.rs').read()
s=s.replace('''use nc_gym_card::wire::{flags, state};
''','''use nc_gym_card::proof::image::export_bytes;
use nc_gym_card::proof::rundir;
use nc_gym_card::wire::{flags, state};
''')
s+='''
// ---- The suites `matrix` and `determinism` over `expiry` ----------------------------------------

/// At the scale `release`: a cell and a process of `matrix` over `expiry`, and the two processes of `determinism`. That these
/// ran `expiry` and no other stream shows in their directories: the stream is that of the fixture, and each of the two
/// processes left the digest held above and 71 epochs of its own.
// @spec NC-GYM-CARD-PROOF-1228, NC-GYM-CARD-PROOF-1229
#[test]
fn a_cell_and_a_process_and_two_processes_over_expiry_pass_at_the_scale_release() {
    let release = |id: &str| SuiteContext { case: Some(id.to_owned()), ..context(&format!("four-{}", id.replace([':', '/', ','], "-")), Scale::Release) };
    for id in ["expiry:1,1,1/b7/r2/v1", "expiry:process/2,1"] {
        let report = matrix::matrix(&release(id)).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    }
    let context = release("runs-agree:expiry");
    let report = determinism::determinism(&context).unwrap();
    assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    assert_both_ran(&context, "runs", "expiry");
    for n in 1..=2 {
        let dir = context.scratch.join(format!("runs-expiry-{n}"));
        let text = std::fs::read_to_string(dir.join(rundir::DIGEST)).unwrap();
        assert!(text.contains("1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f"), "{text}");
        assert_eq!(Epochs::read(&dir).unwrap().epochs.len(), 71);
    }
    // Neither is part of the scale `fast`.
    assert!(matrix::matrix(&SuiteContext { scale: Scale::Fast, ..release("expiry:process/3") }).is_err());
    assert!(determinism::determinism(&SuiteContext { scale: Scale::Fast, ..release("runs-agree:expiry") }).is_err());
}

// @spec NC-GYM-CARD-PROOF-1230
#[test]
fn two_runs_of_expiry_whose_exports_differ_in_the_second_of_one_expiry_do_not_agree() {
    let s = stream("second-of-an-expiry", "expiry");
    let run = run(&s, false);
    let export = Image::from_bytes(&run.export).unwrap();
    let outputs = |export: &[u8]| Golden::of(s.ingress_sha256, &run.egress, &run.dlq, export).digest;
    let first = ProcessRun { digest: outputs(&run.export), epochs: run.epochs.clone() };
    assert_eq!(same_run(&first, &first.clone()), Ok(()));
    // One expired approval, a second earlier and a second later.
    let constants = run_constants(&s.manifest).unwrap();
    let slot = constants.slots(SlotKind::Approval).find(|id| ApprovalSlot(export.slot(*id as u32)).state() == state::EXPIRED).expect("an expired approval") as usize;
    let at = slot * 64 + wire::field(SlotKind::Approval, "settled_s", 4).unwrap().range().start;
    for by in [-1i32, 1] {
        let mut slots = export.slots.clone();
        let second = u32::from_le_bytes(slots[at..at + 4].try_into().unwrap());
        slots[at..at + 4].copy_from_slice(&second.wrapping_add_signed(by).to_le_bytes());
        let bytes = export_bytes(&Image { slots, ..export.clone() });
        let failure = same_run(&first, &ProcessRun { digest: outputs(&bytes), epochs: run.epochs.clone() }).unwrap_err();
        assert!(failure.contains("the digests differ"), "{failure}");
        // The line of the last barrier shows it as well, whatever the digest says.
        let mut epochs = run.epochs.clone();
        epochs.epochs.last_mut().unwrap().state_root = Image::from_bytes(&bytes).unwrap().header.state_root;
        let failure = same_run(&first, &ProcessRun { epochs, ..first.clone() }).unwrap_err();
        assert!(failure.contains("epoch line 70 differs"), "{failure}");
    }
}
'''
open('tests/proof-matrix/expiry.rs','w').write(s)
edit('src/proof/matrix.rs',[('''    type Shape = (Option<Vec<usize>>''','''    // @spec NC-GYM-CARD-PROOF-1230
    #[test]
    fn a_cell_over_expiry_whose_export_has_another_second_at_one_expiry_is_a_failed_case() {
        let stream = Stream::load("expiry", &super::super::probe::toy::scratch("matrix-one-expiry").join("expiry")).unwrap();
        let cell = Cell { partition: &[2, 1], batch_size: Some(7), ring_capacity: Some(2), verify_ownership: false };
        let run = run_in_memory(&stream.manifest, stream.records.clone(), &cell.topology(), false).unwrap();
        let separate = in_memory(&stream, &Topology { partition: Some(vec![3]), ..Topology::default() }).unwrap();
        let report_of = |export: Vec<u8>| {
            let found = Observed { outputs: outputs_of(&stream, &MemoryRun { export, ..run.clone() }), topology: topology_line(&run.topology), epochs: run.epochs.clone() };
            let mut report = SuiteReport::new(Suite::Matrix, Scale::Release);
            enter(&mut report, "cells-equal", "expiry", &Expected { outputs: separate.outputs, epochs: separate.epochs.clone() }, &[(cell, Ok(found))], Cell::name, Cell::topology);
            report
        };
        let sound = report_of(run.export.clone());
        assert_eq!((sound.cases_passed, sound.cases_failed), (1, 0), "{:?}", sound.failures);

        // The slots stand behind the header page of the export. An APPROVAL slot has `state` at byte 48, 4 for `EXPIRED`,
        // and `settled_s` at byte 60.
        let constants = run_constants(&stream.manifest).unwrap();
        let slot = constants.slots(crate::wire::SlotKind::Approval).map(|slot| 4096 + slot as usize * 64).find(|&at| run.export[at + 48] == 4).expect("an expired approval");
        let second = u32::from_le_bytes(run.export[slot + 60..slot + 64].try_into().unwrap());
        for wrong in [second - 1, second + 1] {
            let mut export = run.export.clone();
            export[slot + 60..slot + 64].copy_from_slice(&wrong.to_le_bytes());
            let report = report_of(export);
            assert_eq!((report.cases_passed, report.cases_failed), (0, 1));
            let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
            assert!(failure.starts_with("expiry:2,1/b7/r2/v0: ") && failure.contains("in: export, digest"), "{failure}");
        }
    }

    type Shape = (Option<Vec<usize>>''')])
