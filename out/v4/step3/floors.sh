#!/bin/bash
for s in fast release; do echo "== $s"; t=$SECONDS; target/release/card-year attack kills --scale $s; echo "exit $? after $((SECONDS-t)) s"; done
