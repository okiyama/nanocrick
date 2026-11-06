      *> ============================================================
      *> NCSTATE  -  nanocrick StateSlot, ABI v1, 64 bytes.
      *> One slot per dense domain_id. Slot k lives at savepoint
      *> file offset 4096 + k * 64. Profile chosen by the savepoint
      *> header SH-PROFILE-ID.
      *> ============================================================
       01  NC-STATE-SLOT.
           05  SS-BYTES              PIC X(64).
      *>   ---- profile 1 ACCOUNT (fraud-velocity) ----------- offset
           05  SS-ACCOUNT REDEFINES SS-BYTES.
               10  SSA-TOTAL-SPEND-CENTS USAGE BINARY-DOUBLE SIGNED.
      *>           0  owner fraud.spend, wrapping i64
               10  SSA-TX-COUNT          USAGE BINARY-DOUBLE UNSIGNED.
      *>           8  owner fraud.velocity, wrapping u64
               10  SSA-LAST-TIMESTAMP-NS USAGE BINARY-DOUBLE UNSIGNED.
      *>          16  owner fraud.geo, 0 = never seen
               10  SSA-LAST-GEO-HASH     USAGE BINARY-DOUBLE UNSIGNED.
      *>          24  owner fraud.geo
               10  SSA-RISK-FLAGS.
      *>          32  byte k = rule k, value 0 or 1, sticky
                   15  SSA-RISK-SPEND        USAGE BINARY-CHAR UNSIGNED.
      *>              32  owner fraud.spend
                   15  SSA-RISK-VELOCITY     USAGE BINARY-CHAR UNSIGNED.
      *>              33  owner fraud.velocity
                   15  SSA-RISK-GEO          USAGE BINARY-CHAR UNSIGNED.
      *>              34  owner fraud.geo
                   15  FILLER                PIC X(5).
      *>              35  reserved, zero
               10  FILLER                PIC X(24).
      *>          40  reserved, zero
      *>   ---- profile 2 ENTITY (NC-ZOO) ----------------------------
           05  SS-ENTITY REDEFINES SS-BYTES.
               10  SSE-POS-X-UM          USAGE BINARY-LONG SIGNED.
      *>           0
               10  SSE-POS-Y-UM          USAGE BINARY-LONG SIGNED.
      *>           4
               10  SSE-VEL-X-MM-S        USAGE BINARY-LONG SIGNED.
      *>           8
               10  SSE-VEL-Y-MM-S        USAGE BINARY-LONG SIGNED.
      *>          12
               10  SSE-ROTATION-MRAD     USAGE BINARY-LONG SIGNED.
      *>          16
               10  SSE-HEALTH            USAGE BINARY-LONG SIGNED.
      *>          20
               10  SSE-ENTITY-TYPE       USAGE BINARY-SHORT UNSIGNED.
      *>          24  WGSL reads 24..27 as one u32
               10  SSE-ANIM-STATE        USAGE BINARY-SHORT UNSIGNED.
      *>          26
               10  SSE-STATE-FLAGS       USAGE BINARY-LONG UNSIGNED.
      *>          28  bit0 ALIVE  bit1 SHIELDED  bit2 HIT-FLASH
               10  SSE-OWNER-PLAYER-ID   USAGE BINARY-LONG UNSIGNED.
      *>          32
               10  SSE-LAST-ABILITY-TICK USAGE BINARY-LONG UNSIGNED.
      *>          36
               10  SSE-POS-Z-UM          USAGE BINARY-LONG SIGNED.
      *>          40  altitude, micrometers
               10  SSE-VEL-Z-MM-S        USAGE BINARY-LONG SIGNED.
      *>          44
               10  FILLER                PIC X(16).
      *>          48  reserved, zero
      *>   ---- profile 3 ACCOUNT-WINDOWED (draft) -------------------
           05  SS-ACCOUNT-WINDOWED REDEFINES SS-BYTES.
               10  SSAW-TOTAL-SPEND-CENTS USAGE BINARY-DOUBLE SIGNED.
      *>           0  owner fraud.spend, wrapping i64
               10  SSAW-TX-COUNT          USAGE BINARY-DOUBLE UNSIGNED.
      *>           8  owner fraud.velocity, wrapping u64
               10  SSAW-LAST-TIMESTAMP-NS USAGE BINARY-DOUBLE UNSIGNED.
      *>          16  owner fraud.geo, 0 = never seen
               10  SSAW-LAST-GEO-HASH     USAGE BINARY-DOUBLE UNSIGNED.
      *>          24  owner fraud.geo
               10  SSAW-RISK-FLAGS.
      *>          32  byte k = rule k, value 0 or 1, sticky
                   15  SSAW-RISK-SPEND
                       USAGE BINARY-CHAR UNSIGNED.
      *>              32  owner fraud.spend
                   15  SSAW-RISK-VELOCITY
                       USAGE BINARY-CHAR UNSIGNED.
      *>              33  owner fraud.velocity
                   15  SSAW-RISK-GEO
                       USAGE BINARY-CHAR UNSIGNED.
      *>              34  owner fraud.geo
                   15  SSAW-WINDOW-HEAD
                       USAGE BINARY-SHORT UNSIGNED.
      *>              35  owner fraud.velocity, u16 ring head (35..36)
                   15  FILLER                 PIC X(3).
      *>              37  reserved, zero (37..39)
               10  SSAW-WINDOW-BUCKETS.
      *>          40  owner fraud.velocity, 12 x u16 buckets (40..63)
                   15  SSAW-BUCKET OCCURS 12 TIMES
                                   USAGE BINARY-SHORT UNSIGNED.
      *>   ---- profile 4 TUBULIN-DIMER (NC-GYM-QUGB) ----------------
           05  SS-TUBULIN-DIMER REDEFINES SS-BYTES.
               10  SST-DISORDER-SEED      USAGE BINARY-DOUBLE UNSIGNED.
      *>           0  static-disorder seed
               10  SST-FRAME-INDEX        USAGE BINARY-LONG UNSIGNED.
      *>           8  MD frame 0..3099, 4294967295 = ordered 1JFF
               10  SST-SITE-PRESENT       USAGE BINARY-CHAR UNSIGNED
                                          OCCURS 8 TIMES.
      *>          12  Trp1..Trp8: 1 present, 0 removed
               10  SST-DIMER-FLAGS        USAGE BINARY-CHAR UNSIGNED.
      *>          20  bit0 added pocket Trp; bits 1-7 zero
               10  FILLER                 PIC X(43).
      *>          21  reserved, zero
