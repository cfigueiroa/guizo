#!/usr/bin/env bash
# What the core files of the tests that overflow a stack cost, with the setting of the machine and without them.
set -uo pipefail
mkdir -p out
echo "core_pattern: $(cat /proc/sys/kernel/core_pattern)"
echo "limit of a core file: $(ulimit -S -c) soft, $(ulimit -H -c) hard"
df -h /
guizo bazel . > /dev/null 2>&1
cd rattle || exit 1
bazel build //tests/config:all //tests/errors:dialect/waiting_constants_test > ../out/build.log 2>&1
echo "RESULT build: status $?"
ask() {
  local name=$1 from=$SECONDS status=0
  shift
  (while :; do df --output=avail -BM / | tail -n 1 | tr -dc '0-9\n'; sleep 0.5; done > "../out/$name.room") &
  local sampler=$!
  bazel test --nocache_test_results "$@" > "../out/$name.log" 2>&1 || status=$?
  kill $sampler
  echo "RESULT $name: status $status, $((SECONDS - from)) s, room: first $(head -n 1 "../out/$name.room") MiB, least $(sort -n "../out/$name.room" | head -n 1) MiB"
  grep -E '^//.* (PASSED|FAILED|TIMEOUT|NO STATUS)' "../out/$name.log" | awk '{print $1, $2, $3, $4}' | sort -k4 -t ' ' | tail -n 12
}
slow="//tests/config:in_thread_overflows_the_default_test //tests/config:in_thread_overflows_the_default.baseline_test //tests/config:hosted_in_thread_overflows_the_default_test //tests/config:hosted_in_thread_overflows_the_default.baseline_test"
ask constants //tests/errors:dialect/waiting_constants_test
ask as-it-is $slow
sudo sysctl kernel.core_pattern='|/bin/false'
ask without-core-files $slow
ask all-of-config //tests/config:all
exit 0
