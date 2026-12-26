#!/bin/bash
# two-trees.sh <none|remap> - two exports of one commit at two paths (<W>-a, <W>-b), each with a target of its own: built cold, their libraries
# compared, then a shared leaf crate edited alike in both and built through sccache in a, then in b
W=/tmp/standalone-s1572; S=$HOME/.cache/l7r-sccache/0.23.0/sccache; form=$1
export SCCACHE_DIR=$W-cache-$form SCCACHE_SERVER_UDS=$W-sock-$form
rm -rf $W-cache-$form $W-tgt-$form-*
P=(-p l7r_gate_plan)
[ $form = remap ] && export S1572_REMAP=1
cat > $W-wrap.sh <<'X'
#!/bin/sh
if [ -n "$S1572_REMAP" ]; then exec $S1572_SC "$@" "--remap-path-prefix=$S1572_ROOT=." "--remap-path-prefix=$CARGO_TARGET_DIR=./target"; else exec $S1572_SC "$@"; fi
X
chmod +x $W-wrap.sh
b() { # tree, sc or no, label
  cd $W-$1 || exit 2
  local sc=; [ "$2" = sc ] && sc=$S
  local log=$W-out-$form-$3.txt
  env S1572_ROOT=$W-$1 S1572_SC=$sc RUSTC_WRAPPER=$W-wrap.sh CARGO_TARGET_DIR=$W-tgt-$form-$1 \
   SCCACHE_CLIENT_SIDE=1 SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_BASEDIRS=$W-$1:$W-tgt-$form-$1 SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR \
   nice cargo test --no-run -j4 --manifest-path rust/Cargo.toml "${P[@]}" >$log 2>&1
  echo "$form $3 rc=$? compiled=$(grep -c Compiling $log) $(grep Finished $log)"
}
for t in a b; do cp $W-base-orig $W-$t/rust/guard/shared/base/src/lib.rs; done
b a no a-cold; b b no b-cold
n=0; d=0; for f in $W-tgt-$form-a/debug/deps/*.r{meta,lib}; do g=$W-tgt-$form-b/debug/deps/${f##*/}; n=$((n+1)); cmp -s $f $g || { d=$((d+1)); echo "  differs: ${f##*/}"; }; done; echo "$form libs: $n, differ $d"
for t in a b; do printf '\npub fn s1572_one() -> usize { 1 }\n' >> $W-$t/rust/guard/shared/base/src/lib.rs; done
for t in a b; do $S --stop-server >/dev/null 2>&1; $S --start-server >/dev/null 2>&1; b $t sc $t-moved; $S --show-stats | grep -E 'Cache (hits|misses) +[0-9]|Non-cach'; done
$S --stop-server >/dev/null 2>&1
b b no b-again
echo DONE
