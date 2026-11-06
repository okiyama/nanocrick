      *> ============================================================
      *> NCOPABI  -  operator ABI descriptors.
      *> NC-OP-INFO 64 B: returned by nc_op_info().
      *> NC-OP-CTX  24 B: passed to nc_op_apply / nc_op_apply_batch.
      *> nc_op_apply_batch (n >= 1) returns uint32_t m (1..n)
      *> including any failing record at verdicts[m-1]; host
      *> resumes at recs + m.
      *> ============================================================
       01  NC-OP-INFO.
           05  OI-ABI-VERSION        USAGE BINARY-LONG UNSIGNED.
      *>       0  = 1
           05  OI-LAYOUT-ID          USAGE BINARY-CHAR UNSIGNED.
      *>       4  accepted wire layout
               88  OI-LAYOUT-APPLICATION   VALUE 128 THRU 255.
           05  FILLER                PIC X(1).
      *>       5
           05  OI-PROFILE-ID         USAGE BINARY-SHORT UNSIGNED.
      *>       6  required state profile
               88  OI-PROFILE-APPLICATION  VALUE 32768 THRU 65535.
           05  OI-OWNED-SLOT-BYTES   USAGE BINARY-DOUBLE UNSIGNED.
      *>       8  bit i = operator may write slot byte i
           05  OI-ALGEBRA-FLAGS      USAGE BINARY-LONG UNSIGNED.
      *>      16  bit0 ASSOC  bit1 COMMUT  bit2 STICKY-ONLY
      *>          STICKY-ONLY: every owned byte sharing an 8B word
      *>          with another operator's owned byte is a 0->1 flag
           05  OI-OWNED-SCRATCH      USAGE BINARY-LONG UNSIGNED.
      *>      20  bit i = operator may write op_scratch byte i
           05  OI-NAME               PIC X(32).
      *>      24  NUL-padded ASCII
           05  FILLER                PIC X(8).
      *>      56
       01  NC-OP-CTX.
           05  OC-EPOCH-ID           USAGE BINARY-DOUBLE UNSIGNED.
      *>       0  last committed epoch
           05  OC-OP-INDEX           USAGE BINARY-LONG UNSIGNED.
      *>       8  position in operator chain
           05  OC-OP-COUNT           USAGE BINARY-LONG UNSIGNED.
      *>      12  chain length
           05  OC-ABI-VERSION        USAGE BINARY-LONG UNSIGNED.
      *>      16
           05  FILLER                PIC X(4).
      *>      20
