#!/usr/bin/env bash
# What this draft asks: are the crates proved, do their tests pass, do both builds print the same, and is each mistake
# refused? And how far is the next step of a crate, in draft/next? The file draft/parts names the parts to ask.
set -uo pipefail
guizo version
SECONDS=0
guizo bazel . || exit 1
echo "== prepared in $SECONDS s"
out=$(pwd)/out
mkdir -p "$out"
cd guizo/programs || exit 1
parts=" $(cat ../../draft/parts) "
crates="postcard messages read_messages read_to_agent read_from_agent"
[ -d write_messages ] && crates+=" write_messages write_to_agent write_from_agent"

# proved CRATE...: one word for each crate.
proved() {
  local name
  for name in "$@"; do
    if bazel build --noshow_progress "//$name" > "/tmp/$name.log" 2>&1; then echo "PROVED //$name"; else echo "OPEN //$name"; fi
  done
}

if [[ $parts == *" next "* ]]; then
  SECONDS=0
  # The next step of `messages` has another name here, so that what is proved stays as it is. The second copy has no
  # answers. The other crates of the next step are not in guizo/programs yet.
  for name in messages_next messages_bare; do cp -r ../../draft/next/messages "$name"; done
  others=()
  for folder in ../../draft/next/*/; do
    name=$(basename "$folder")
    [ "$name" = messages ] || { cp -r "$folder" "$name"; others+=("$name"); }
  done
  bash ../../draft/bare.sh messages_bare
  for name in messages_next messages_bare "${others[@]}"; do
    to=messages_next
    [ "$name" = messages_bare ] && to=messages_bare
    find "$name" -type f -exec sed -i "s/Rattle\\.messages\\./Rattle.$to./g; s/\"messages\"/\"$to\"/; s/\":messages\"/\":$to\"/; s/\"\\/\\/messages\"/\"\\/\\/$to\"/; s/\\buse messages::/use $to::/" {} +
  done
  bazel build --noshow_progress --keep_going //messages_next $(printf '//%s ' "${others[@]}") > /tmp/next.log 2>&1
  echo "== next: exit status $? after $SECONDS s"
  proved messages_next "${others[@]}"
  head -c 90000 /tmp/next.log
  bazel test --noshow_progress --test_output=errors //messages_next:messages_test 2>&1 | tail -60 | cut -c1-600
  echo "== next in $SECONDS s"
fi
if [[ $parts == *" bare "* ]]; then
  bazel build --noshow_progress --keep_going //messages_bare 2>&1 | head -c 60000
fi
if [[ $parts == *" prove "* ]]; then
  SECONDS=0
  bazel build --noshow_progress --keep_going $(printf '//%s ' $crates)
  echo "== built in $SECONDS s, exit status $?"
  proved $crates
fi
if [[ $parts == *" test "* ]]; then
  SECONDS=0
  bazel test --noshow_progress --keep_going --test_output=all \
    //postcard:postcard_test //messages:messages_test //coilson:coilson_test //coilproto:coilproto_test 2>&1 | head -200
  echo "== tested in $SECONDS s"
fi
if [[ $parts == *" compare "* ]]; then
  SECONDS=0
  bash read_messages/compare.sh 2>&1 | head -250
  echo "== compared in $SECONDS s"
fi
if [[ $parts == *" mistakes "* ]]; then
  SECONDS=0
  timeout 900 bash ../../draft/mistakes.sh . $crates
  echo "== mistakes in $SECONDS s"
fi
exit 0
