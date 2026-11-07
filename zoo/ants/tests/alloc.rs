//! `on_tick` allocates nothing after construction (ants-design §10.1).
mod common;
use common::*;
use nanocrick::TickHandler;
use nc_ants::consts::RuleSet;
use nc_ants::dvr::DvrRing;
use nc_ants::frames::Frames;
use nc_ants::rules::AntRules;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::{Arc, Mutex};

struct Counting;

thread_local! {
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

// @spec NC-ZOO-ANTS-SIM-019
#[test]
fn on_tick_allocates_nothing() {
    let sc = 4096u64;
    let bytes = sc as usize * 64;
    let w = world();
    for rules in [RuleSet::Basic, RuleSet::Berserker] {
        let dvr = Arc::new(Mutex::new(DvrRing::new(3, bytes)));
        let frames = Arc::new(Frames::new(bytes));
        let t = table(sc, &w, &random_ants(5, 3_000, sc));
        let mut h = AntRules::new(rules, consts(), sc, 2, dvr.clone(), frames.clone());
        let before = COUNT.with(|c| c.get());
        for tick in 1..=12 {
            if tick == 9 {
                dvr.lock().unwrap().set_pending_load(Some(1)); // a DVR fork, too
            }
            h.on_tick(tick, 0, &t);
        }
        let after = COUNT.with(|c| c.get());
        assert_eq!(after - before, 0, "{rules:?}: on_tick allocated");
        assert_eq!(dvr.lock().unwrap().len(), 3);
    }
}
