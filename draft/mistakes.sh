#!/usr/bin/env bash
# Asks for a proof of each crate with each of its mistakes in it, all at once: every mistake gets its own copy.
# Usage: mistakes.sh PROGRAMS CRATE...
set -uo pipefail
cd "$1" || exit 1
shift
targets=() names=() failures=0 refusals=0
for crate in "$@"; do
  for mistake in "$crate"/mistakes/*.diff; do
    [ -f "$mistake" ] || continue
    name=$(basename "$mistake" .diff) copy=${crate}_$(basename "$mistake" .diff | tr - _)
    cp -r "$crate" "$copy"
    if ! patch --fuzz=0 --no-backup-if-mismatch -s -p1 -d "$copy" < "$mistake"; then
      echo "MISTAKE $crate/$name does not fit"
      failures=$((failures + 1))
      continue
    fi
    sed -i "s/Rattle\\.$crate\\./Rattle.$copy./g; s/name = \"$crate\"/name = \"$copy\"/; s/crate = \":$crate\"/crate = \":$copy\"/" "$copy/BUILD.bazel"
    find "$copy" \( -name '*.rt' -o -name '*.antt' \) -exec sed -i "s/Rattle\\.$crate\\./Rattle.$copy./g" {} +
    targets+=("//$copy") names+=("$crate/$name")
  done
done
bazel build --noshow_progress --keep_going "${targets[@]}" > /tmp/mistakes.log 2>&1
for i in "${!targets[@]}"; do
  copy=${targets[$i]#//}
  # The first error under the line that says which crate failed, whole, as `first_error` of guizo/ci/programs.sh.
  first=$(awk -v name="//$copy:$copy " '
    /^ERROR: / { if (count) exit; on = index($0, name) > 0 }
    on && /^error/ { count++ }
    count && /^(INFO|WARNING|Target|Use )/ { exit }
    count > 1 { exit }
    count == 1' /tmp/mistakes.log)
  reason=$(sed -n 's/^Refused with: //p' "${names[$i]%/*}/mistakes/${names[$i]#*/}.diff")
  if [ -n "$reason" ] && grep -qF -- "$reason" <<< "$first"; then
    refusals=$((refusals + 1))
    echo "MISTAKE ${names[$i]} is refused with: $reason"
  else
    failures=$((failures + 1))
    echo "MISTAKE ${names[$i]} does not say: $reason"
    cut -c1-600 <<< "$first" | head -20
  fi
done
echo "$refusals mistakes were refused as they say, $failures were not"
[ "$failures" -eq 0 ]
