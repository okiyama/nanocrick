//! Scratch probe: which named points and how many storage calls the commits of a restarted run have.
use nc_dst::scenario::{order_violations, run_once, Chain, Scenario, BASELINE};
use nc_dst::stream;
use nc_dst::world::{Fault, FaultPlan, Point, SimWorld, Trigger};
use std::sync::Arc;

fn world(scen: &Scenario) -> SimWorld {
    let w = SimWorld::new();
    let r = run_once(&w, scen, BASELINE, Some(4), None);
    assert!(!r.crashed, "{:?}", r.outcome);
    w
}

#[test]
fn restart_points() {
    let chain: Chain = Arc::new(|| vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()]);
    let scen = Scenario::new(stream::sweep_fixture(), 3000, chain);
    let r = run_once(&world(&scen), &scen, BASELINE, None, None);
    let mut at = r.obs.restore_ops.unwrap();
    println!("restarted at epoch 4, commits {:?}; order_violations {:?}", r.epochs, order_violations(&r.obs.log));
    for &e in &r.epochs[..3] {
        let pts: Vec<_> = r.obs.points.iter().filter(|p| p.1 == e).collect();
        let end = pts.last().unwrap().2;
        println!("epoch {e}: operations {at}..={end} ({} calls), points {:?}", end + 1 - at, pts.iter().map(|p| p.0).collect::<Vec<_>>());
        at = end + 1;
    }
    for p in [Point::PayloadPartial(1), Point::HeaderWritten, Point::Synced, Point::TmpWritten, Point::TmpSynced, Point::Renamed, Point::DirSynced] {
        let w = world(&scen);
        w.lock().plan = FaultPlan::new([(Trigger::Point(p, r.epochs[0]), Fault::Crash)]);
        println!("crash planned at {p:?} of epoch {}: fired {}", r.epochs[0], run_once(&w, &scen, BASELINE, None, None).crashed);
    }
}
