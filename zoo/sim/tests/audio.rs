//! Audio events (NC-ZOO-AUD-*).
mod common;
use common::*;
use nc_abi::AudioEvent;
use nc_zoo::consts::*;
use nc_zoo::sim::Ingest;

fn pitch(src: u32) -> i16 {
    ((src as i64 * 37) % 401 - 200) as i16
}

/// The event must carry the source's position (at emission) and the fixed fields.
fn check(w: &World, ev: &AudioEvent, patch: u16, src: u32, tick: u64) {
    let e = w.ent(src);
    assert_eq!(ev.sound_patch_id, patch, "patch of source {src}");
    assert_eq!(ev.source_entity_id, src);
    assert_eq!(ev.tick_id, tick);
    assert_eq!(ev.pos_x_mm, e.pos_x_um / 1000, "pos_x_mm (truncating division)");
    assert_eq!(ev.pos_y_mm, e.pos_y_um / 1000, "pos_y_mm (truncating division)");
    assert_eq!(ev.pitch_offset_cents, pitch(src));
    assert_eq!(ev.gain_milli_db, 0);
    assert_eq!(ev.flags, 2, "SPATIAL");
    assert_eq!(ev._reserved, 0);
}

// @spec NC-ZOO-AUD-001
#[test]
fn spawns_despawns_abilities_and_damage_kills_emit_their_patch_with_the_source_fields() {
    let mut w = World::new(512);
    let p = (-1_234_567, 7_654_321); // negative: truncation toward zero differs from floor
    w.spawn(1, BOID, (0, 0), (0, 0), 3);
    w.spawn(300, BOID, (-2_999_999, -1_000_001), (0, 0), 1);
    w.spawn(2, BOID, (-3_500_500, 1_999_999), (0, 0), 3);
    assert!(w.audio().is_empty(), "a boid SPAWN is silent");
    w.ticks(20);
    assert!(w.audio().is_empty());
    // ROAR / CHIME for predator / beacon spawns.
    w.spawn(5, PREDATOR, p, (0, 0), 1);
    w.spawn(200, BEACON, (987_654, -123_456), (0, 0), 1);
    let evs = w.audio();
    assert_eq!(evs.len(), 2);
    check(&w, &evs[0], ROAR, 5, 20);
    check(&w, &evs[1], CHIME, 200, 20);
    // BLIP at the despawned entity.
    w.put(Cmd::despawn(5));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], BLIP, 5, 20);
    // WHOOSH at the target, source = target_entity (subject 1, target 2).
    w.put(Cmd::ability(1, 2));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], WHOOSH, 2, 20);
    // POP at a DAMAGE kill; a non-lethal DAMAGE is silent.
    w.put(Cmd::damage(1, 2, 1));
    assert!(w.audio().is_empty());
    w.put(Cmd::damage(1, 300, 5));
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    check(&w, &evs[0], POP, 300, 20);
    assert_eq!(evs[0].pitch_offset_cents, 73, "(300 * 37) mod 401 - 200");
}

// @spec NC-ZOO-AUD-001
#[test]
fn a_catch_that_kills_emits_one_pop_per_dead_boid_in_slot_order_with_the_tick_id() {
    let mut w = World::new(64);
    w.spawn(9, BOID, (0, 0), (2000, 0), 1);
    w.spawn(3, BOID, (0, 0), (2000, 0), 1);
    w.spawn(4, BOID, (0, 0), (2000, 0), 5); // survives: no event
    w.spawn(10, PREDATOR, (0, 0), (2000, 0), 1);
    w.spawn(11, PREDATOR, (0, 0), (2000, 0), 1);
    w.audio(); // the ROARs
    w.tick();
    assert_eq!(w.ent(3).state_flags & ALIVE, 0);
    assert_eq!(w.ent(9).state_flags & ALIVE, 0);
    assert_ne!(w.ent(4).state_flags & ALIVE, 0);
    let evs = w.audio();
    assert_eq!(evs.len(), 2, "two predators on one boid still make one POP");
    check(&w, &evs[0], POP, 3, 0);
    check(&w, &evs[1], POP, 9, 0);
}

// @spec NC-ZOO-AUD-002
#[test]
fn a_full_ring_drops_new_events_and_counts_them() {
    let mut w = World::new(2048);
    for round in 0..6u32 {
        for k in 0..200u32 {
            let slot = round * 200 + k;
            if slot < 1100 {
                w.spawn(slot, BEACON, (slot as i32 * 100, 0), (0, 0), 1);
            }
        }
        w.tick();
    }
    assert_eq!(w.sim.audio_dropped(), 1100 - AUDIO_RING_LEN as u64);
    // Drain a few at a time: oldest first, nothing newer than the first 1024 survives.
    let mut buf = [<AudioEvent as nc_abi::bytemuck::Zeroable>::zeroed(); 10];
    let n = w.sim.drain_audio(&mut buf);
    assert_eq!(n, 10);
    assert_eq!(buf.iter().map(|e| e.source_entity_id).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>());
    let rest = w.audio();
    assert_eq!(rest.len(), AUDIO_RING_LEN - 10);
    assert_eq!(rest.first().unwrap().source_entity_id, 10);
    assert_eq!(rest.last().unwrap().source_entity_id, 1023, "the 76 newest events were the ones dropped");
    assert_eq!(w.sim.audio_dropped(), 76);
    // Room again: the next event is kept.
    w.spawn(1100, BEACON, (0, 0), (0, 0), 1);
    let evs = w.audio();
    assert_eq!(evs.len(), 1);
    assert_eq!(evs[0].source_entity_id, 1100);
    assert_eq!(w.sim.audio_dropped(), 76);
    assert_eq!(w.sim.drain_audio(&mut buf), 0);
}

// @spec NC-ZOO-AUD-003
#[test]
fn replay_and_late_commands_emit_nothing_while_immediate_commands_do() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (2000, 0), 1); // caught at tick 0
    w.spawn(1, PREDATOR, (0, 0), (2000, 0), 1);
    w.spawn(2, BEACON, (5 << 20, 0), (0, 0), 1);
    w.spawn(3, BOID, (-(6 << 20), 0), (800, 0), 1);
    w.spawn(4, BEACON, (-(9 << 20), 0), (0, 0), 1);
    w.tick();
    let first = w.audio();
    assert_eq!(first.iter().filter(|e| e.sound_patch_id == POP).count(), 1, "the live catch is heard once");
    w.ticks(25);
    assert!(w.audio().is_empty());
    let dropped = w.sim.audio_dropped();
    // Late commands: each replays ticks that contain the SPAWNs and the catch, and each would be
    // audible if applied live.
    assert_eq!(w.send(Cmd::set_rot(2, 1).at(0)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::despawn(2).at(3)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::damage(4, 3, 5).at(5)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::spawn(10, PREDATOR, (0, 0), (0, 0), 1).at(7)), Ingest::Replayed);
    assert!(w.audio().is_empty(), "nothing is emitted by a late command or by the replay");
    assert_eq!(w.sim.audio_dropped(), dropped);
    // Control: the same kinds applied immediately are audible.
    w.put(Cmd::despawn(4));
    assert_eq!(w.audio().iter().map(|e| e.sound_patch_id).collect::<Vec<_>>(), vec![BLIP]);
}
