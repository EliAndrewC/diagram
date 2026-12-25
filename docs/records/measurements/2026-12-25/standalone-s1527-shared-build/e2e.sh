cd /diagram/.worktrees/b5; export CARGO_TARGET_DIR=$HOME/.cache/l7r-cargo-target/b5/s1527-scratch L7R_GATE_OWN_BUILD=1 L7R_RUST_FRESH=1
rm -rf $CARGO_TARGET_DIR
/usr/bin/env time -f 'wall %e cpu %U+%S' scripts/gates/l7r-gate.sh rust test --crate rust/gate/crates/downloads --crate rust/gate/crates/comments --crate rust/gate/crates/rustc_base
echo rc=$?; cat $CARGO_TARGET_DIR/shared-build.json; echo; grep -h '"shared-build"' /diagram/.git/l7r-events/*.jsonl | tail -1
