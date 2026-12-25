#!/usr/bin/env bash
# Asked after the proof: grep beside the program, the time of both, each mistake, and the guarantee in our own words.
set -uo pipefail
out=$2 draft=$(cd "$(dirname "$0")" && pwd) cache=$HOME/.cache/guizo-programs
install -D -m 755 "$1" "$out/print_matching_lines"
program=$out/print_matching_lines
(cd "$draft" && python3 ask_lines.py "$program")
build() { bazel build --noshow_progress --disk_cache="$cache" //print_matching_lines > "$out/$1.log" 2>&1; }
first() {
  awk '/^error/ { c++ } c && /^(ERROR|INFO|WARNING|Target|Use )/ { exit } c == 1' "$out/$1.log" | cut -c1-600 | head -30
}
cd print_matching_lines || exit 1
for m in mistakes/*.diff; do
  n=$(basename "$m" .diff)
  patch --fuzz=0 -s -p1 < "$m" || { echo "NOFIT $n"; continue; }
  s=0; build "$n" || s=$?
  echo "MISTAKE $n: exit $s"; first "$n"
  patch --fuzz=0 -s -R -p1 < "$m"
done
cp "$draft/Guarantee.antt" proofs/
sed -i 's/^pub mod Report$/pub mod Report\nmod Guarantee/' proofs/Lib.antt
s=0; build guarantee || s=$?
echo "GUARANTEE: exit $s"; first guarantee
