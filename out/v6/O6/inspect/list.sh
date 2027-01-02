#!/bin/bash
# list.sh DIR OUT: names of all tests of nc-gym-card-oracle in clone DIR, as "binary: name"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$1" || exit 1
cargo test -p nc-gym-card-oracle -- --list 2>&1 | awk '/Running/{b=$2=="unittests"?$3:$2; sub(/^tests\//,"",b)} /: test$/{sub(/: test$/,""); print b": "$0}' | sort > "$2"
