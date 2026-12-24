#!/usr/bin/env bash
# The selftest of the package on Linux, and each mutation of it.
set -u
mkdir -p out work
start=$SECONDS
bash guizo/ci/toolchain-selftest.sh > out/selftest.log 2>&1
echo "[the selftest ended with $? after $((SECONDS - start)) s, with $(grep -c '^ok' out/selftest.log) answers]"
grep -a '^error' out/selftest.log | head -20
{ sed -n '1,/^id\t/p' guizo/ci/mutations/ci-shell.tsv; grep '^kit-' guizo/ci/mutations/ci-shell.tsv; } > work/kit.tsv
wc -l work/kit.tsv
start=$SECONDS
python3 guizo/tools/run.py mutation-gate work/kit.tsv > out/gate.log 2>&1
echo "[the gate ended with $? after $((SECONDS - start)) s]"
tail -40 out/gate.log | cut -c1-240
