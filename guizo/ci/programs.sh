#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Proves Guizo's own programs, which are in guizo/programs, with a compiler that an earlier run of
# this fork built.
#
# Nothing here builds the compiler. The script takes it as a file, and uses it only when its sha256
# is the one in RECORD, which is this fork's record of that compiler. The verdict comes from the
# checker inside it, and not from the sources of antt/ at this commit.
#
# A first build spends most of its time on Rattle's own library, whose proofs each module checks
# again. Bazel keeps what it checked in CACHE_FOLDER, and a later build of the same library takes it
# from there. So whoever can write to that folder can have a false claim accepted: a run may only
# take it from a run that it trusts as much as itself.
#
# `key` prints what that folder depends on: a name for the compiler and the library, and one for
# what the programs use of the library. The folder is worth keeping while both are the same, and
# still of use while the first one is.
#
# Usage: programs.sh key [PROGRAMS_FOLDER [RECORD]]
#        programs.sh prove PATH_TO_COMPILER OUTPUT_FOLDER CACHE_FOLDER [PROGRAMS_FOLDER [RECORD]]
set -euo pipefail

usage="usage: programs.sh key [PROGRAMS_FOLDER [RECORD]]
       programs.sh prove PATH_TO_COMPILER OUTPUT_FOLDER CACHE_FOLDER [PROGRAMS_FOLDER [RECORD]]"
here=$(cd "$(dirname "$0")" && pwd)
command=${1:?$usage}
shift
case $command in
  key) ;;
  prove)
    compiler=$(realpath "${1:?$usage}")
    mkdir -p "${2:?$usage}" "${3:?$usage}"
    out=$(realpath "$2")
    cache=$(realpath "$3")
    shift 3
    ;;
  *) echo "$usage" >&2 && exit 2 ;;
esac
programs=$(realpath "${1:-$here/../programs}")
record=$(realpath "${2:-$here/../measurements/bootstrap-run-50748933656.json}")
rattle=$(realpath "$programs/../../rattle")
wanted=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["compiler"]["sha256"])' "$record")
[[ $wanted =~ ^[0-9a-f]{64}$ ]] || { echo "error: $record has no sha256 of a compiler" >&2 && exit 1; }

# key: the folders that a program outside Rattle's can use, as git names their contents.
if [ "$command" = key ]; then
  library=$(
    echo "$wanted"
    for folder in antt/lib rattle/antt rattle/bazel rattle/examples/zlib rattle/library rattle/logic; do
      git -C "$rattle/.." rev-parse --verify "HEAD:$folder"
    done
  )
  uses=$(cd "$programs" && find . \( -name BUILD.bazel -o -name MODULE.bazel -o -name .bazelversion \) -type f |
    LC_ALL=C sort | xargs cat)
  echo "library=$(sha256sum <<< "$library" | cut -c 1-16)"
  echo "uses=$(sha256sum <<< "$uses" | cut -c 1-16)"
  exit
fi

work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
failures=0
for file in facts.tsv steps.tsv failures.txt; do : > "$out/$file"; done

# fact NAME VALUE
fact() { printf '%s\t%s\n' "$1" "$2" >> "$out/facts.tsv"; }

# fail TEXT
fail() {
  echo "error: $1" >&2
  echo "$1" >> "$out/failures.txt"
  failures=$((failures + 1))
}

