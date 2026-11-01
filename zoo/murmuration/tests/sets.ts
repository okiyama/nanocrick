import { MeshInstance, Transform, type World } from "@dylanebert/shallot";
import { MaterialTypes, MeshMaterial } from "@dylanebert/shallot/standard/rendering";
import { W } from "./records";

/** A group of world-culled instance entities sharing one `(material type, material row)`. */
export interface InstanceSet {
    type: number;
    material: number;
    /** entity ids, ascending */
    eids: number[];
    /** The set's material parameter row (`first_eid`, `curr_half`, `alpha`, `slot_count`, `time`). */
    params(): Record<string, number> | undefined;
}

/** `cullBounds` radius (m) that covers the whole world: the instance sets of NC-ZOO-VIEW-007. */
export const WORLD_RADIUS_M = 2 * W * 1e-6;

/** Group every entity with `MeshInstance`, `MeshMaterial`, `Transform` and a world-sized `cullBounds` by its material. */
export function instanceSets(world: World): InstanceSet[] {
    const groups = new Map<string, InstanceSet>();
    for (const e of world.query([MeshInstance, MeshMaterial, Transform])) {
        if (Array.from(world.get(e, MeshInstance)!.cullBounds)[3]! < WORLD_RADIUS_M) continue;
        const m = world.get(e, MeshMaterial)!;
        const key = `${m.type}:${m.material}`;
        let g = groups.get(key);
        if (!g) {
            g = {
                type: m.type,
                material: m.material,
                eids: [],
                params: () => world.resource(MaterialTypes).assets[m.type]?.get(m.material) as Record<string, number> | undefined,
            };
            groups.set(key, g);
        }
        g.eids.push(e);
    }
    for (const g of groups.values()) g.eids.sort((a, b) => a - b);
    return [...groups.values()].sort((a, b) => b.eids.length - a.eids.length || a.eids[0]! - b.eids[0]!);
}
