. /home/julian/Projects/nanocrick-fix-export-inspect/target/insp/lib.sh
E="$CY export"; r() { cp -a "$TPL" "$1"; }
echo "== U. the exception holds only for FILE in DIR"
for plant in none spared-always; do export NC_PLANT=$plant; B=$W/target/debug/card-year; [ $plant = none ] && B=$CY
new; r o; mkdir -p o/kill-7-1; r o/kill-7-1/killed; mkdir o/kill-7-1/killed/sub; ln -s ../../../../cold/f o/kill-7-1/killed/sub/l; prec cold/f; [ -e o/kill-7-1/killed/sub/l ] || echo dangling
say "$plant: outer reaches cold/f through DIR/sub/l, FILE passes outer" cold/f "64 kept" $B export o/kill-7-1/killed --out o/../cold/f; done
unset NC_PLANT; cd "$W"; rm -rf "$S"
