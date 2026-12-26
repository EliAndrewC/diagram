#!/bin/bash
# soundness: a library with its tree's path compiled in, and a dependent's test that asks for its own tree (cargo runs a test in its crate's directory)
W=/tmp/standalone-s158; R=$W-run.sh; S=$(ls $W-dl/bin23/*/sccache); LF=rust/guard/shared/lane_facts; BS=rust/guard/shared/base/src/lib.rs
B0="RUSTC_WRAPPER=$S SCCACHE_ALLOW_INCREMENTAL=cache"; V="SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH"
for t in a b; do
  git -C $W-$t checkout -q rust
  printf '\npub fn s158_dir() -> &%sstatic str {\n    env!("CARGO_MANIFEST_DIR")\n}\n' "'" >> $W-$t/$BS
  printf '\n#[cfg(test)]\nmod s158 {\n    #[test]\n    fn s158_own_tree() {\n        assert_eq!(std::env::current_dir().unwrap().parent(), std::path::Path::new(l7r_base::s158_dir()).parent());\n    }\n}\n' >> $W-$t/$LF/src/lib.rs
done
$R sound6-a a ca2 keep $LF $B0 $V SCCACHE_BASEDIRS=$W-a
$R sound6-verbatim-b b cb keep $LF $B0 $V SCCACHE_BASEDIRS=$W-b
printf '\npub fn s158_moved() {}\n' | tee -a $W-a/$BS >> $W-b/$BS
$R sound6-a2 a ca2 keep $LF $B0 SCCACHE_BASEDIRS=$W-a
$R sound6-noverbatim-b b cb keep $LF $B0 SCCACHE_BASEDIRS=$W-b
for t in a b; do git -C $W-$t checkout -q rust; done
echo DONE6
