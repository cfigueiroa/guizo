#!/usr/bin/env bash
# Compares random programs between rustc and the published compiler, in four processes.
set -uo pipefail
out=$PWD/out
mkdir -p "$out"
guizo version
rustc --version
minutes=${MINUTES:-60}
seeds=${SEEDS:-100000}
cat > "$out/build.sh" << 'END'
#!/bin/sh
# build.sh PROGRAM EXECUTABLE [-O3]
[ "${3:-}" = -O3 ] && set -- "$1" "$2" --release
exec guizo build --threads 1 ${3:+"$3"} -o "$2" "$1"
END
chmod +x "$out/build.sh"
for one in 0 1 2 3; do
  timeout "${minutes}m" python3 draft/fuzz/run.py --rattle "$out/build.sh" --start $((one * 1000000)) --seeds "$seeds" \
    --o3-every 2 --out "$out/kept" > "$out/run-$one.log" 2>&1 &
done
wait
cat "$out"/run-*.log | grep '^seed ' > "$out/lines"
echo "== seeds: $(wc -l < "$out/lines")"
sed 's/^seed [0-9]*: //' "$out/lines" | tr ';' '\n' | sed 's/^ *//' | awk '{print $1, $2}' | sort | uniq -c
echo "== differences and crashes"
grep -E ' (differs|crashed|slow|generator)' "$out/lines" | cut -c1-300 | head -60
echo "== refused"
grep -o 'refused .*' "$out/lines" | sed 's/;.*//' | sort | uniq -c | sort -rn | head -20 | cut -c1-240
tail -n 3 "$out"/run-*.log | cut -c1-200
exit 0
