#!/usr/bin/env bash
# What this draft asks: which goals of print_matching_lines are open, and if none is, does it build and what does it do?
set -uo pipefail
root=$PWD
out=$root/out
cache=$HOME/.cache/guizo-programs
mkdir -p "$out"
found=$(sha256sum < "$COMPILER" | cut -d ' ' -f 1)
echo "== compiler $found"
[ "$found" = f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0 ] || exit 1
install -D -m 755 "$COMPILER" rattle/build/rattle
cd guizo/programs || exit 1

SECONDS=0
status=0
bazel run --noshow_progress --disk_cache="$cache" //print_matching_lines:print_matching_lines.dev \
  > "$out/dev.txt" 2>&1 || status=$?
echo "== trial of print_matching_lines: exit status $status after $SECONDS s"
grep -v '^INFO\|^Loading\|^Analyzing\|^WARNING' "$out/dev.txt" | cut -c1-2000 | head -900
[ "$status" -eq 0 ] || exit 0

SECONDS=0
if bazel build --noshow_progress --disk_cache="$cache" //print_matching_lines > "$out/build.txt" 2>&1; then
  echo "PROVED //print_matching_lines in $SECONDS s"
else
  echo "OPEN //print_matching_lines after $SECONDS s"
  grep -v '^INFO\|^Loading\|^Analyzing' "$out/build.txt" | cut -c1-1500 | head -300
  exit 0
fi
[ ! -f "$root/draft/try.sh" ] || bash "$root/draft/try.sh" "$PWD/bazel-bin/print_matching_lines/print_matching_lines" "$out"
exit 0
