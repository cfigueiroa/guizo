#!/usr/bin/env bash
# Builds the generator for ARM and the programs of the tests with it, and runs them under an emulator.
set -uo pipefail
root=$PWD
out=$root/out
mkdir -p "$out"
sudo apt-get update > /dev/null 2>&1
sudo apt-get install -y qemu-user-static > "$out/apt.log" 2>&1 || tail -n 5 "$out/apt.log"
qemu-aarch64-static --version | head -n 1
guizo version
guizo bazel . || exit 1
cd rattle || exit 1
options=(--color=no --curses=no --noshow_progress)

SECONDS=0
bazel build "${options[@]}" //compiler/cli/arm64:rattle_arm64 > "$out/generator.log" 2>&1
code=$?
echo "== the generator: exit $code after $SECONDS s"
if [ $code != 0 ]; then
  grep -v '^INFO\|^Loading\|^Analyzing\|^$' "$out/generator.log" | cut -c1-600 | head -260
  exit 1
fi
ls -l bazel-bin/compiler/cli/arm64/rattle_arm64
bazel-bin/compiler/cli/arm64/rattle_arm64 --help
sha256sum bazel-bin/compiler/cli/arm64/rattle_arm64

SECONDS=0
bazel query "${options[@]}" 'kind("_run_test rule", //tests/... + //examples/...)' > "$out/tests" 2> "$out/query.log"
echo "== tests that run a program: $(wc -l < "$out/tests")"
bazel build "${options[@]}" --keep_going --aspects '//tests/arm64:defs.bzl%for_arm64' --output_groups for_arm64 \
  --target_pattern_file="$out/tests" > "$out/programs.log" 2>&1
echo "== the programs: exit $? after $SECONDS s"
grep -c 'Compiling .* for ARM failed' "$out/programs.log"
grep -A6 'for ARM failed' "$out/programs.log" | grep -v 'for ARM failed\|^--\|Use --\|^$' | cut -c1-300 | sort | uniq -c | sort -rn | head -60

# Runs each program as its test does, and tells how it ended.
one() {
  local folder name answer
  folder=$(dirname "$1")
  name=${folder#bazel-bin/}
  if answer=$(timeout 120 sh "$1" 2>&1); then
    echo "passed ${name%.for_arm64}"
  else
    echo "FAILED ${name%.for_arm64}: $(echo "$answer" | tr '\n' ' ' | cut -c1-300)"
  fi
}
export -f one
export EMULATOR=qemu-aarch64-static
SECONDS=0
find -L bazel-bin -path '*.for_arm64/run.sh' > "$out/scripts" 2> /dev/null
echo "== programs for ARM: $(wc -l < "$out/scripts")"
xargs -P 4 -I{} bash -c 'one {}' < "$out/scripts" > "$out/results"
echo "== ran them in $SECONDS s: $(grep -c '^passed' "$out/results") passed, $(grep -c '^FAILED' "$out/results") failed"
grep '^FAILED' "$out/results" | sort | cut -c1-330 | head -150
tar -chzf "$out/programs.tar.gz" -C bazel-bin $(cd bazel-bin && find -L . -type d -name '*.for_arm64') 2> /dev/null
ls -l "$out/programs.tar.gz"
exit 0
