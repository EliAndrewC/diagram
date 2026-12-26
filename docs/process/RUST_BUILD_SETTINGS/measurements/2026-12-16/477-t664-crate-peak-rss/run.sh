#!/usr/bin/env bash
# 477 T664: one config's test build, -j 1, every workspace rustc's peak RSS logged by wrap.sh
W=/tmp/claude-1000/-diagram--worktrees-b4/477-t664
cfg=$1
cd $W/rust
sed -i "0,/^\[profile.dev\]/{n;s/^opt-level = .*/opt-level = $cfg/}" Cargo.toml
grep -A1 '^\[profile.dev\]' Cargo.toml
export CARGO_TARGET_DIR=$W/target CARGO_TERM_COLOR=never RUSTC_WORKSPACE_WRAPPER=$W/wrap.sh T664_CFG=opt$cfg T664_LOG=$W/rss.tsv
s=$(date +%s); l0=$(cut -d' ' -f1 /proc/loadavg)
cargo +1.87.0 test --workspace --no-run -j 1 > $W/build-opt$cfg.log 2>&1; rc=$?
echo "opt$cfg rc=$rc wall=$(( $(date +%s) - s )) load $l0->$(cut -d' ' -f1 /proc/loadavg)" >> $W/runs.txt
