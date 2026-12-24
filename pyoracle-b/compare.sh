#!/bin/sh
# compare.sh RUN_DIR OUT_DIR: does each file the model wrote equal the pipeline's? If not: the first differing
# byte, the slot or record it lies in, and the field by the rules' layout. Exit 0 equal, 1 different.
exec python3 "$(dirname "$0")/compare.py" "$1" "$2"
