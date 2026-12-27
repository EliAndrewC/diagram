#!/bin/bash
# One chain, two trees, a cache of the trial's own: does a library a task compiled past the cache make the crates built on it miss?
B=/diagram/.git/l7r-tmp-kept/builders/standalone-s2118; X=~/.cache/l7r-sccache/0.23.0/sccache; C=$B-cache
SRC=~/.cache/l7r-cargo-target/b13
export SCCACHE_SERVER_UDS=/tmp/standalone-s2118-sock SCCACHE_DIR=$C SCCACHE_ERROR_LOG=/tmp/standalone-s2118-server.log SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_IDLE_TIMEOUT=1800 SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR SCCACHE_CLIENT_SIDE=1
export SCCACHE_BASEDIRS=$B-p:$B-p-t:$B-q:$B-q-t
OS=rust/guard/shared/os/src/log.rs TW=rust/guard/shared/tree_walk/src/tree.rs
for t in p q; do mkdir -p $B-$t-t/cache-compiler; cp $SRC/cache-compiler/rustc $B-$t-t/cache-compiler/
 sed "s#/diagram/.worktrees/b13#$B-$t#g; s#$SRC#$B-$t-t#g" $SRC/one-path.sh > $B-$t-t/one-path.sh; chmod +x $B-$t-t/one-path.sh; done
$X --stop-server >/dev/null 2>&1; $X --start-server >/dev/null 2>&1
keys() { find $C -type f | grep -E "/[0-9a-f]{40,}$" | xargs -n1 basename | sort; }
build() {
 keys > /tmp/standalone-s2118-k0 # tree label own-crates
 local t=$1 l=$2 own=$3 s0 s1; s0=$(date +%s.%N); $X --zero-stats >/dev/null
 (cd $B-$t && nice env CARGO_TARGET_DIR=$B-$t-t RUSTC_WRAPPER=$B-$t-t/one-path.sh L7R_COMPILE_CACHE=$X L7R_OWN_CRATES="$own" CARGO_LOG=cargo::core::compiler::fingerprint=info cargo test --no-run --quiet --manifest-path rust/guard/shared/check_rounds/Cargo.toml --lib -j 6 2>/tmp/standalone-s2118-err)
 s1=$(date +%s.%N)
 echo "== $l: exit $? $(echo "$s1-$s0"|bc) s; $($X --show-stats | grep -E '^Cache (hits|misses) +[0-9]' | tr -s ' ' | tr '\n' ' ')"
 grep -oE 'dirty: .*' /tmp/standalone-s2118-err | cut -c1-110 | sort | uniq -c | sort -rn | head -4
 keys | comm -13 /tmp/standalone-s2118-k0 - | cut -c1-16 | sed "s/^/   new key /"
 for c in text os tree_walk records base check_rounds; do for f in $B-$t-t/debug/deps/libl7r_$c-*.rmeta; do [ -e $f ] && echo "   $(basename $f) $(sha256sum $f | cut -c1-12)"; done; done; }

edit() { for t in p q; do echo "// S2118 trial $2
pub fn s2118_more$2(x: u32) -> u32 { x + $2 }" >> $B-$t/$1; sleep 1; done; }
RE=rust/guard/shared/records/src/lib.rs
edit $OS 2
build p "p os text 2, through the cache" ""
build q "q os text 2, its own" "l7r_os l7r_records l7r_base l7r_check_rounds l7r_lane"
edit $RE 3
build p "p records text 1" ""
build q "q NEXT task, owning nothing, records text 1" ""
rm -f $B-q-t/debug/deps/libl7r_os-3ac4f661bc27264f.r{lib,meta}
build q "q, its own l7r_os given up" ""
$X --stop-server >/dev/null
