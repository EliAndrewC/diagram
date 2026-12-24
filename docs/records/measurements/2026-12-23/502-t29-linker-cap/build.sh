#!/bin/bash
# build.sh <label> <cap> <crates...>: cargo test --no-run on the machine's tokens, as every build
W=/tmp/502-t29-m label=$1 cap=$2; shift 2
. /diagram/.worktrees/b3/scripts/hooks/lib/build-slot.sh || exit 2
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
mkdir -p $W/locks
export T29_CAP=$cap T29_LOCKS=$W/locks T29_LOG=$W/links-$label.txt PATH=$W/shim:$PATH CARGO_TARGET_DIR=$W/target
args=(); for c; do args+=(-p "$c"); done
s=$EPOCHREALTIME; cd $W/src && "$cargo" test --no-run --manifest-path rust/Cargo.toml "${args[@]}" > $W/build-$label.log 2>&1; rc=$?
awk -v l=$label -v c=$cap -v s=$s -v e=$EPOCHREALTIME -v r=$rc 'BEGIN{printf "%s cap=%s rc=%s wall=%.1f\n",l,c,r,e-s}' >> $W/runs.txt
