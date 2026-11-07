//! `on_tick` allocates nothing after construction (petri-design §4.1, `NC-ZOO-PETRI-SIM-036`).
mod common;
use common::*;
use nanocrick::{StateTable, TickHandler};
use nc_petri::bitmap::SeedHints;
use nc_petri::command::{seed_record, seeded_cell};
use nc_petri::frames::channel;
use nc_petri::rules::{PetriRules, RulesOpts};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;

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

fn allocs() -> u64 {
    COUNT.with(|c| c.get())
}

// @spec NC-ZOO-PETRI-SIM-036
#[test]
fn on_tick_allocates_nothing_headless_with_hints_and_a_final_copy() {
    let mut p = params(64, 36);
    p.weather = 8;
    p.photosynthesis = 20;
    let sc = p.slot_count();
    let t = StateTable::new(sc);
    let hints = Arc::new(SeedHints::new());
    let mut h = PetriRules::new(&p, hints.clone(), None, RulesOpts { final_tick: Some(300), ..RulesOpts::default() });
    let rec = seed_record(0, [0; 8], [0; 3], 0);
    // Warm up so the run has life, death and dormancy.
    for tick in 1..=200 {
        h.on_tick(tick, 0, &t);
    }
    let probe = allocs();
    let v: Vec<u8> = Vec::with_capacity(10);
    assert!(allocs() > probe, "the counting allocator counts");
    drop(v);
    let before = allocs();
    for tick in 201..=300 {
        if tick % 7 == 0 {
            let i = (tick as u32 * 37) % 2304;
            if slot(&t, i).kind != 1 {
                put(&t, i, &seeded_cell(&rec, p.spawn_energy));
            }
            hints.push(i);
        }
        if tick == 250 {
            for k in 0..65 {
                hints.push(k); // the overflow path: a full rebuild
            }
        }
        h.on_tick(tick, 0, &t);
    }
    assert_eq!(allocs() - before, 0, "on_tick allocated");
}

// @spec NC-ZOO-PETRI-SIM-036, NC-ZOO-PETRI-VIEW-002
#[test]
fn with_an_observer_steady_ticks_allocate_nothing_once_the_pool_has_grown() {
    let mut p = params(64, 36);
    p.weather = 8;
    let sc = p.slot_count();
    let t = StateTable::new(sc);
    let (publ, mut obs) = channel(sc, 16);
    let mut h = PetriRules::new(&p, Arc::new(SeedHints::new()), Some(publ), RulesOpts::default());
    for tick in 1..=200 {
        h.on_tick(tick, 0, &t);
        while obs.with_next(|_| ()).is_some() {}
    }
    // The observer is on this thread too: count only the handler's calls.
    let mut handler_allocs = 0;
    for tick in 201..=300 {
        let b = allocs();
        h.on_tick(tick, 0, &t);
        handler_allocs += allocs() - b;
        while obs.with_next(|_| ()).is_some() {}
    }
    // Growth is allowed only for a delta list longer than a buffer's capacity (base 768 entries
    // here, far above a tick's delta list on this grid).
    assert_eq!(handler_allocs, 0);
}
