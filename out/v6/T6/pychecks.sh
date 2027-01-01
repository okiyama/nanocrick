#!/usr/bin/env bash
# pychecks.sh TREE OUT: the document checks of every folder of third-model, one line each
export PYTHONDONTWRITEBYTECODE=1; cd "$1/gym/card-year/third-model" || exit 1; mkdir -p "$2"
run(){ timeout 1200 python3 "$@" > "$2o" 2>&1; }
for s in tokens/tokens_docs entry-limits/entry_docs card-numbers/numbers_docs stand-in-complete/complete_docs stand-in/standin_docs front-of-path/front_docs year-change/change_docs; do for a in lines facts; do echo "$s.py $a"; done; done > "$2/list"
for s in */*_prose.py approval-kinds/kinds_lines.py; do echo "$s"; done >> "$2/list"
xargs -P3 -L1 bash -c 'n=$(echo "$*" | tr "/ " "__"); timeout 1200 python3 "$@" > "$0/$n.out" 2>&1; echo "$? $*" >> "$0/exits"' "$2" < "$2/list"
sort -k2 "$2/exits" > "$2/exits.txt"; rm "$2/exits"
