#!/usr/bin/env bash
# What this draft asks: do the two libraries prove here, and how long does it take?
set -uo pipefail
guizo version
SECONDS=0
guizo bazel . || exit 1
echo "== prepared in $SECONDS s"
cd guizo/programs || exit 1
SECONDS=0
bazel build --noshow_progress //coilproto //coilson
status=$?
echo "== proved in $SECONDS s, exit status $status"
SECONDS=0
bazel test --noshow_progress --test_output=errors //coilproto:all //coilson:all
echo "== tested in $SECONDS s, exit status $?"
exit "$status"
