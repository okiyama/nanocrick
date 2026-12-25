S=/home/claude/nc/scratch/fix-export-inspect3
CY=$S/card-year
new() { rm -rf "$S/w/$1"; mkdir -p "$S/w/$1"; cd "$S/w/$1"; cp -a "$S/tpl" run; chmod 777 . run; }
other() { mkdir -p "$1/images"; echo manifest > "$1/ingress.manifest"; }
isp() { [ -f "$1" ] && [ "$(head -c 9 "$1" 2>/dev/null | tr -d '\0')" = precious ]; }
try() { local label=$1 watched=$2; shift 3; local out code; "$@" > "$S/last.out" 2>&1; code=$?; out=$(tr -d "\0" < "$S/last.out"); local kept=LOST; isp "$watched" && kept=kept; echo "$label: exit $code, $kept :: $(echo "$out" | head -2 | tr '\n' ' ' | cut -c1-200)"; isp "$watched" || { rm -f "$watched"; echo precious > "$watched"; }; }
nobody() { setpriv --reuid 65534 --regid 65534 --clear-groups "$@"; }
