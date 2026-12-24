#!/usr/bin/env bash
# The test of the stack, as it is and as it was, with incremental compilation and without.
set -uo pipefail
mkdir -p out
name=a_declaration_keyed_inside_many_blocks_does_not_overflow_the_stack
ask() {
  local status=0
  (cd antt && CARGO_INCREMENTAL=$1 CARGO_TARGET_DIR=$PWD/target-$1 cargo test --locked --workspace --lib "$name") > "out/$2-$1.log" 2>&1 || status=$?
  echo "RESULT $2, CARGO_INCREMENTAL=$1: status $status, $(grep -E "^test tests::modules::$name" "out/$2-$1.log")"
}
(cd antt && cargo --version)
for incremental in 1 0; do
  ask $incremental new
  git apply -R draft/pilha.patch
  ask $incremental old
  git apply draft/pilha.patch
done
grep -h -A3 'panicked at' out/*.log | cut -c1-300
