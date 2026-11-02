//! Audio events (NC-ZOO-AUD-*).
mod common;
use common::*;
use nc_abi::AudioEvent;
use nc_zoo::consts::*;
use nc_zoo::sim::Ingest;

fn pitch(src: u32) -> i16 {
    ((src as i64 * 37) % 401 - 200) as i16
}

/// The event must carry the source's position (at emission) in all three axes and the fixed fields.
fn check(w: &World, ev: &AudioEvent, patch: u16, src: u32, tick: u64) {
    let e = w.ent(src);
    assert_eq!(ev.sound_patch_id, patch, "patch of source {src}");
    assert_eq!(ev.source_entity_id, src);
    assert_eq!(ev.tick_id, tick);
    assert_eq!(ev.pos_x_mm, e.pos_x_um / 1000, "pos_x_mm (truncating division)");
    assert_eq!(ev.pos_y_mm, e.pos_y_um / 1000, "pos_y_mm (truncating division)");
    assert_eq!(ev.pos_z_mm, e.pos_z_um / 1000, "pos_z_mm (truncating division)");
    assert_eq!(ev.pitch_offset_cents, pitch(src));
    assert_eq!(ev.gain_milli_db, 0);
    assert_eq!(ev.flags, 2, "SPATIAL");
}

// @spec NC-ZOO-AUD-001
#[test]
fn spawns_despawns_abilities_and_damage_kills_emit_their_patch_with_the_source_fields() {
    let mut w = World::new(512);
    let p = (-1_234_567, 7_654_321, 12_345_678); // negative x: truncation toward zero differs from floor
    w.spawn(B + 1, BOID, (0, 0, 5_000_999), (0, 0, 0), 3);
    w.spawn(B + 300, BOID, (-2_999_999, -1_000_001, 8_765_432), (0, 0, 0), 1);
    w.spawn(B + 2, BOID, (-3_500_500, 1_999_999, 1_999_999), (0, 0, 0), 3);
    w.spawn(7, TREE, (4_444_444, -5_555_555, 7_999_999), (0, 0, 0), 1);
    w.spawn_a(B + 3, BUG, 1, (1_000_000, 2_000_000, 3_000_000), (0, 0, 0), 1);
    assert!(w.audio().is_empty(), "boid, bug and tree SPAWNs are silent");
    w.ticks(20);
    assert!(w.audio().is_empty());
    // ROAR for a predator spawn; a tree or a boid spawn at the same tick adds nothing, and patch 5 is unassigned.
    w.spawn(B + 5, PREDATOR, p, (0, 0, 0), 1);
    w.spawn(20, TREE, (987_654, -123_456, 3_210_987), (0, 0, 0), 1);
    w.spawn(B + 6, BOID, (1, 2, 3), (0, 0, 0), 1);
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], ROAR, B + 5, 20);
    assert_eq!(evs[0].pos_z_mm, 12_345, "pos_z_mm = pos_z_um / 1000");
    assert!(evs.iter().all(|e| (1..=4).contains(&e.sound_patch_id)));
    // BLIP at the despawned entity.
    w.put(Cmd::despawn(B + 5));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], BLIP, B + 5, 20);
    // WHOOSH at the target, source = target_entity (subject B + 1, target B + 2).
    w.put(Cmd::ability(B + 1, B + 2));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], WHOOSH, B + 2, 20);
    // POP at a DAMAGE kill; a non-lethal DAMAGE is silent.
    w.put(Cmd::damage(B + 1, B + 2, 1));
    assert!(w.audio().is_empty());
    w.put(Cmd::damage(B + 1, B + 300, 5));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], POP, B + 300, 20);
    assert_eq!(evs[0].pitch_offset_cents, pitch(B + 300));
}

