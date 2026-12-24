#!/bin/sh
# compare.sh RUN_DIR OUT_DIR: is each file of oracle.py equal to the pipeline's? If not: offset, slot or record, field.
# The pipeline's side of export-<epoch>.bin is images/epoch-<epoch>.img (--keep-images) or, for the last epoch, export.bin.
exec python3 -B "$(dirname "$0")/compare.py" "$@"
