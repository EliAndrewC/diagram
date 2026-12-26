#!/bin/bash
# wider: the gate's claims and plan over a base edit, five alternating rounds; then whether switching the wrapper off and on recompiles anything
W=/tmp/standalone-s158; R=$W-run.sh; S=$(ls $W-dl/bin23/*/sccache)
C=rust/gate/crates/claims,rust/gate/crates/plan; F=rust/guard/shared/base/src/lib.rs
B="RUSTC_WRAPPER=$S SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH"
rm -rf ~/.cache/l7r-cargo-target/standalone-s158-{o1,o2,cb2,pa}
$R w-prime-plain b pb keep $C; $R w-prime-a a ca2 keep $C $B SCCACHE_BASEDIRS=$W-a; $R w-prime-b b cb keep $C $B SCCACHE_BASEDIRS=$W-b
for i in 1 2 3 4 5; do
  for t in a b; do git -C $W-$t checkout -q $F; printf '\npub fn s158_wide_%s() -> usize { %s }\n' $i $i >> $W-$t/$F; done
  p="$R w-plain$i b pb keep $C"; m="$R w-miss$i a ca2 keep $C $B SCCACHE_BASEDIRS=$W-a"; h="$R w-hit$i b cb keep $C $B SCCACHE_BASEDIRS=$W-b"
  if [ $((i % 2)) = 1 ]; then $p; $m; $h; else $m; $h; $p; fi
done
$R switch-off b cb keep $C
$R switch-on b cb keep $C $B SCCACHE_BASEDIRS=$W-b
for t in a b; do git -C $W-$t checkout -q rust; done
du -sh $W-cache; du -sh ~/.cache/l7r-cargo-target/standalone-s158-*
echo DONE5
exec /tmp/standalone-s158-q6.sh
