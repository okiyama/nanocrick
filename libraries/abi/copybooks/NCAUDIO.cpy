      *> ============================================================
      *> NCAUDIO  -  nanocrick AudioEventRecord, 32 bytes (draft,
      *> owned by NC-ZOO). Carried on a 32-byte SPSC ring.
      *> ============================================================
       01  NC-AUDIO-EVENT.
           05  AE-TICK-ID            USAGE BINARY-DOUBLE UNSIGNED.
      *>       0
           05  AE-POS-X-MM           USAGE BINARY-LONG SIGNED.
      *>       8
           05  AE-POS-Y-MM           USAGE BINARY-LONG SIGNED.
      *>      12
           05  AE-SOUND-PATCH-ID     USAGE BINARY-SHORT UNSIGNED.
      *>      16
           05  AE-PITCH-CENTS        USAGE BINARY-SHORT SIGNED.
      *>      18  -1200 .. +1200
           05  AE-GAIN-MILLI-DB      USAGE BINARY-SHORT SIGNED.
      *>      20
           05  AE-FLAGS              USAGE BINARY-SHORT UNSIGNED.
      *>      22  bit0 LOOP  bit1 SPATIAL  bit2 INTERRUPT
           05  AE-SOURCE-ENTITY-ID   USAGE BINARY-LONG UNSIGNED.
      *>      24
           05  FILLER                PIC X(4).
      *>      28  reserved, zero
