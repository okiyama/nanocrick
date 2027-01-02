#!/bin/bash
# H-8: a source line with a top-level key "nanocrick" is sent to unclaimed as reserved_key,
# unless some value in it is nested deeper than 127 levels: then `nc-ingest emit` writes an alert
# line with two "nanocrick" members.
# usage: repro.sh REPO [DEPTH]   (cargo build --release -p nanocrick-ingress -p nc-cli)
set -u
REPO=${1:?repo}; DEPTH=${2:-128}; ING=$REPO/target/release/nc-ingest; NC=$REPO/target/release/nc-rust
D=$(mktemp -d); cd "$D"
cat > map.yaml <<'Y'
layout: fraud_auth
slot_count: 1000
coat_check: true
fields:
  sequence_id:     { sequence: auto }
  timestamp_ns:    { from: ts, timestamp: rfc3339 }
  domain_id:       { from: account_uuid, intern: dense }
  category_code:   { from: mcc, as: u16 }
  primary_value:   { from: amount_cents, as: i64 }
  secondary_value: { from: merchant.name, hash: xxh64 }
Y
python3 - "$DEPTH" <<'PY'
import sys
n = int(sys.argv[1])
base = '"ts":"2026-11-06T09:16:00Z","account_uuid":"acct-%d","mcc":"5944","amount_cents":650000,"merchant":{"name":"Corner Grocer"}'
with open("in.jsonl", "w") as f:
    # line 0: an alert (650000 cents is above the spend limit), no reserved key
    f.write("{" + base % 0 + "}\n")
    # line 1: the same with a top-level key "nanocrick": must be unclaimed, reserved_key
    f.write("{" + base % 1 + ',"nanocrick":"mine"}\n')
    # line 2: the same again, and one value nested n levels deep
    f.write("{" + base % 2 + ',"nanocrick":"mine","x":' + "[" * n + "]" * n + "}\n")
PY
run() { nice -n 19 timeout 60 "$@"; echo "exit $?"; }
run "$ING" transcode --mapping map.yaml --in in.jsonl --format jsonl --out ingress.bin --rejects rejects.jsonl --slab slab.bin --interner interner.bin
run "$NC" run --in ingress.bin --out egress.bin --dlq dlq.bin --savepoint sp --profile account --layout fraud_auth --slots 1000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3
run "$ING" emit --egress egress.bin --slab slab.bin --out alerts.jsonl --unclaimed unclaimed.jsonl
echo "== unclaimed.jsonl"; cat unclaimed.jsonl
echo "== alerts.jsonl (middle of long lines cut)"; cut -c1-60,$((140))-400 alerts.jsonl | sed -E 's/\[{20,}\]{20,}/[…]/'
echo "== lines of alerts.jsonl with more than one \"nanocrick\" member:"
grep -c '"nanocrick".*"nanocrick"' alerts.jsonl
echo "scratch: $D"
