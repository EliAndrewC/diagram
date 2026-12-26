#!/usr/bin/env bash
# n.sh <opt>...: own crate from nothing with rustc's passes, a used function's body edit twice, a test edit, the suite twice
set -uo pipefail
K=/diagram/.git/l7r-tmp-kept/builders/standalone-s1594-w; W=$K/src; T=/diagram/.worktrees/b15
P=l7r_guard_command_rules; D=rust/guard/command_rules
. $T/scripts/hooks/lib/build-slot.sh
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo $cargo
cd $W || exit 1
export CARGO_TARGET_DIR=$K/target
TIMEFORMAT='  wall %R user %U sys %S'
f=$D/src/guards/make_only_hooks/wrapped.rs; t=$D/src/guards/make_only_hooks/tests.rs
for o in "$@"; do
git -C $W checkout -q -- rust
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s1594 measure" "" "$T" s1594-measure build
b(){ RUSTC_BOOTSTRAP=1 $cargo rustc --quiet --profile test --lib --manifest-path $D/Cargo.toml --config "profile.dev.package.$P.opt-level=$o" -- -Awarnings -Ztime-passes 2>/tmp/standalone-s1594-err; }
edit(){ sed -i "0,/^pub fn wrapped([^{]*{/s//&\n    std::hint::black_box($RANDOM);/" $f; git -C $W diff --stat | tail -1; }
b
echo "== o$o load $(cut -d' ' -f1-3 /proc/loadavg)"
rm -rf $K/target/debug/incremental/$P-*; edit
echo "from nothing"; time b; grep -a 'time:' /tmp/standalone-s1594-err > /tmp/standalone-s1594-passes-o$o.txt
for r in 1 2 3; do edit; echo "body edit"; time b; done
echo "#[test] fn zq$RANDOM() { assert_eq!(1 + 1, 2); }" >> $t; echo "test added"; time b
build_slot_drop
x=$(ls -t $K/target/debug/deps/$P-* | grep -v '\.' | head -1); ls -la $x | cut -c20-60
mkdir -p $K/tmp; cd $D
for r in 1 2; do echo suite; time env TMPDIR=$K/tmp CARGO_MANIFEST_DIR=$PWD $x --test-threads=4 2>&1 | grep -a 'test result\|FAILED\|failed' | head -5; done
cd $W
done
echo DONE load "$(cut -d' ' -f1-3 /proc/loadavg)"
