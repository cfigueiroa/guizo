#!/usr/bin/env bash
# Takes the answers of a copy away, so that the compiler prints each goal that is open. Usage: bare.sh COPY
find "$1/proofs" -name '*.antt' ! -name Lib.antt ! -name Invariants.antt -delete
sed -i '/^pub mod /d' "$1/proofs/Lib.antt"
