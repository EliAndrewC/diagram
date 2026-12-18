#!/usr/bin/env bash
# 494 T16: the compile figures of l7r_shared and l7r_guard before any split, at the tree's own profile, on a git archive copy.
# usage: run.sh <W> <pass>   (W holds src/, wrap.sh; each workspace rustc's peak RSS and wall go to W/rss.tsv, each pass to W/runs.txt)
W=$1; pass=$2
cd "$W/src/rust" || exit 1
export PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=$W/target CARGO_TERM_COLOR=never RUSTC_WORKSPACE_WRAPPER=$W/wrap.sh T16_CFG=$pass T16_LOG=$W/rss.tsv
ws="--workspace --exclude l7r_mode_a --exclude l7r_phases"   # the map crates: map-work is off
# a REAL body edit: a new statement at the head of the first top-level function's body of the file named (451 T347's edit)
edit() { perl -0pi -e 'BEGIN{$n=time()} s/(\n(?:pub(?:\([a-z]+\))? )?fn [^;{]*\{\n)/$1    let _t16_probe = std::hint::black_box(${n}u64);\n/' "$1"; }
case $pass in
  warm)      set -- build $ws -j 3 --timings;;
  clean*)    rm -rf "$W"/target/debug/incremental/l7r_shared-* "$W"/target/debug/incremental/l7r_guard-*; touch guard/shared/src/lib.rs guard/src/lib.rs
             set -- test -p l7r_shared -p l7r_guard --no-run -j 1;;
  settle*)   set -- build $ws -j 3;;
  sharedws*) edit guard/shared/src/builder_queue.rs; set -- build $ws -j 3;;
  sharedt*)  edit guard/shared/src/builder_queue.rs; set -- test -p l7r_shared --no-run -j 1;;
  guardt*)   edit guard/src/guards/make_only_hooks.rs; set -- test -p l7r_guard --no-run -j 1;;
  *) exit 2;;
esac
s=$(date +%s.%N); l0=$(cut -d' ' -f1 /proc/loadavg)
cargo +1.87.0 "$@" > "$W/build-$pass.log" 2>&1; rc=$?
echo "$pass rc=$rc wall=$(echo "$(date +%s.%N) - $s" | bc | cut -c1-6) load $l0->$(cut -d' ' -f1 /proc/loadavg) start=$(date -u -d @${s%.*} +%H:%MZ)" >> "$W/runs.txt"
exit $rc
