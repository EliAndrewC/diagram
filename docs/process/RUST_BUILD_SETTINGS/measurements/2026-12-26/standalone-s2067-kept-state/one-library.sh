#!/bin/bash
# One library compiled again and again from the same text: how many different .rmeta. Run: lane.sh <checkout> <scratch, with the one-path.sh wrapper in it> <crate> <times>
K=$1 D=$2 C=$3 N=$4; export RUSTC_WRAPPER=$D/one-path.sh CARGO_TARGET_DIR=$D/warm
cd "$K/rust" || exit 1; P=$D/warm/debug
b() { cargo build --offline --quiet --lib --examples -p "$C"; sha256sum $P/deps/lib$C-*.rmeta | cut -c1-10; }
for inc in 1 0; do
  export CARGO_INCREMENTAL=$inc
  b > /dev/null
  s=; for i in $(seq "$N"); do rm -rf $P/.fingerprint/$C-* $P/incremental/$C-*; s="$s $(b)"; done
  echo "incremental=$inc, from nothing:$s"
  s=; for i in $(seq "$N"); do rm -rf $P/.fingerprint/$C-*; s="$s $(b)"; done
  echo "incremental=$inc, its state kept:$s"
done
