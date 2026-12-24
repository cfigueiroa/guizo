#!/usr/bin/env bash
# The selftest of the script of the programs on Linux, and each mutation that it has to notice.
set -u
mkdir -p out work
start=$SECONDS
bash guizo/ci/programs-selftest.sh > out/selftest.log 2>&1
echo "[the selftest ended with $? after $((SECONDS - start)) s, with $(grep -c '^ok' out/selftest.log) answers]"
grep -a '^error' out/selftest.log | head -20
tail -5 out/selftest.log | cut -c1-300
{ sed -n '1,/^id\t/p' guizo/ci/mutations/ci-shell.tsv; grep -P '\tguizo/ci/programs-selftest.sh\t' guizo/ci/mutations/ci-shell.tsv; } > work/programs.tsv
{ sed -n '1,/^id\t/p' guizo/ci/mutations/tools-py.tsv; grep '^limits-' guizo/ci/mutations/tools-py.tsv; } > work/limits.tsv
wc -l work/programs.tsv work/limits.tsv
for table in limits programs; do
  start=$SECONDS
  python3 guizo/tools/run.py mutation-gate "work/$table.tsv" > "out/$table.log" 2>&1
  echo "[the gate of $table ended with $? after $((SECONDS - start)) s]"
  tail -40 "out/$table.log" | cut -c1-240
done
