      *> ============================================================
      *> NCRING  -  nanocrick shared-memory SPSC ring header, 384 B.
      *> Records begin at byte 4096. Cursors sit 128 bytes apart so
      *> the adjacent-line prefetcher never pairs them. Cursors are
      *> accessed only with acquire/release atomics by the runtime.
      *> ============================================================
       01  NC-RING-HEADER.
           05  RH-MAGIC              PIC X(8).
      *>       0  "NCRKRING"
           05  RH-LAYOUT-VERSION     USAGE BINARY-SHORT UNSIGNED.
      *>       8  = 1
           05  RH-RECORD-SIZE        USAGE BINARY-SHORT UNSIGNED.
      *>      10  128 wire, 32 audio
           05  FILLER                PIC X(4).
      *>      12
           05  RH-CAPACITY           USAGE BINARY-DOUBLE UNSIGNED.
      *>      16  records, power of two
           05  FILLER                PIC X(104).
      *>      24
           05  RH-PRODUCER-CURSOR    USAGE BINARY-DOUBLE UNSIGNED.
      *>     128  records published, monotonic
           05  FILLER                PIC X(120).
      *>     136
           05  RH-CONSUMER-CURSOR    USAGE BINARY-DOUBLE UNSIGNED.
      *>     256  records consumed, monotonic
           05  FILLER                PIC X(120).
      *>     264
