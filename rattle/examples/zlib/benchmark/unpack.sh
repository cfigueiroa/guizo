#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Guizo project: see guizo/registry/policy/zlib-unpack.toml.

# Checks each download, installs the tools in tools, and unpacks the rest in sources.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
sources() { grep https:// "$here/sources.txt"; }

sources | grep -v ^files: | while read -r hash name url; do
  echo "$hash  downloads/${url##*/}"
done | sha256sum --check --quiet

rm -rf tools sources
mkdir sources
tar -xjf $(sources | sed -n 's|.* micromamba .*/|downloads/|p') -C sources bin/micromamba
{ echo @EXPLICIT; sources | sed -n "s|.* conda .*/|file://$PWD/downloads/|p"; } > sources/packages.txt
HOME=$PWD/sources sources/bin/micromamba create --no-rc --no-env --offline --yes --quiet \
  --root-prefix "$PWD/sources/packages" --prefix "$PWD/tools" --file sources/packages.txt

sources | grep -v '\.conda$' | while read -r hash name url; do
  file=downloads/${url##*/} folder=sources/$name
  mkdir -p "$folder"
  case $file in
    */LLVM-*) bsdtar -xof "$file" -C tools --strip-components 1 \
      '*'/bin/{clang,clang-23,lld,ld.lld,llvm-profdata} '*'/lib/clang ;;
    *.deb) bsdtar -xOf "$file" 'data.tar.*' | bsdtar -xof - -C "$folder" ;;
    *.crate | *.tar.* | *.tgz | *.whl | *.zip) bsdtar -xof "$file" -C "$folder" ;;
    *) cp "$file" "$folder" ;;
  esac
  [[ $hash == files:* ]] || continue
  # The hash is of the one folder inside, if nothing else was unpacked, and else of everything, so
  # that nothing here is unchecked. A link may only name a file that is hashed too.
  inside=$(find "$folder" -mindepth 1 -maxdepth 1)
  [ -d "$inside" ] && [ ! -L "$inside" ] || inside=$folder
  root=$(realpath "$inside")
  [ -z "$(find "$inside" ! -type f ! -type d ! -type l -print -quit)" ] || { echo "$file has a special file" >&2; exit 1; }
  while IFS= read -r -d '' link; do
    target=$(realpath -e "$link") && [[ -f $target && $target == "$root"/* ]] ||
      { echo "$file has a link out of its files" >&2; exit 1; }
  done < <(find "$inside" -type l -print0)
  files=$(cd "$inside"; find ! -type d -exec sha256sum {} + | LC_ALL=C sort | sha256sum)
  [ "files:$files" = "$hash  -" ] || { echo "$file has the wrong files" >&2; exit 1; }
done

ln -s "$PWD"/sources/{bun/package/bin/bun,lean/*/bin/{lake,lean},rustc/*/rustc/bin/rustc} tools/bin
# Clang takes GCC's headers and libraries, not the machine's.
echo --sysroot="$PWD/tools/x86_64-conda-linux-gnu/sysroot" --gcc-install-dir=$(echo "$PWD"/tools/lib/gcc/*/*) \
  -fuse-ld=lld -Qunused-arguments > tools/bin/clang.cfg
(cd sources/nasm/* && ./configure --quiet CC=gcc && make --silent --jobs 8 nasm)
install sources/nasm/*/nasm tools/bin
