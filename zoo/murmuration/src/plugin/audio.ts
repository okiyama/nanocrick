import type { Resource, System, World } from "@dylanebert/shallot";
import { play, registerClip } from "@dylanebert/shallot/audio";
import { ZooHost } from "./host";
import { UploadSystem } from "./upload";

const SAMPLE_RATE = 48_000;
/** The pre-rendered pitch variants (cents); an event plays the one nearest its `pitch_offset_cents`. */
export const PITCH_VARIANTS = [-150, 0, 150] as const;
/** Sound patches 1..4 (NCAUDIO.cpy / zoo-design.md §6); an event with any other patch id is ignored. */
export const PATCH = { Pop: 1, Whoosh: 2, Blip: 3, Roar: 4 } as const;
const MAX_PLAYS_PER_FRAME = 24;
const VOLUME: Record<number, number> = { 1: 0.35, 2: 0.55, 3: 0.4, 4: 0.8 };

function noise(seed: number): () => number {
    let s = seed >>> 0 || 1;
    return () => {
        s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
        return s / 2147483648 - 1;
    };
}

/** Procedural PCM for one patch; `ratio` scales every frequency (the pitch variants). */
export function synthesize(patch: number, ratio: number): Float32Array {
    const seconds = [0, 0.16, 0.5, 0.14, 0.9][patch]!;
    const out = new Float32Array(Math.round(seconds * SAMPLE_RATE));
    const rand = noise(patch * 7919);
    let phase = 0;
    let low = 0;
    for (let i = 0; i < out.length; i++) {
        const t = i / SAMPLE_RATE;
        const u = t / seconds;
        let v = 0;
        switch (patch) {
            case PATCH.Pop: {
                phase += (2 * Math.PI * ratio * (700 * Math.exp(-u * 5) + 140)) / SAMPLE_RATE;
                v = (Math.sin(phase) * 0.8 + rand() * 0.35 * Math.exp(-u * 9)) * Math.exp(-u * 5);
                break;
            }
            case PATCH.Whoosh: {
                low += (rand() - low) * Math.min(1, (0.04 + 0.5 * Math.sin(Math.PI * u) ** 2) * ratio);
                v = low * 2.4 * Math.sin(Math.PI * u) ** 1.5;
                break;
            }
            case PATCH.Blip: {
                phase += (2 * Math.PI * ratio * (880 + 440 * u)) / SAMPLE_RATE;
                v = Math.sin(phase) * Math.min(1, t * 400) * Math.exp(-u * 4);
                break;
            }
            case PATCH.Roar: {
                const base = 64 * ratio * (1 + 0.15 * Math.sin(t * 9));
                phase += (2 * Math.PI * base) / SAMPLE_RATE;
                const saw = (((phase / (2 * Math.PI)) % 1) * 2 - 1) * 0.5;
                low += (rand() * 0.6 + saw - low) * 0.12;
                v = low * Math.sin(Math.PI * Math.min(1, u * 1.4)) * Math.exp(-u * 2.2);
                break;
            }
        }
        out[i] = Math.max(-1, Math.min(1, v * 0.9));
    }
    return out;
}

/** Registered clip handles: `ids[patch][variant]`. */
export interface AudioClipsValue {
    ids: number[][];
}

export const AudioClips: Resource<AudioClipsValue> = {
    create: () => ({ ids: [] }),
};

/** Synthesize and register the four patches in three pitch variants each (`registerClip`, NC-ZOO-VIEW-009). */
export function registerPatches(world: World): void {
    const clips = world.resource(AudioClips);
    for (const patch of Object.values(PATCH)) {
        clips.ids[patch] = PITCH_VARIANTS.map((cents) =>
            registerClip(world, synthesize(patch, 2 ** (cents / 1200)), SAMPLE_RATE, `patch-${patch}${cents >= 0 ? "+" : ""}${cents}`),
        );
    }
}

/**
 * `Murmuration/Audio` (simulation group, after the upload system that hands the events over): play the procedural clip of
 * each event the replies reported since the last frame, at the event's position.
 * @spec NC-ZOO-VIEW-009
 */
export const AudioSystem: System = {
    name: "Murmuration/Audio",
    group: "simulation",
    after: [UploadSystem],
    update(world) {
        const host = world.resource(ZooHost);
        if (host.audio.length === 0) return;
        const events = host.audio.splice(0);
        const ids = world.resource(AudioClips).ids;
        for (const event of events.slice(-MAX_PLAYS_PER_FRAME)) {
            const variants = ids[event.soundPatchId];
            if (!variants) continue;
            let nearest = 0;
            for (let i = 1; i < PITCH_VARIANTS.length; i++)
                if (Math.abs(PITCH_VARIANTS[i]! - event.pitchOffsetCents) < Math.abs(PITCH_VARIANTS[nearest]! - event.pitchOffsetCents))
                    nearest = i;
            play(world, variants[nearest]!, {
                position: [event.posXMm / 1000, event.posZMm / 1000, -event.posYMm / 1000],
                volume: VOLUME[event.soundPatchId] ?? 0.5,
            });
        }
    },
};
