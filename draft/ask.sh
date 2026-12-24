#!/usr/bin/env bash
# What this draft asks: are the two crates proved, do the tests pass, do both programs do the same, and is each mistake
# refused? The file draft/parts names the parts to ask.
set -uo pipefail
root=$PWD
out=$root/out
mkdir -p "$out"
guizo version
SECONDS=0
guizo bazel . || exit 1
echo "== prepared in $SECONDS s"
cd guizo/programs || exit 1
parts=" $(cat "$root/draft/parts") "
crates=() open=0
for name in machines keep_registry; do
  [ -f "$name/BUILD.bazel" ] && crates+=("$name")
done

if [[ $parts == *" prove "* ]]; then
  for name in "${crates[@]}"; do
    SECONDS=0
    if bazel build --noshow_progress "//$name" > "$out/build-$name.log" 2>&1; then
      echo "PROVED //$name in $SECONDS s"
    else
      echo "OPEN //$name after $SECONDS s"
      open=1
      grep -v '^INFO\|^Loading\|^Analyzing' "$out/build-$name.log" | cut -c1-1500 | head -400
      if [[ $parts == *" goals "* ]]; then
        bazel run --noshow_progress "//$name:$name.dev" > "$out/dev-$name.log" 2>&1
        echo "== what is open in $name"
        cut -c1-1800 "$out/dev-$name.log" | head -300
      fi
    fi
  done
fi
if [[ $parts == *" test "* ]]; then
  SECONDS=0
  bazel test --noshow_progress --test_output=all //machines:machines_test 2>&1 | cut -c1-600 | head -120
  echo "== tested in $SECONDS s"
fi
if [[ $parts == *" compare "* ]]; then
  SECONDS=0
  bash keep_registry/compare.sh 2>&1 | head -250
  echo "== compared in $SECONDS s, exit status ${PIPESTATUS[0]}"
fi
if [[ $parts == *" show "* ]] && [ "$open" -eq 0 ]; then
  bazel build --noshow_progress //write_from_agent //read_from_agent > "$out/show-build.log" 2>&1
  timeout 300 bash "$root/draft/show.sh" . 2>&1 | cut -c1-400
fi
# The rest takes minutes, and is about proved crates.
[ "$open" -eq 0 ] || exit 0
if [[ $parts == *" mistakes "* ]]; then
  SECONDS=0
  timeout 1200 bash "$root/draft/mistakes.sh" . "${crates[@]}"
  echo "== mistakes in $SECONDS s"
fi
if [[ $parts == *" unseen "* ]]; then
  # The mistakes that the proof takes: does the comparison see them?
  for mistake in "$root"/draft/unseen/*.diff; do
    SECONDS=0
    name=$(basename "$mistake" .diff)
    patch --fuzz=0 --no-backup-if-mismatch -s -p1 -d keep_registry < "$mistake" || { echo "UNSEEN $name does not fit"; continue; }
    if bazel build --noshow_progress //keep_registry > "$out/unseen-$name.log" 2>&1; then
      echo "UNSEEN $name is proved in $SECONDS s"
      bash keep_registry/compare.sh > "$out/unseen-$name-compared.log" 2>&1
      echo "UNSEEN $name: the comparison ends with $?"
      grep "^asked\|^case\|^the \|^a " "$out/unseen-$name-compared.log" | head -4 | cut -c1-200
      grep "differences;" "$out/unseen-$name-compared.log"
    else
      echo "UNSEEN $name is refused after $SECONDS s"
      grep "^error" "$out/unseen-$name.log" | head -5 | cut -c1-300
    fi
    patch -R --fuzz=0 --no-backup-if-mismatch -s -p1 -d keep_registry < "$mistake"
  done
fi
exit 0
