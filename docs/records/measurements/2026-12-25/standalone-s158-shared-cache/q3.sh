#!/bin/bash
# the builders' own case: third-party crates built, the shared crate changed. a = the tree that builds a content first, b = the next tree with it.
R=/tmp/standalone-s158-run.sh; S=$(ls /tmp/standalone-s158-dl/bin23/*/sccache); W=/tmp/standalone-s158
C=rust/guard/shared/check_rounds,rust/guard/shared/lane_facts
B="RUSTC_WRAPPER=$S SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH SCCACHE_ALLOW_INCREMENTAL=cache"
b() { echo "$B SCCACHE_BASEDIRS=$W-$1"; }
F=rust/guard/shared/base/src/lib.rs
edit() { for t in a b; do git -C $W-$t checkout -q $F; printf '\n// a probe\npub fn s158_probe_%s() -> usize { %s }\n' $1 $1 >> $W-$t/$F; done; }
for i in 1 2 3; do
  edit $i
  $R plain-edit$i b pb keep $C            # what a builder pays today
  $R miss-edit$i a ca2 keep $C $(b a)     # first tree with this content, wrapper on: the cost of a miss
  $R hit-edit$i b cb keep $C $(b b)       # second tree with it: hits
done
for t in a b; do git -C $W-$t checkout -q $F; done
echo DONE3