# watch_memory FILE keeps in FILE the least memory available and the most swap in use since it was
# started, in kB. It runs beside a step and is stopped when the step ends.
watch_memory() {
  local low="" high=0 available used
  while :; do
    read -r available used < <(awk '/^MemAvailable:/ { a = $2 } /^SwapTotal:/ { t = $2 } /^SwapFree:/ { f = $2 }
      END { print a + 0, t - f }' /proc/meminfo)
    if [ -z "$low" ] || [ "$available" -lt "$low" ]; then low=$available; fi
    if [ "$used" -gt "$high" ]; then high=$used; fi
    printf '%s\t%s\n' "$low" "$high" > "$1.new"
    mv "$1.new" "$1"
    sleep 5
  done
}

# told FILE: prints the end of what a step printed. No line of it is a command to the forge.
told() {
  local token
  token=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
  echo "::stop-commands::$token"
  tail -n 400 "$1"
  echo "::$token::"
}

# step NAME COMMAND...: runs the command in the folder of the programs, and ends with its exit
# status. What it printed goes to NAME.out and NAME.log. steps.tsv gets a line with the seconds that
# it took, its exit status, and the two numbers of watch_memory.
step() {
  local step=$1 status=0 low=- high=- began watcher
  shift
  echo "== $step: $*"
  rm -f "${work:?}/memory"
  watch_memory "$work/memory" > /dev/null 2>&1 &
  watcher=$!
  began=$(date +%s)
  (cd "$programs" && "$@") > "$out/$step.out" 2> "$out/$step.log" || status=$?
  kill "$watcher"
  wait "$watcher" 2> /dev/null || true
  if [ -f "$work/memory" ]; then read -r low high < "$work/memory"; fi
  printf '%s\t%s\t%s\t%s\t%s\n' "$step" "$(($(date +%s) - began))" "$status" "$low" "$high" >> "$out/steps.tsv"
  told "$out/$step.log"
  echo "== $step: exit status $status"
  return "$status"
}

found=$(sha256sum "$compiler" | cut -d ' ' -f 1)
if [ "$found" != "$wanted" ]; then
  echo "error: the sha256 of the compiler is $found, and the record has $wanted" >&2
  exit 1
fi
install -D -m 755 "$compiler" "$rattle/build/rattle"
fact compiler_sha256 "$found"
fact cache_before_mib "$(du -sm "$cache" | cut -f 1)"

# A crate has a target NAME.dev, which prints each goal that is still open. It gives no verdict.
if ! step prove bazel build --keep_going --disk_cache="$cache" --profile="$out/prove.profile.gz" //...; then
  fail "the programs were not proved"
  (cd "$programs" && bazel query 'filter("\.dev$", //...)' 2> /dev/null) > "$work/open" || true
  while read -r target; do
    name=${target##*:}
    step "$name" bazel run --disk_cache="$cache" "$target" || true
    told "$out/$name.out"
  done < "$work/open"

  # Only in the draft. Each folder of programs-tries has files that stand in for those of the
  # programs, and the target to run with them. The first that passes stays for the steps after it.
  tries=$(realpath "$here/../programs-tries")
  for stage in lib bin; do
    kept=""
    for try in "$tries/$stage"-*/; do
      name=$(basename "$try")
      rm -rf "${work:?}/before"
      cp -a "$programs" "$work/before"
      cp -a "$try/files/." "$programs/"
      if step "try-$name" bazel run --disk_cache="$cache" "$(cat "$try/TARGET")"; then kept=${kept:-$try}; fi
      told "$out/try-$name.out"
      rm -rf "${programs:?}"
      cp -a "$work/before" "$programs"
    done
    if [ -n "$kept" ]; then
      fact "kept_$stage" "$(basename "$kept")"
      cp -a "$kept/files/." "$programs/"
    fi
    step "build-$stage" bazel build --keep_going --disk_cache="$cache" //... || true
  done
  step check_windows_paths.dev bazel run --disk_cache="$cache" //check_windows_paths:check_windows_paths.dev || true
  told "$out/check_windows_paths.dev.out"
fi
fact cache_after_mib "$(du -sm "$cache" | cut -f 1)"

{
  echo "### Guizo's own programs"
  echo
  if [ "$failures" -eq 0 ]; then echo "Every one is proved."; else sed 's/^/- /' "$out/failures.txt"; fi
  echo
  echo '| Step | Seconds | Exit status | Least memory available, kB | Most swap in use, kB |'
  echo '|---|---|---|---|---|'
  sed 's/\t/ | /g; s/^/| /; s/$/ |/' "$out/steps.tsv"
  echo
  sed 's/\t/: /; s/^/- /' "$out/facts.tsv"
} > "$out/summary.md"
[ "$failures" -eq 0 ]
