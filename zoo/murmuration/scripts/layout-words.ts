// @spec NC-ZOO-VIEW-006
export interface LayoutRow {
    record: string;
    field: string;
    offset: number;
    size: number;
}

/** TypeScript name -> NCSTATE.cpy field (`SS-ENTITY`, rows of record `NC-STATE-SLOT`). */
export const NEEDED = {
    pos_x_um: "SSE-POS-X-UM",
    pos_y_um: "SSE-POS-Y-UM",
    vel_x_mm_s: "SSE-VEL-X-MM-S",
    vel_y_mm_s: "SSE-VEL-Y-MM-S",
    rotation_mrad: "SSE-ROTATION-MRAD",
    health: "SSE-HEALTH",
    type_anim: "SSE-ENTITY-TYPE", // u16 at byte 24; SSE-ANIM-STATE follows at 26: the pair is one u32 word
    state_flags: "SSE-STATE-FLAGS",
    owner_player_id: "SSE-OWNER-PLAYER-ID",
    last_ability_tick: "SSE-LAST-ABILITY-TICK",
    pos_z_um: "SSE-POS-Z-UM",
    vel_z_mm_s: "SSE-VEL-Z-MM-S",
} as const;

/** Word offsets (byte offset / 4) of the entity fields the shader reads; throws when any is absent or misaligned. */
export function entityWords(rows: readonly LayoutRow[]): Record<keyof typeof NEEDED, number> {
    const words = {} as Record<keyof typeof NEEDED, number>;
    for (const [name, field] of Object.entries(NEEDED) as [keyof typeof NEEDED, string][]) {
        const row = rows.find((r) => r.field === field);
        if (!row) throw new Error(`layout listing has no field ${field} (needed for ${name})`);
        if (row.offset % 4 !== 0) throw new Error(`field ${field} is not word aligned (offset ${row.offset})`);
        words[name] = row.offset / 4;
    }
    const type = rows.find((r) => r.field === NEEDED.type_anim)!;
    const anim = rows.find((r) => r.field === "SSE-ANIM-STATE");
    if (!anim || anim.offset !== type.offset + 2)
        throw new Error("SSE-ANIM-STATE does not follow SSE-ENTITY-TYPE inside one u32 word");
    return words;
}
