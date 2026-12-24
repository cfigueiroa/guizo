#!/usr/bin/env bash
# Asks for each line of draft/targets, a name and targets of rattle, with the published compiler.
set -uo pipefail
root=$PWD
out=$root/out
mkdir -p "$out"
guizo version
guizo bazel . || exit 1
cd rattle || exit 1
status=0
while read -r name targets; do
  [ -n "$name" ] || continue
  SECONDS=0
  # shellcheck disable=SC2086 # Each target is a word.
  bazel test --keep_going --test_output=errors --color=no --curses=no --noshow_progress -- $targets > "$out/$name.log" 2>&1
  code=$?
  echo "== $name: exit $code after $SECONDS s"
  grep -E '(PASSED|FAILED|NO STATUS|TIMEOUT)' "$out/$name.log" | cut -c1-140 | head -60
  if [ $code != 0 ]; then
    status=1
    grep -v '^INFO\|^Loading\|^Analyzing\|^$' "$out/$name.log" | cut -c1-1500 | head -320
  fi
done < "$root/draft/targets"
exit $status
