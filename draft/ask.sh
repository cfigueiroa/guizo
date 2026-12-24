#!/usr/bin/env bash
# Runs the tests of the lot, those under rattle/tests that the branch adds or changes, with rattle/build/rattle,
# and keeps what each says.
set -uo pipefail
root=$PWD
out=$root/out
mkdir -p "$out/tests"
guizo version
guizo bazel . || exit 1
cd rattle || exit 1
sha256sum build/rattle
# shellcheck disable=SC2046 # Each target is a word.
bazel test --keep_going --test_output=errors --color=no --curses=no --noshow_progress \
  --build_event_json_file="$out/events.json" -- $(cat "$root/draft/targets") > "$out/log" 2>&1
echo "== exit $?"
grep -E '(PASSED|FAILED|NO STATUS|TIMEOUT)' "$out/log" | sort | uniq | cut -c1-150
for one in $(find -L bazel-testlogs/tests bazel-testlogs/compiler -name test.log 2>/dev/null); do
  name=$(dirname "${one#bazel-testlogs/}"); cp "$one" "$out/tests/$(echo "$name" | tr / +).log"
done
echo "== log"
grep -v '^INFO\|^Loading\|^Analyzing\|^$' "$out/log" | cut -c1-700 | head -900
