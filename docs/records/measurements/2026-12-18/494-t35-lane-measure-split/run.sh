#!/usr/bin/env bash
# 494 T35: compile figures of the lane's and measure's crates, 494 T16's method (its run.sh, wrap.sh) on a git archive copy.
# usage: run.sh <W> <pass> <cargo words...>; EDIT=<file under rust/> makes a real body edit first; FRESH="<crate dir name> ..." drops their incremental state
W=$1; pass=$2; shift 2
cd "$W/src/rust" || exit 1
export PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=$W/target CARGO_TERM_COLOR=never RUSTC_WORKSPACE_WRAPPER=$W/wrap.sh T16_CFG=$pass T16_LOG=$W/rss.tsv
[ -n "$EDIT" ] && perl -0pi -e 'BEGIN{$n=time()} s/(\n(?:pub(?:\([a-z]+\))? )?fn [^;{]*\{\n)/$1    let _t35_probe = std::hint::black_box(${n}u64);\n/' "$EDIT"
for c in $FRESH; do rm -rf "$W"/target/debug/incremental/l7r_gate_"$c"-*; touch "gate/crates/$c/src/lib.rs"; done
s=$(date +%s.%N); l0=$(cut -d' ' -f1 /proc/loadavg)
cargo +1.87.0 "$@" > "$W/build-$pass.log" 2>&1; rc=$?
echo "$pass rc=$rc wall=$(echo "$(date +%s.%N) - $s" | bc | cut -c1-6) load $l0->$(cut -d' ' -f1 /proc/loadavg) start=$(date -u -d @${s%.*} +%H:%MZ)" >> "$W/runs.txt"
exit $rc
