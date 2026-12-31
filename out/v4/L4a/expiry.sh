#!/bin/bash
# expiry.sh DIR : expiry and hostile-expiry from the command line alone (release build of the worktree); run through held.sh.
B=$PWD/target/release/card-year; D=$1; T=/home/julian/Projects/nanocrick-notes/out/v4/join/e2e/table.py
rm -rf "$D"; mkdir -p "$D"
say() { echo; echo "\$ $*"; "$@" 2>&1; echo "exit $?"; }
git rev-parse HEAD
say $B run --world expiry --dir "$D/expiry"
say python3 $T "$D/expiry"
kinds=(); for k in duplicate_leg duplicate_message drop_leg swap_legs swap_messages split_by_tick split_by_checkpoint corrupt_record corrupt_tick corrupt_checkpoint clear_crc_flag amount_out_of_range unknown_kind wrong_slot_kind slot_out_of_plan wrong_account request_number_repeated request_number_beyond_log request_number_foreign orphan_clearing early_clearing bad_timestamp status_alert status_poison status_unknown reserved_nonzero layout_unknown layout_catalogue checkpoint_repeated control_nonzero wrong_issuer clearing_above_approval drop_opening payment_repeated payment_numbers_exchanged payment_number_ahead payment_number_unusable payment_amount_out_of_range payment_wrong_account payment_bad_timestamp payment_after_tick payment_before_opening payment_without_opening payment_before_statement payment_flood clearing_after_expiry ; do kinds+=(--mutation $k:1); done
say $B mutate --from "$D/expiry" --dir "$D/hostile-expiry" "${kinds[@]}" --mutation-seed 0000000000000001
say $B run --dir "$D/hostile-expiry"
say python3 $T "$D/hostile-expiry"
for s in expiry hostile-expiry; do
  sha256sum "$D/$s/ingress.bin"
  say $B check-stream "$D/$s"
  say $B compare "$D/$s" --epochs all
  say $B report summary "$D/$s"
  say $B check "$D/$s"
  cp "$D/$s/digest.txt" "$D/$s.digest"
  say $B run --dir "$D/$s" --fresh --check-invariants
  cmp <(grep ^digest "$D/$s.digest") <(grep ^digest "$D/$s/digest.txt") && echo "same digest with --check-invariants"
done
python3 /home/julian/Projects/nanocrick-notes/out/v4/L4a/late_fees.py "$D/expiry" "$D/hostile-expiry" | tee /home/julian/Projects/nanocrick-notes/out/v4/L4a/logs/late-fees.txt
