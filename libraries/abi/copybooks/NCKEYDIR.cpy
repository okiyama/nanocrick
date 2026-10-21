      *> ============================================================
      *> NCKEYDIR  -  sparse external key -> dense slot entry, 16 B
      *> (draft). Open addressing, power-of-two table, linear probe.
      *> Slots assigned in first-seen ingress order.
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
