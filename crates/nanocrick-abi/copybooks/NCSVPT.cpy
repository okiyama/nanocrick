      *> ============================================================
      *> NCSVPT  -  nanocrick SavepointHeader, layout v1, 128 bytes.
      *> File layout of one savepoint file (.a or .b):
      *>   [0 .. 4096)          header page: this record, rest zero
      *>   [4096 .. S)          slot region, slot_count * 64 bytes
      *>   [T .. T+chunks*32)   Merkle leaf hashes, T = 4096-aligned
      *>                        end of slot region
      *> Only deterministic fields. No wall clock, host, runtime id.
      *> ============================================================
       01  NC-SAVEPOINT-HEADER.
           05  SH-MAGIC              PIC X(8).
      *>       0  "NCRKSVPT" as bytes
           05  SH-LAYOUT-VERSION     USAGE BINARY-SHORT UNSIGNED.
      *>       8  = 1
           05  SH-HEADER-SIZE        USAGE BINARY-SHORT UNSIGNED.
      *>      10  = 128
           05  SH-SLOT-SIZE          USAGE BINARY-SHORT UNSIGNED.
      *>      12  = 64
           05  SH-PROFILE-ID         USAGE BINARY-SHORT UNSIGNED.
      *>      14  1 ACCOUNT  2 ENTITY  3 ACCOUNT-WINDOWED
      *>          4 TUBULIN-DIMER
      *>          32768..65535 application profiles (abi-design 8.1)
               88  SH-PROFILE-APPLICATION  VALUE 32768 THRU 65535.
           05  SH-CHUNK-SIZE         USAGE BINARY-LONG UNSIGNED.
      *>      16  = 65536
           05  SH-CHUNK-COUNT        USAGE BINARY-LONG UNSIGNED.
      *>      20  = ceil(slot_count * 64 / 65536)
           05  SH-SLOT-COUNT         USAGE BINARY-DOUBLE UNSIGNED.
      *>      24
           05  SH-EPOCH-ID           USAGE BINARY-DOUBLE UNSIGNED.
      *>      32  last committed epoch
           05  SH-INGRESS-REC-OFFSET USAGE BINARY-DOUBLE UNSIGNED.
      *>      40  ingress records consumed, all kinds
           05  SH-EGRESS-REC-OFFSET  USAGE BINARY-DOUBLE UNSIGNED.
      *>      48  egress records durable
           05  SH-DLQ-REC-OFFSET     USAGE BINARY-DOUBLE UNSIGNED.
      *>      56  dead-letter records durable
           05  SH-STATE-ROOT         PIC X(32).
      *>      64  Merkle root, SHA-256
           05  SH-BARRIER-TS-NS      USAGE BINARY-DOUBLE UNSIGNED.
      *>      96  timestamp_ns of the committing barrier
           05  SH-SLAB-WRITE-OFFSET  USAGE BINARY-DOUBLE UNSIGNED.
      *>     104  committed ingress sidecar slab bytes, 0 none
           05  FILLER                PIC X(12).
      *>     112  reserved, zero
           05  SH-HEADER-CRC32       USAGE BINARY-LONG UNSIGNED.
      *>     124  CRC-32/ISO-HDLC of bytes 0..123
       01  NC-SAVEPOINT-MERKLE-LEAF.
           05  SM-CHUNK-HASH         PIC X(32).
      *>       0  SHA-256(0x00 || chunk bytes)
