#!/bin/bash
# demo.sh : the console commands of the README's section on version 4, with the debug build of this tree.
cd /home/julian/Projects/nanocrick-v5m3 || exit 1
C=target/debug/card-year; T=target/m3/demo; rm -rf $T; mkdir -p $T; set -x
$C run --world expiry --dir $T/demo-expiry || exit 1
$C report decisions $T/demo-expiry --account 0 | grep 'number 1 '
$C generate --fixture hostile-expiry-clearing_after_expiry --dir $T/late || exit 1
$C run --dir $T/late || exit 1
$C report decisions $T/late --account 1 | grep 'number 143 '
$C run --world expiry --rules-version 3 --hold-days 3 --dir $T/refused; echo "exit $?"
