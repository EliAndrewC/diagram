#!/usr/bin/env bash
# 494 T41: 494 T16's run.sh over the guard crate and the three families it was split into: the same edits and flags, on a copy of the tree.
# usage: run.sh <W> <pass>   (W holds src/, wrap.sh; each workspace rustc's peak RSS and wall go to W/rss.tsv, each pass to W/runs.txt)
W=$1; pass=$2
cd "$W/src/rust" || exit 1
export PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=$W/target CARGO_TERM_COLOR=never RUSTC_WORKSPACE_WRAPPER=$W/wrap.sh T16_CFG=$pass T16_LOG=$W/rss.tsv
guards="-p l7r_guard -p l7r_guard_run_state -p l7r_guard_session -p l7r_guard_tree_rules"
# a REAL body edit: a new statement at the head of the first top-level function's body of the file named (451 T347's edit)
edit() { perl -0pi -e 'BEGIN{$n=time()} s/(\n(?:pub(?:\([a-z]+\))? )?fn [^;{]*\{\n)/$1    let _t16_probe = std::hint::black_box(${n}u64);\n/' "$1"; }
case $pass in
  warm)     set -- test $guards --no-run -j 3;;
  clean*)   rm -rf "$W"/target/debug/incremental/l7r_guard*; touch guard/src/lib.rs guard/{run_state,session,tree_rules}/src/lib.rs
            set -- test $guards --no-run -j 1;;
  rest*)    set -- test $guards --no-run -j 1;;   # a clean pass cut off by a call's time limit, finished with nothing wiped
  guardt*)  edit guard/run_state/src/guards/make_only_hooks.rs; set -- test $guards --no-run -j 1;;    # the edit T16 made, in its new home
  sessiont*) edit guard/session/src/guards/pool_idle_hooks.rs; set -- test $guards --no-run -j 1;;     # the family most commits touch
  *) exit 2;;
esac
s=$(date +%s.%N); l0=$(cut -d' ' -f1 /proc/loadavg)
cargo +1.87.0 "$@" > "$W/build-$pass.log" 2>&1; rc=$?
echo "$pass rc=$rc wall=$(echo "$(date +%s.%N) - $s" | bc | cut -c1-6) load $l0->$(cut -d' ' -f1 /proc/loadavg) start=$(date -u -d @${s%.*} +%H:%MZ)" >> "$W/runs.txt"
exit $rc
