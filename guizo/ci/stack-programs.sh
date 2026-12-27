#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Asks three things of guizo/stack that its own tests do not:
#
# - The examples of the page build with the published compiler and with rustc, and do the same with both.
# - guizo/ci/stack.sh notices a test that fails, a crate that does not build, and a test that prints a line which
#   looks like a result.
# - Each program of guizo/stack/missing, which shows what the compiler lacks, still ends as its first lines say.
#   When the compiler learns one, this fails, and the program goes away with its row on the page.
#
# Usage: stack-programs.sh TOOLCHAIN NEW_OUTPUT_FOLDER
set -euo pipefail

usage="usage: stack-programs.sh TOOLCHAIN NEW_OUTPUT_FOLDER"
here=$(cd "$(dirname "$0")" && pwd)
stack=$(realpath "$here/../stack")
GUIZO_HOME=$(realpath -e "${1:?$usage}")
export GUIZO_HOME
[ ! -e "${2:?$usage}" ] || { echo "error: there is something at $2 already" >&2; exit 2; }
mkdir -p "$2"
out=$(realpath "$2")
work=$(mktemp -d)
failures=0
fail() {
  echo "error: $*" >&2
  failures=$((failures + 1))
}

# ---- the examples ---------------------------------------------------------------------------------------
"$stack/build.sh" "$stack/examples/csv_to_json.rs" "$work/guizo" csv json
for name in csv json; do
  rustc --edition 2024 --crate-type rlib --crate-name "$name" "$stack/$name/src/lib.rs" -o "$work/lib$name.rlib"
done
rustc --edition 2024 --extern "csv=$work/libcsv.rlib" --extern "json=$work/libjson.rlib" "$stack/examples/csv_to_json.rs" -o "$work/rust"

# says NAME STATUS INPUT WANTED: both programs must end with the status, and print the wanted text.
says() {
  local name=$1 kind status
  for kind in guizo rust; do
    status=0
    printf '%b' "$3" | "$work/$kind" > "$out/$name.$kind.out" 2>&1 || status=$?
    [ "$status" = "$2" ] || fail "$name, $kind: it ended with $status, and not with $2"
    printf '%b' "$4" | cmp - "$out/$name.$kind.out" || fail "$name, $kind: it printed something else"
  done
}
says records 0 'name,said\nAna,"yes, ""now"""\nJosé,\n' '{"name":"Ana","said":"yes, \\"now\\""}\n{"name":"José","said":""}\n'
says no-last-line-break 0 'a,b\r\n1,2' '{"a":"1","b":"2"}\n'
says open-quote 1 'a,b\n1,"2\n' 'csv_to_json: line 3: UnterminatedQuote\n'
says one-name-twice 1 'a,a\n1,2\n' 'csv_to_json: record 1: two columns are called a\n'
says too-few 1 'a,b\n1,2\n3\n' 'csv_to_json: record 2: 1 fields under 2 columns\n'

