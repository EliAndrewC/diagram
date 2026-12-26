#!/bin/bash
W=/tmp/standalone-s158; R=$W-run.sh; S=$(ls $W-dl/bin23/*/sccache)
C=rust/guard/shared/check_rounds,rust/guard/shared/lane_facts; LF=rust/guard/shared/lane_facts
B0="RUSTC_WRAPPER=$S SCCACHE_ALLOW_INCREMENTAL=cache"; V="SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH"
# 1. a builder's own edit, over a target last filled by hits (cb) and over a plain one (pb): twice, the second with its incremental directory warm
O=rust/guard/shared/check_rounds/src/lib.rs
for i in 1 2; do
  printf '\npub fn s158_own_%s() -> usize { %s }\n' $i $i >> $W-b/$O
  $R own-plain$i b pb keep rust/guard/shared/check_rounds
  $R own-wrap$i b cb keep rust/guard/shared/check_rounds $B0 $V SCCACHE_BASEDIRS=$W-b
done
git -C $W-b checkout -q $O
# 2. soundness: a library with its tree's path compiled in, and a dependent's test that asks for its own tree
for t in a b; do
  printf '\npub fn s158_dir() -> &%sstatic str { env!("CARGO_MANIFEST_DIR") }\n' "'" >> $W-$t/rust/guard/shared/base/src/lib.rs
  printf '\n#[cfg(test)]\nmod s158 {\n    #[test]\n    fn s158_own_tree() {\n        assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent() == std::path::Path::new(l7r_base::s158_dir()).parent());\n    }\n}\n' >> $W-$t/$LF/src/lib.rs
done
$R sound-a a ca2 keep $LF $B0 $V SCCACHE_BASEDIRS=$W-a
$R sound-verbatim-b b cb keep $LF $B0 $V SCCACHE_BASEDIRS=$W-b
printf '\n// moved\n' | tee -a $W-a/rust/guard/shared/base/src/lib.rs >> $W-b/rust/guard/shared/base/src/lib.rs
$R sound-a2 a ca2 keep $LF $B0 SCCACHE_BASEDIRS=$W-a
$R sound-noverbatim-b b cb keep $LF $B0 SCCACHE_BASEDIRS=$W-b
for t in a b; do git -C $W-$t checkout -q rust; done
# 3. why 0.13.0 missed: its own server and cache, the target directory's path and the tree's changed one at a time
cat $R | sed "s#$W-dl/bin23/sccache-v0.23.0#$W-dl/bin13/sccache-v0.13.0#; s#\$W-dl/bin23/sccache-v0.23.0#\$W-dl/bin13/sccache-v0.13.0#; s#s158-dl/bin23#s158-dl/bin13#; s#W-cache#W-cache13#; s#W-sock#W-sock13#" > $W-run13.sh; chmod +x $W-run13.sh
S13=$(ls $W-dl/bin13/*/sccache); (cd /tmp; SCCACHE_DIR=$W-cache13 SCCACHE_SERVER_UDS=$W-sock13 SCCACHE_IDLE_TIMEOUT=0 $S13 --start-server)
for x in "13-prime a o1" "13-newdir a o2" "13-samedir a o1" "13-samedir-b b o1"; do set -- $x; $W-run13.sh $1 $2 $3 cold $C RUSTC_WRAPPER=$S13; done
SCCACHE_SERVER_UDS=$W-sock13 $S13 --stop-server >/dev/null
echo DONE4
