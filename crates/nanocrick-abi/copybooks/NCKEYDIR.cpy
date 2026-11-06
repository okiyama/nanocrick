      *> ============================================================
      *> NCKEYDIR  -  sparse external key -> dense slot entry, 16 B
      *> (draft). Open addressing, power-of-two table, linear probe.
      *> Slots assigned in first-seen ingress order.
      *> Hash: SplitMix64 finalizer of KD-EXTERNAL-KEY, masked to the
      *> table size; capacity is a power of two fixed at pipeline
      *> start (--keydir-capacity); a key with no empty entry in the
      *> table is dead-lettered as KEYDIR_FULL (14).
      *> Persisted in a sibling file of each savepoint file (.ka
      *> beside .a, .kb beside .b) under the same A/B atomic commit,
      *> header CRC and 64 KiB-chunk Merkle discipline; the savepoint
      *> image itself stays byte-canonical.
      *> ============================================================
       01  NC-KEYDIR-ENTRY.
           05  KD-EXTERNAL-KEY       USAGE BINARY-DOUBLE UNSIGNED.
      *>       0
           05  KD-SLOT-INDEX         USAGE BINARY-LONG UNSIGNED.
      *>       8
           05  KD-STATE              USAGE BINARY-LONG UNSIGNED.
      *>      12  0 EMPTY  1 OCCUPIED
               88  KD-EMPTY          VALUE 0.
               88  KD-OCCUPIED       VALUE 1.
