#!/usr/bin/env bash
# What this draft asks: are both proved, do they do what `timeout` does, and which mistakes does the proof refuse?
set -uo pipefail
root=$PWD
out=$root/out
mkdir -p "$out/bin"
guizo version
patch --fuzz=0 -s -p1 < draft/cli.patch || exit 1
guizo bazel . || exit 1
cd guizo/programs || exit 1
for name in time_limit run_with_limit; do
  [ -e "$name/src" ] && [ -n "$(ls "$name/src")" ] || continue
  SECONDS=0
  if bazel build --noshow_progress "//$name" > "$out/build-$name.log" 2>&1; then
    echo "== $name proved in $SECONDS s"
  else
    echo "== $name is open after $SECONDS s"
    grep -v '^INFO\|^Loading\|^Analyzing' "$out/build-$name.log" | cut -c1-1200 | head -90
    bazel run --noshow_progress "//$name:$name.dev" > "$out/dev-$name.log" 2>&1
    echo "== what is open in $name"
    cut -c1-1600 "$out/dev-$name.log" | head -260
  fi
done
one=bazel-bin/run_with_limit/run_with_limit
if [ -x "$one" ]; then
  install -D -m 755 "$one" "$out/bin/run_with_limit"
  one=$out/bin/run_with_limit
  cat bazel-bin/run_with_limit/*.axioms 2>/dev/null
  "$one" 1 1 true; echo "true: $?"
  "$one" 1 1 sh -c 'exit 7'; echo "exit 7: $?"
  "$one" 0.5 0.5 sleep 5; echo "sleep 5 in half a second: $?"
  "$one" 0.5 0.5 sh -c 'trap "" TERM; sleep 5; sleep 5'; echo "ignores TERM: $?"
  "$one" 1 1 sh -c 'kill -11 $$'; echo "signal 11: $?"
  "$one" 1 1 not-there; echo "not there: $?"
  "$one" 1 1 /etc/passwd; echo "not to be run: $?"
  "$one" 1; echo "too few: $?"
  "$one" --alone "$out/lock" 2 1 sleep 1 & sleep 0.3; "$one" --alone "$out/lock" 2 1 true; echo "second copy: $?"; wait
  "$one" --alone "$out/lock" 2 1 true; echo "after it: $?"
  SECONDS=0
  [ -e "$root/draft/short" ] || python3 -B -W error "$root/guizo/tools/run.py" --root "$root" same-limits "$one"
  echo "== compared in $SECONDS s, exit status $?"
fi
SECONDS=0
(cd "$root" && python3 -B -W error -m unittest discover -s guizo/tools/tests -p test_same_limits.py) 2>&1 | tail -4

build() { bazel build --noshow_progress //time_limit //run_with_limit > "$1" 2>&1; }
first_error() { awk '/^error/ { count++ } count && /^(ERROR|INFO|WARNING|Target|Use )/ { exit } count == 1' "$1"; }
change() { patch --fuzz=0 --no-backup-if-mismatch -s "$@"; }
if [ -x "$one" ]; then
  refused=0
  for mistake in "$PWD"/{time_limit,run_with_limit}/mistakes/*.diff; do
    [ ! -e "$root/draft/short" ] || break
    folder=$(dirname "$(dirname "$mistake")")
    name=$(basename "$folder")/$(basename "$mistake" .diff)
    log=$out/mistake-$(basename "$mistake" .diff).log
    change --dry-run -p1 -d "$folder" < "$mistake" || { echo "== $name does not fit"; continue; }
    change -p1 -d "$folder" < "$mistake"
    status=0
    build "$log" || status=$?
    change -R -p1 -d "$folder" < "$mistake"
    words=$(sed -n 's/^Refused with: //p' "$mistake")
    if [ "$status" -eq 1 ] && first_error "$log" | grep -qF -e "$words"; then
      refused=$((refused + 1))
      echo "== $name: refused: $(first_error "$log" | head -1 | cut -c1-160)"
    else
      echo "== $name: exit status $status, and the first error is:"
      first_error "$log" | cut -c1-400 | head -14
    fi
  done
  echo "== $refused mistakes refused with their own words"
  for mistake in "$root"/draft/past-the-proof/*.diff; do
    name=$(basename "$mistake" .diff)
    change -p1 -d run_with_limit < "$mistake" || { echo "== $name does not fit"; continue; }
    if build "$out/past-$name.log"; then
      install -D -m 755 bazel-bin/run_with_limit/run_with_limit "$out/bin/wrong"
      echo "== $name is not refused. What the comparison says:"
      python3 -B "$root/draft/three.py" "$root" "$out/bin/wrong"
    else
      echo "== $name is refused:"
      first_error "$out/past-$name.log" | cut -c1-400 | head -14
    fi
    change -R -p1 -d run_with_limit < "$mistake"
  done
fi
SECONDS=0
bazel test --noshow_progress --test_output=errors //time_limit:all 2>&1 | tail -40
echo "== tested in $SECONDS s, exit status ${PIPESTATUS[0]}"
