#!/bin/bash
# bins.sh BUILD-LOG CLONE BIN: copies the five programs that the build log names to BIN.
mkdir -p "$3"
for p in nc_gym_card world_params world_check world_gen world_mutate; do
  f=$(grep -o "target/debug/deps/$p-[0-9a-f]*" "$1" | head -1); cp "$2/$f" "$3/$p" && echo "$p $f"
done
