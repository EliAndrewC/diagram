#!/bin/bash
# the case the 159 minutes are made of: a warm tree takes a newer staging. Three hops of real commits; plain, the first tree there (miss), the second (hit)
W=/tmp/standalone-s158; R=$W-run.sh; S=$(ls $W-dl/bin23/*/sccache)
C=rust/gate/crates/claims,rust/gate/crates/plan,rust/guard/shared/check_rounds
B="RUSTC_WRAPPER=$S SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH"
i=0
for c in "$@"; do
  for t in a b; do git -C $W-$t checkout -q $c || exit 3; (cd $W-$t && scripts/gates/l7r-gate.sh rust --help >/dev/null 2>&1); done
  p="$R hop-plain$i b pb keep $C"; m="$R hop-miss$i a ca2 keep $C $B SCCACHE_BASEDIRS=$W-a"; h="$R hop-hit$i b cb keep $C $B SCCACHE_BASEDIRS=$W-b"
  if [ $((i % 2)) = 1 ]; then $p; $m; $h; else $m; $h; $p; fi
  i=$((i+1))
done
echo DONE7