// @spec NC-ZOO-AUD-001
#[test]
fn a_predator_spawn_of_either_species_roars_and_a_bug_spawn_is_silent() {
    let mut w = World::new(256);
    w.ticks(3);
    let p = (-2_345_678, 3_456_789, 9_876_543);
    w.spawn(B + 1, PREDATOR, p, (0, 0, 0), 1); // a hunter
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], ROAR, B + 1, 3);
    w.spawn_a(B + 2, PREDATOR, 1, p, (0, 0, 0), 1); // a harrier
    let evs = w.audio();
    assert_eq!(evs.len(), 1, "a harrier spawn is as loud as a hunter's");
    check(&w, &evs[0], ROAR, B + 2, 3);
    assert_eq!(evs[0].pos_z_mm, 9_876);
    for species in 0..4u16 {
        w.spawn_a(B + 10 + species as u32, BUG, species, p, (0, 0, 0), 1);
    }
    assert!(w.audio().is_empty(), "no bug SPAWN makes a sound");
    // Bugs die and are dismissed like any entity: DAMAGE pops, DESPAWN blips.
    w.put(Cmd::damage(B + 1, B + 10, 1));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], POP, B + 10, 3);
    w.put(Cmd::despawn(B + 11));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], BLIP, B + 11, 3);
}

// @spec NC-ZOO-AUD-001, NC-ZOO-SIM-009
#[test]
fn only_a_hunters_catch_pops_a_boid_a_harrier_on_top_of_one_is_silent() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (2000, 0, 0), 1);
    w.spawn_a(B + 1, PREDATOR, 1, P0, (2000, 0, 0), 1);
    w.spawn_a(B + 2, BUG, 0, P0, (300, 0, 0), 1);
    w.audio(); // the harrier's ROAR
    w.ticks(2);
    assert!(w.audio().is_empty(), "a harrier catches nothing");
    assert_ne!(w.ent(B).state_flags & ALIVE, 0);
    let at = w.ent(B);
    w.spawn(B + 3, PREDATOR, (at.pos_x_um, at.pos_y_um, at.pos_z_um), (2000, 0, 0), 1); // a hunter arrives on top of it
    w.audio();
    w.tick();
    let evs = w.audio();
    assert_eq!(w.ent(B).state_flags & ALIVE, 0, "the hunter caught it");
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], POP, B, 2);
}

// @spec NC-ZOO-AUD-001, NC-ZOO-IN-007
#[test]
fn a_static_entity_killed_or_despawned_emits_pop_or_blip_at_its_own_position() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (0, 0, 0), 3);
    w.spawn(7, TREE, (4_444_444, -5_555_555, 7_999_999), (0, 0, 0), 1);
    w.spawn(8, TREE, (-1_000_001, 2_000_002, 3_000_003), (0, 0, 0), 1);
    assert!(w.audio().is_empty(), "tree SPAWNs are silent");
    w.put(Cmd::damage(B, 7, 1)); // the tree dies
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], POP, 7, 0);
    assert_eq!(evs[0].pos_z_mm, 7_999);
    w.put(Cmd::despawn(8));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], BLIP, 8, 0);
    assert_eq!((evs[0].pos_x_mm, evs[0].pos_y_mm, evs[0].pos_z_mm), (-1000, 2000, 3000));
}

// @spec NC-ZOO-AUD-001, NC-ZOO-SIM-009
#[test]
fn a_catch_that_kills_emits_one_pop_per_dead_boid_in_slot_order_with_the_tick_id() {
    let mut w = World::new(128);
    w.spawn(B + 9, BOID, P0, (2000, 0, 0), 1);
    w.spawn(B + 3, BOID, P0, (2000, 0, 0), 1);
    w.spawn(B + 4, BOID, P0, (2000, 0, 0), 5); // survives: no event
    w.spawn(B + 10, PREDATOR, P0, (2000, 0, 0), 1);
    w.spawn(B + 11, PREDATOR, P0, (2000, 0, 0), 1);
    w.audio(); // the ROARs
    w.tick();
    assert_eq!(w.ent(B + 3).state_flags & ALIVE, 0);
    assert_eq!(w.ent(B + 9).state_flags & ALIVE, 0);
    assert_ne!(w.ent(B + 4).state_flags & ALIVE, 0);
    let evs = w.audio();
    assert_eq!(evs.len(), 2, "two predators on one boid still make one POP");
    check(&w, &evs[0], POP, B + 3, 0);
    check(&w, &evs[1], POP, B + 9, 0);
    // The POP sits at the dead boid's integrated position, altitude included.
    assert_eq!(evs[0].pos_z_mm, w.ent(B + 3).pos_z_um / 1000);
    assert!(evs[0].pos_z_mm > 5000, "the boids fly near Z_CRUISE = 11534 mm");
}

