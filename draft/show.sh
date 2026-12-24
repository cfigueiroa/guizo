#!/usr/bin/env bash
# What the page shows, as the shell prints it. Usage: show.sh PROGRAMS_FOLDER
set -u
programs=$(cd "$1" && pwd)
folder=$(mktemp -d)
ln -s "$programs/bazel-bin/keep_registry/keep_registry" "$folder/keep_registry"
ln -s "$programs/bazel-bin/write_from_agent/write_from_agent" "$folder/write_from_agent"
ln -s "$programs/bazel-bin/read_from_agent/read_from_agent" "$folder/read_from_agent"
PATH=$folder:$PATH
mkdir "$folder/work"
cd "$folder/work" || exit 1
jq --version

show() {
  echo "\$ $1"
  eval "$1"
  local status=$?
  [ "$status" -eq 0 ] || echo "(status $status)"
}

printf '%s\n' '{"Hello":{"version":1,"name":"web-1"}}' \
  '{"Facts":{"processors":8,"memory_total":33554432000,"memory_available":21474836480,"processes":312,"up":86400}}' > lines
show 'cat lines'
show 'keep_registry registry 1766545200 < lines'
show "echo '{\"Hello\":{\"version\":1,\"name\":\"db-1\"}}' | keep_registry registry 1766548800"
show 'cat registry'
show 'jq -r .name registry'
show "jq -r 'select(.facts == null).name' registry"
show "jq -r 'select(.last_seen < 1766548800 - 600).name' registry"
show "jq -r 'select(.facts != null) | \"\\(.name) \\(.facts.memory_available * 100 / .facts.memory_total | floor)%\"' registry"
show "jq -r '.first_seen |= todate | \"\\(.name) \\(.first_seen)\"' registry"
show "jq -c 'select(.name != \"db-1\")' registry > registry.new && mv registry.new registry"
show 'cat registry'
show 'cp registry mine && echo "web-2, bought in May" >> mine'
show 'keep_registry mine 1766548860 < lines'
show 'cat mine'
show 'touch registry.new'
show 'keep_registry registry 1766548860 < lines'
show 'rm registry.new'
show 'write_from_agent < lines | read_from_agent | keep_registry registry 1766548860'
show 'cat registry'
show "echo '{\"name\":\"it\",\"version\":1,\"first_seen\":18446744073709551615,\"last_seen\":9007199254740993,\"facts\":null}' | jq -c ."
show "echo '{\"name\":\"it\",\"version\":1,\"first_seen\":18446744073709551615,\"last_seen\":9007199254740993,\"facts\":null}' | jq -c '.last_seen += 0'"

# How long a registry of many machines takes, for the proved program and for the one in Rust.
theirs=$programs/keep_registry/original/target/release/keep_registry
[ -x "$theirs" ] || (cd "$programs/keep_registry/original" && cargo build --quiet --release --locked)
for count in 100 1000 10000; do
  jq -nc --argjson count "$count" 'range($count) | {name: "machine-\(.)", version: 1, first_seen: 1766545200, last_seen: 1766545200, facts: {processors: 8, memory_total: 33554432000, memory_available: 21474836480, processes: 312, up: 86400}}' > many
  printf '{"Hello":{"version":2,"name":"machine-%s"}}\n' "$((count - 1))" > hello
  for program in keep_registry "$theirs"; do
    cp many registry
    TIMEFORMAT="$count machines, $(basename "$(dirname "$program")")/$(basename "$program"): %R s"
    time "$program" registry 1766548800 < hello
  done
done
