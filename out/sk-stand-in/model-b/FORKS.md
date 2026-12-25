# Forks: rules version 4 (stand-in), model B

Written from `stand-in-specs.md` and `rules-specs.md` only, before the examples file was opened.
No fork was found that changes a byte of any table, egress or dead letter on a stream that starts from
the zero table. The entries below are readings that differ on paper.

## F-1. A repeat or a number below the window: "every byte unchanged" against "set network_next"
`STANDIN-051` (and `AUTH-008`, `AUTH-013`, still in force) says the AUTH slot keeps every byte for
`n < window_base` or a non-zero log entry. `STANDIN-045` says every accepted `AUTH_DECIDE` sets
`network_next` to the greater of its value and `n + 1`.
- Reading A (taken): such a record writes nothing at all.
- Reading B: it still takes the max.
- Input on which they differ: only a table with `network_next < n + 1` for a logged or past `n`
  (for example a hand-made table: log entry 0 = 1, window_base 0, network_next 0; decide n = 0).
  From the zero table `network_next` never falls behind, so no stream separates them.

## F-2. `STANDIN-006` accepts what `WIRE-007` refuses
`STANDIN-006` accepts "when A, ... are as WIRE-008 accepts them for R = 3" and names the parameters, not
the slot-count condition `1 + A x (2 + C + N) <= 2^32 - 1` that is part of `WIRE-008`.
- Reading A (taken): the slot condition still applies (`WIRE-007` is not replaced).
- Reading B: the listed ranges alone suffice.
- Input: `R = 4, A = 100000, N = 65535`.

## F-3. `STANDIN-066`, "as it is when it is not advised"
- Reading A (taken): every approval with response 5 still `PENDING` after the confirm rule is posted with
  `NO_APPROVAL`, including an advised one whose `AUTH_RECORD` never came (`SETTLE-041`, `-042`).
- Reading B: the clause limits the line to unadvised approvals. `SETTLE-041` still applies to the others.
- Input: response 5, advice, clearing, no `AUTH_RECORD`. Both give state 2, flags 1.

## Read and found to have one reading
- A late, routed request with `n - window_base >= 16` that stand-in approves consumes sum and count, is not
  emitted, and settles as response 15, so it declines even when recorded and advised (`052`, `053`,
  `SETTLE-014`, `064`).
- A request that is not routed still moves `network_next` (`045`), so a later, lower, late `n` declines.
- Stand-in ignores `status` and credit, so it approves for an account that was never opened (`036`).
- The confirm hold is `request_amount` of the `AUTH_RECORD`, not the amount of the `AUTH_DECIDE` or of the
  advice (`061`).
- The day reset happens at the TICK that closes the day, not at midnight of a record's timestamp (`068`).
