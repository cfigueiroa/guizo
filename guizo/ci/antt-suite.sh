#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# antt-suite.sh SCOPE OUTPUT_FOLDER
#
# Runs the checker's own tests on a copy of the sources and keeps what they printed.
#
#   elab   the tests of the crate antt-elab, as the commit has them
#   now    the tests of the whole workspace, as the commit has them
#   base   the tests of the whole workspace, as the base of the fork has them
#
# A test that fails does not stop the others, and the exit status of cargo is kept as a fact.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
base=rattle-base-3237c149
case ${1:-} in
  elab) tree=HEAD; scope=(-p antt-elab) ;;
  now) tree=HEAD; scope=(--workspace) ;;
  base) tree=$base; scope=(--workspace) ;;
  *) echo "usage: antt-suite.sh elab|now|base OUTPUT_FOLDER" >&2; exit 2 ;;
esac
name=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
rm -f "$out/facts.tsv" "$out/build.log" "$out/tests.log"

fact() {
  printf '%s\t%s\n' "$1" "$2" | tee -a "$out/facts.tsv"
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$root" archive "$tree" antt | tar -x -C "$work"
cd "$work/antt"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
rustup toolchain install "$channel" --profile minimal >&2

fact scope "$name"
fact commit "$(git -C "$root" rev-parse HEAD)"
fact antt_tree "$(git -C "$root" rev-parse "$tree:antt")"
fact toolchain "$(rustc --version)"
fact disk_free_before "$(df --output=avail -k "$work" | tail -1 | tr -d ' ')"

SECONDS=0
status=0
cargo test --locked --no-run "${scope[@]}" > "$out/build.log" 2>&1 || status=$?
fact build_status "$status"
fact build_seconds "$SECONDS"
fact disk_free_built "$(df --output=avail -k "$work" | tail -1 | tr -d ' ')"
tail -3 "$out/build.log"
[ "$status" = 0 ] || exit 1

SECONDS=0
timeout --kill-after=30 "${ANTT_SUITE_LIMIT:-300m}" \
  cargo test --locked --no-fail-fast "${scope[@]}" > "$out/tests.log" 2>&1 || status=$?
fact tests_status "$status"
fact tests_seconds "$SECONDS"
awk '/^test result: / { n++; p += $4; f += $6; i += $8 }
     END { printf "programs\t%d\npassed\t%d\nfailed\t%d\nignored\t%d\n", n, p, f, i }' \
  "$out/tests.log" | tee -a "$out/facts.tsv"
grep -E '^test .* \.\.\. FAILED$|^error: test failed|has overflowed its stack|signal: ' "$out/tests.log" | sort | uniq -c || true