# The one that serves a folder: what a client gets over HTTP/1.1, over HTTP/2 and in a WebSocket.
"$stack/build.sh" "$stack/examples/serve_folder.rs" "$work/serve.guizo" files http server ws
externs=()
while IFS=: read -r folder name uses _; do
  case " compress http http2 runtime server no_panic datetime files ws " in *" $name "*) ;; *) continue ;; esac
  used=()
  for one in ${uses//,/ }; do used+=(--extern "$one=$work/lib$one.rlib"); done
  rustc --edition 2024 -L "$work" ${used[@]+"${used[@]}"} --crate-type rlib --crate-name "$name" "$stack/$folder/src/lib.rs" -o "$work/lib$name.rlib"
  externs+=(--extern "$name=$work/lib$name.rlib")
done < <(grep -v '^#' "$stack/crates.txt")
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/examples/serve_folder.rs" -o "$work/serve.rust"
mkdir -p "$work/site/notes"
printf 'Hello from a folder\n' > "$work/site/hello.txt"
printf '<p>Notes</p>\n' > "$work/site/notes/index.html"
printf 'not for you\n' > "$work/outside.txt"
cat > "$work/echo.py" << 'END'
# The handshake and the masked "Hello" are the examples of RFC 6455, sections 1.3 and 5.7.
import socket
import sys

with socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=20) as wire:
    wire.sendall(b"GET /echo HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                 b"Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n")
    wire.sendall(bytes.fromhex("818537fa213d7f9f4d5158"))
    wire.sendall(bytes.fromhex("88820000000003e8"))
    said = b""
    while piece := wire.recv(4096):
        said += piece
head, _, frames = said.partition(b"\r\n\r\n")
print(head.split(b"\r\n")[0].decode(), b"s3pPLMBiTxaQ9kYGzzhZRbK+xOo=" in head, frames.hex())
END
cat > "$work/serve.wanted" << 'END'
Hello from a folder
200 1.1
Hello from a folder
200 2
from a
206 1.1
<p>Notes</p>
200 1.1
301 1.1
404 1.1
404 1.1
400 1.1
HTTP/1.1 101 Switching Protocols True 810548656c6c6f880203e8
END
asks() {
  local at=$1
  shift
  curl -sS --max-time 20 --path-as-is -w '%{http_code} %{http_version}\n' "$@" "$at"
}
for kind in guizo rust; do
  "$work/serve.$kind" "$work/site" 127.0.0.1:0 > "$out/serve.$kind.url" 2> "$out/serve.$kind.err" &
  server=$!
  for _ in $(seq 100); do
    [ ! -s "$out/serve.$kind.url" ] || break
    sleep 0.1
  done
  url=$(head -n 1 "$out/serve.$kind.url")
  port=${url%/}
  port=${port##*:}
  {
    asks "${url}hello.txt"
    asks "${url}hello.txt" --http2-prior-knowledge
    asks "${url}hello.txt" -r 6-11
    asks "${url}notes/"
    asks "${url}notes" -o /dev/null
    asks "${url}../outside.txt" -o /dev/null
    asks "${url}%2e%2e/outside.txt" -o /dev/null
    asks "${url}echo" -o /dev/null
    python3 "$work/echo.py" "$port"
  } > "$out/serve.$kind.out" 2>&1 || fail "serve_folder, $kind: a client of it failed"
  kill "$server" 2> /dev/null || fail "serve_folder, $kind: it ended by itself"
  wait "$server" 2> /dev/null || true
  diff "$work/serve.wanted" "$out/serve.$kind.out" >&2 || fail "serve_folder, $kind: a client got something else"
done

# ---- the script that judges the crates ------------------------------------------------------------------
mkdir -p "$work"/crates/{good,bad,broken}/src
cat > "$work/crates/good/src/lib.rs" << 'END'
#[test]
fn passes() {
    println!("FAILED good::passes: no");
}
#[test]
#[should_panic(expected = "wanted")]
fn panics() {
    panic!("this is wanted");
}
END
cat > "$work/crates/bad/src/lib.rs" << 'END'
#[test]
fn fails() {
    println!("ok bad::fails");
    assert_eq!(1 + 1, 3);
}
END
echo 'pub fn number() -> u32 { "no" }' > "$work/crates/broken/src/lib.rs"
printf '%s\n' good:good: > "$work/good.txt"
printf '%s\n' good:good: bad:bad:good broken:broken: > "$work/all.txt"
printf '%s\n' bad:bad::other.sh good:good:bad > "$work/elsewhere.txt"
printf '%s\n' broken:broken::other.sh good:good: > "$work/unbuilt.txt"
"$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/good.txt" "$out/good" > "$out/good.txt" 2>&1 ||
  fail "stack.sh refused a crate whose tests pass"
if "$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/all.txt" "$out/all" > "$out/all.txt" 2>&1; then
  fail "stack.sh took a crate with a test that fails, and one that does not build"
fi
for wanted in "with the compiler of Guizo, bad::fails: panicked" "with rustc, bad::fails fails" \
  "broken with guizo: library refused" "broken with rust: library refused"; do
  grep -qF "$wanted" "$out/all/problems.txt" || fail "stack.sh does not say: $wanted"
done
! grep -q good "$out/all/problems.txt" || fail "stack.sh complains of the crate whose tests pass"

# A crate that another script tests is built here, and its tests are not run.
"$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/elsewhere.txt" "$out/elsewhere" > "$out/elsewhere.txt" 2>&1 ||
  fail "stack.sh tested a crate that another script tests"
! grep -q '^bad' "$out/elsewhere/results.tsv" || fail "stack.sh counts the tests of a crate that another script tests"
if "$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/unbuilt.txt" "$out/unbuilt" > "$out/unbuilt.txt" 2>&1; then
  fail "stack.sh took a crate that does not build, because another script tests it"
fi

# ---- what the compiler lacks ----------------------------------------------------------------------------
for program in "$stack"/missing/*.rs; do
  name=$(basename "$program" .rs)
  rustc --edition 2024 "$program" -o "$work/$name.rust"
  "$work/$name.rust" 2> "$out/$name.rust.err" || fail "$name does not end well with rustc"
  says=$(sed -n 's/^\/\/ Guizo says: //p' "$program")
  ends=$(sed -n 's/^\/\/ Guizo ends with: //p' "$program")
  if [ -n "$says" ]; then
    if "$stack/build.sh" "$program" "$work/$name.guizo" > "$out/$name.guizo.err" 2>&1; then
      fail "the compiler takes $name now: take it out of guizo/stack/missing"
    elif ! grep -qF -- "$says" "$out/$name.guizo.err"; then
      fail "$name was refused, and not with: $says"
      cat "$out/$name.guizo.err" >&2
    fi
  else
    status=0
    "$stack/build.sh" "$program" "$work/$name.guizo" > "$out/$name.guizo.err" 2>&1 || fail "$name does not build"
    "$work/$name.guizo" >> "$out/$name.guizo.err" 2>&1 || status=$?
    [ "$status" = "${ends:?$name does not say how it ends}" ] || fail "$name ended with $status, and not with $ends"
  fi
  echo "missing/$name: $(grep -m1 '^error\|^panicked' "$out/$name.guizo.err" || true)"
done

[ "$failures" = 0 ] || { echo "$failures thing(s) went wrong" >&2; exit 1; }
echo "The examples, the script and the list of what is missing are as they say."
