#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# unpack.test.sh: unpack.sh takes an archive with the pinned files, and no archive that has more.
# Needs bsdtar and gcc. The tools that unpack.sh sets up first are stand-ins.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$here/unpack.sh" "$work"
cd "$work"
mkdir -p downloads stub/bin stub/nasm-1 codec/codec-1/src
printf '#!/bin/sh\nmkdir -p tools/bin tools/lib/gcc/a/b "$HOME"/bun/package/bin\n' > stub/bin/micromamba
printf '#!/bin/sh\n' > stub/nasm-1/configure
printf 'nasm:\n\ttouch nasm\n' > stub/nasm-1/Makefile
chmod +x stub/bin/micromamba stub/nasm-1/configure
tar -cjf downloads/micromamba-1.tar.bz2 -C stub bin
tar -czf downloads/nasm-1.tar.gz -C stub nasm-1
echo one > codec/codec-1/src/a.c
ln -s a.c codec/codec-1/src/b.c
pinned=$(cd codec/codec-1; find ! -type d -exec sha256sum {} + | LC_ALL=C sort | sha256sum)
{
  echo "$(sha256sum < downloads/micromamba-1.tar.bz2 | cut -d ' ' -f 1) micromamba https://x/micromamba-1.tar.bz2"
  echo "$(sha256sum < downloads/nasm-1.tar.gz | cut -d ' ' -f 1) nasm https://x/nasm-1.tar.gz"
  echo "files:${pinned%% *} codec https://x/codec.tar.gz"
} > sources.txt

failed=0
# expect yes|no NAME: whether unpack.sh takes the folder codec, packed.
expect() {
  rm -f downloads/codec.tar.gz
  tar -czf downloads/codec.tar.gz -C codec .
  local took=no
  timeout 20 ./unpack.sh > log 2>&1 && took=yes || { [ $? != 124 ] || took="no, it hung"; }
  if [ $took = "$1" ]; then echo "ok   $2"; else echo "FAIL $2: taken: $took"; cat log; failed=1; fi
  cp -a good/. codec 2> /dev/null || :
}

mkdir good && cp -a codec/. good
# again: a clean copy of the pinned files
again() { rm -rf codec && cp -a good codec; }

expect yes "the pinned files"
again; echo 'run me' > codec/PreLoad.cmake; expect no "a file beside the folder"
again; mkdir codec/.hidden && echo x > codec/.hidden/x.c; expect no "a hidden folder beside the folder"
again; mkdir codec/other; expect no "an empty folder beside the folder"
again; echo two > codec/codec-1/src/a.c; expect no "a changed file"
again; ln -sfn /dev/zero codec/codec-1/src/b.c; expect no "a link to an endless device"
again; ln -sfn /etc/hostname codec/codec-1/src/b.c; expect no "a link out of the files"
again; mkfifo codec/codec-1/pipe; expect no "a named pipe"
exit $failed
