f=$1; shift; for p in "$@"; do grep -n -- "$p" $f | cut -c1-${W:-900}; echo "--"; done
