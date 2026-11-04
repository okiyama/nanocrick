      *> ============================================================
      *> NCWIRE  -  nanocrick WireRecord, ABI v1, 128 bytes.
      *> Canonical. nanocrick_abi.h and every runtime binding must
      *> match these offsets; conformance checks enforce it.
      *> Little-endian. BINARY-* usages are native order (x86-64 LE).
      *> Line 0 (bytes 0..63)   envelope.
      *> Line 1 (bytes 64..127) payload, selected by WR-LAYOUT-ID.
      *> ============================================================
       01  NC-WIRE-RECORD.
      *>   ---- line 0 : envelope --------------------------- offset
           05  WR-SEQUENCE-ID        USAGE BINARY-DOUBLE UNSIGNED.
      *>       0  data: monotonic seq. CHECKPOINT: epoch. TICK: tick
           05  WR-TIMESTAMP-NS       USAGE BINARY-DOUBLE UNSIGNED.
      *>       8  event time, nanoseconds
           05  WR-DOMAIN-ID          USAGE BINARY-LONG UNSIGNED.
      *>      16  dense slot index, must be < slot_count
           05  WR-CATEGORY-CODE      USAGE BINARY-SHORT UNSIGNED.
      *>      20  layout-specific: MCC, command, message type
               88  WRE-CMD-SPAWN         VALUE 1.
               88  WRE-CMD-SET-VELOCITY  VALUE 2.
               88  WRE-CMD-DAMAGE        VALUE 3.
               88  WRE-CMD-DESPAWN       VALUE 4.
               88  WRE-CMD-ABILITY       VALUE 5.
               88  WRE-CMD-SET-ROTATION  VALUE 6.
           05  WR-STATUS-FLAG        USAGE BINARY-CHAR UNSIGNED.
      *>      22  control plane
               88  WR-STATUS-INVALID       VALUE 0.
               88  WR-STATUS-NORMAL        VALUE 1.
               88  WR-STATUS-ALERT         VALUE 2.
               88  WR-STATUS-POISON        VALUE 238.
               88  WR-STATUS-TICK          VALUE 252.
               88  WR-STATUS-END-OF-STREAM VALUE 254.
               88  WR-STATUS-CHECKPOINT    VALUE 255.
               88  WR-STATUS-IS-CONTROL    VALUE 252 254 255.
           05  WR-LAYOUT-ID          USAGE BINARY-CHAR UNSIGNED.
      *>      23  data plane: selects payload REDEFINES
               88  WR-LAYOUT-CONTROL       VALUE 0.
               88  WR-LAYOUT-FRAUD-AUTH    VALUE 1.
               88  WR-LAYOUT-LOB-ORDER     VALUE 2.
               88  WR-LAYOUT-ECS-COMMAND   VALUE 3.
               88  WR-LAYOUT-CLEAR-AUTH    VALUE 4.
               88  WR-LAYOUT-CLEAR-SETTLE  VALUE 5.
      *>          128..255 application layouts (abi-design 7.1)
               88  WR-LAYOUT-APPLICATION   VALUE 128 THRU 255.
           05  WR-PRIMARY-VALUE      USAGE BINARY-DOUBLE SIGNED.
      *>      24  FRAUD amount_cents, LOB price_ticks
           05  WR-PRIMARY-PAIR REDEFINES WR-PRIMARY-VALUE.
      *>      24  ECS: two i32 (pos x,y)
               10  WR-PRIMARY-A      USAGE BINARY-LONG SIGNED.
               10  WR-PRIMARY-B      USAGE BINARY-LONG SIGNED.
           05  WR-SECONDARY-VALUE    USAGE BINARY-DOUBLE UNSIGNED.
      *>      32  FRAUD geo_hash, LOB quantity, CLEARING match_key
           05  WR-SECONDARY-PAIR REDEFINES WR-SECONDARY-VALUE.
      *>      32  ECS: two i32 (vel x,y)
               10  WR-SECONDARY-C    USAGE BINARY-LONG SIGNED.
               10  WR-SECONDARY-D    USAGE BINARY-LONG SIGNED.
           05  WR-RECORD-CRC32       USAGE BINARY-LONG UNSIGNED.
      *>      40  CRC-32/ISO-HDLC of 128 bytes, 40..43 taken as zero
           05  WR-RECORD-FLAGS       USAGE BINARY-CHAR UNSIGNED.
      *>      44  bit0 CRC-PRESENT; all other bits must be zero
           05  WR-DLQ-OP-INDEX       USAGE BINARY-CHAR UNSIGNED.
      *>      45  zero on ingress; 0xFF host or op index on DLQ write
           05  WR-DLQ-REASON         USAGE BINARY-SHORT UNSIGNED.
      *>      46  zero on ingress; NCCONST NC-DLQ-* on DLQ write
           05  WR-OP-SCRATCH.
      *>      48  byte k owned by operator k; zero on ingress/egress
               10  WR-OP-SCRATCH-BYTE USAGE BINARY-CHAR UNSIGNED
                                      OCCURS 16 TIMES.
      *>   ---- line 1 : payload ----------------------------------
           05  WR-PAYLOAD            PIC X(64).
      *>      64  opaque unless a layout below applies
           05  WR-PAYLOAD-FRAUD REDEFINES WR-PAYLOAD.
      *>          layout 1 FRAUD-AUTH                  payload offset
               10  WRF-MERCHANT-ID       USAGE BINARY-DOUBLE UNSIGNED.
      *>           0
               10  WRF-TERMINAL-ID       USAGE BINARY-LONG UNSIGNED.
      *>           8
               10  WRF-CURRENCY-NUMERIC  USAGE BINARY-SHORT UNSIGNED.
      *>          12  ISO 4217 numeric
               10  WRF-ENTRY-MODE        USAGE BINARY-CHAR UNSIGNED.
      *>          14
               10  WRF-CARD-PRESENT      USAGE BINARY-CHAR UNSIGNED.
      *>          15  0 or 1
               10  FILLER                PIC X(48).
      *>          16  reserved, zero
           05  WR-PAYLOAD-LOB REDEFINES WR-PAYLOAD.
      *>          layout 2 LOB-ORDER (draft, NC-GYM-LOB)
               10  WRL-ORDER-ID          USAGE BINARY-DOUBLE UNSIGNED.
      *>           0
               10  WRL-ORIG-ORDER-ID     USAGE BINARY-DOUBLE UNSIGNED.
      *>           8  MODIFY / CANCEL target
               10  WRL-TRADER-ID         USAGE BINARY-LONG UNSIGNED.
      *>          16
               10  WRL-SIDE              USAGE BINARY-CHAR UNSIGNED.
      *>          20  1 BUY  2 SELL
                   88  WRL-SIDE-BUY      VALUE 1.
                   88  WRL-SIDE-SELL     VALUE 2.
               10  WRL-TIME-IN-FORCE     USAGE BINARY-CHAR UNSIGNED.
      *>          21  1 DAY  2 IOC  3 FOK
               10  WRL-ORDER-TYPE        USAGE BINARY-CHAR UNSIGNED.
      *>          22  1 LIMIT  2 MARKET
               10  FILLER                PIC X(1).
      *>          23
               10  WRL-EXEC-QTY          USAGE BINARY-DOUBLE UNSIGNED.
      *>          24  EXEC-REPORT only
               10  WRL-EXEC-PRICE-TICKS  USAGE BINARY-DOUBLE SIGNED.
      *>          32  EXEC-REPORT only
               10  FILLER                PIC X(24).
      *>          40  reserved, zero
           05  WR-PAYLOAD-ECS REDEFINES WR-PAYLOAD.
      *>          layout 3 ECS-COMMAND (NC-ZOO)
               10  WRE-TARGET-TICK       USAGE BINARY-DOUBLE UNSIGNED.
      *>           0
               10  WRE-PLAYER-ID         USAGE BINARY-LONG UNSIGNED.
      *>           8
               10  WRE-TARGET-ENTITY     USAGE BINARY-LONG UNSIGNED.
      *>          12
               10  WRE-AMOUNT            USAGE BINARY-LONG SIGNED.
      *>          16  spawn health (SPAWN), damage (DAMAGE), or
      *>              rotation mrad (SET-ROTATION); 0 for others
               10  WRE-ENTITY-TYPE       USAGE BINARY-SHORT UNSIGNED.
      *>          20  SPAWN only
               10  WRE-ANIM-STATE        USAGE BINARY-SHORT UNSIGNED.
      *>          22
               10  WRE-POS-Z-UM          USAGE BINARY-LONG SIGNED.
      *>          24  SPAWN only; 0 for others
               10  WRE-VEL-Z-MM-S        USAGE BINARY-LONG SIGNED.
      *>          28  SPAWN, SET-VELOCITY; 0 for others
               10  FILLER                PIC X(32).
      *>          32  reserved, zero
           05  WR-PAYLOAD-CLEARING REDEFINES WR-PAYLOAD.
      *>          layouts 4 and 5 CLEARING (draft, NC-GYM-JOIN)
               10  WRC-AUTH-SEQUENCE-ID  USAGE BINARY-DOUBLE UNSIGNED.
      *>           0  SETTLE: referenced auth seq. AUTH: 0
               10  WRC-WINDOW-ID         USAGE BINARY-LONG UNSIGNED.
      *>           8
               10  WRC-CURRENCY-NUMERIC  USAGE BINARY-SHORT UNSIGNED.
      *>          12
               10  FILLER                PIC X(50).
      *>          14  reserved, zero
