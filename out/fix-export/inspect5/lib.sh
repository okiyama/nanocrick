# attack harness. A finished run is the template; "precious" marks bytes that must survive.
W=/home/julian/Projects/nanocrick-fix-export-inspect
CY=${CY:-$W/target/insp/card-year-clean}
S=$W/target/tmp/insp4; TPL=$W/target/insp/tpl
new() { cd "$W"; chmod -R u+rwx "$S" 2>/dev/null; rm -rf "$S"; mkdir -p "$S"; cd "$S" || exit 1; }
prec() { mkdir -p "$(dirname "$1")"; rm -f "$1"; printf precious > "$1"; }
# say WHAT FILE WANT cmd...   FILE is a real path whose bytes are watched ("-" for none; "@x" watches that x is still a link)
say() { local what=$1 file=$2 want=$3; shift 3; local out code kept=LOST
  out=$(timeout 60 "$@" 2>&1); code=$?
  case $file in -) kept=n/a;; @*) [ -L "${file#@}" ] && kept=kept;; *) [ "$(head -c 8 "$file" 2>/dev/null | tr -d '\0')" = precious ] && kept=kept;; esac
  local m="  "; [ "$code $kept" = "$want" ] || m="!!"
  echo "$m $what | ${*/#$CY/card-year} | exit $code | $kept | want $want | ${out:0:150}"; }

PATH=$W/target/insp:$PATH