// @spec NC-ZOO-AUD-002
#[test]
fn a_full_ring_drops_new_events_and_counts_them() {
    let mut w = World::new(2048);
    for round in 0..6u32 {
        for k in 0..200u32 {
            let slot = round * 200 + k;
            if slot < 1100 {
                w.spawn(B + slot, PREDATOR, (slot as i32 * 100, 0, 9 << 20), (0, 0, 0), 1);
            }
        }
        w.tick();
    }
    assert_eq!(w.sim.audio_dropped(), 1100 - AUDIO_RING_LEN as u64);
    // Drain a few at a time: oldest first, nothing newer than the first 1024 survives.
    let mut buf = [<AudioEvent as nc_abi::bytemuck::Zeroable>::zeroed(); 10];
    let n = w.sim.drain_audio(&mut buf);
    assert_eq!(n, 10);
    assert_eq!(buf.iter().map(|e| e.source_entity_id).collect::<Vec<_>>(), (B..B + 10).collect::<Vec<_>>());
    let rest = w.audio();
    assert_eq!(rest.len(), AUDIO_RING_LEN - 10);
    assert_eq!(rest.first().unwrap().source_entity_id, B + 10);
    assert_eq!(rest.last().unwrap().source_entity_id, B + 1023, "the 76 newest events were the ones dropped");
    assert_eq!(w.sim.audio_dropped(), 76);
    // Room again: the next event is kept.
    w.spawn(B + 1100, PREDATOR, (0, 0, 9 << 20), (0, 0, 0), 1);
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    assert_eq!(evs[0].source_entity_id, B + 1100);
    assert_eq!(w.sim.audio_dropped(), 76);
    assert_eq!(w.sim.drain_audio(&mut buf), 0);
}

// @spec NC-ZOO-AUD-003
#[test]
fn replay_and_late_commands_emit_nothing_while_immediate_commands_do() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (2000, 0, 0), 1); // caught at tick 0
    w.spawn(B + 1, PREDATOR, P0, (2000, 0, 0), 1);
    w.spawn(2, TREE, off(P0, (5 << 20, 0, 0)), (0, 0, 0), 1);
    w.spawn(B + 3, BOID, off(P0, (-(6 << 20), 0, -(1 << 20))), (800, 0, 0), 1);
    w.spawn(4, TREE, off(P0, (-(9 << 20), 0, -(2 << 20))), (0, 0, 0), 1);
    w.tick();
    let first = w.audio();
    assert_eq!(first.iter().filter(|e| e.sound_patch_id == POP).count(), 1, "the live catch is heard once");
    w.ticks(25);
    assert!(w.audio().is_empty());
    let dropped = w.sim.audio_dropped();
    // Late commands: each replays ticks that contain the SPAWNs and the catch, and each would be
    // audible if applied live.
    assert_eq!(w.send(Cmd::set_rot(B + 3, 1).at(0)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::despawn(2).at(3)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::damage(4, B + 3, 5).at(5)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::spawn(B + 10, PREDATOR, P0, (0, 0, 0), 1).at(7)), Ingest::Replayed);
    assert!(w.audio().is_empty(), "nothing is emitted by a late command or by the replay");
    assert_eq!(w.sim.audio_dropped(), dropped);
    // Control: the same kinds applied immediately are audible.
    w.put(Cmd::despawn(4));
    assert_eq!(w.audio().iter().map(|e| e.sound_patch_id).collect::<Vec<_>>(), vec![BLIP]);
}
