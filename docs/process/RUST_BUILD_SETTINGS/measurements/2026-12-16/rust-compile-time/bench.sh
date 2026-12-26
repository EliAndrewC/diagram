#!/usr/bin/env bash
# 477 T655: Rust compile-time trials on a git-archive copy of the tree's HEAD, each config its own source copy and fresh target.
# usage: bench.sh <config> <toolchain: 1.87.0|stable> <ws-opt: 0|1|2> <steps...>
# steps: build-all (cargo build --workspace), nr-all (test --no-run, whole workspace), nr-proc (test --no-run, map crates
#        phases and mode_a excluded), inc (two incremental test --no-run rebuilds of the proc set), run-proc (the proc set's tests
#        run), clippy-proc (clippy --all-targets over the proc set, its warnings counted)
set -u
W=/tmp/claude-1000/-diagram--worktrees-b2/477-t655
cfg=$1; tc=$2; opt=$3; shift 3
src=$W/src-$cfg; tgt=$W/target-$cfg; out=$W/out/$cfg
mkdir -p "$out"
if [ ! -d "$src" ]; then
  cp -a "$W/base" "$src"
  # the trial's profile: the workspace's own crates at $opt, every dependency kept at 2
  python3 - "$src/rust/Cargo.toml" "$opt" <<'EOF' || exit 1
import sys, re
p, opt = sys.argv[1], sys.argv[2]
t = open(p).read()
t2 = re.sub(r'(\[profile\.dev\]\n)opt-level = 2\n', r'\1opt-level = ' + opt + '\n', t, count=1)
assert t2 != t or opt == '2'
t2 += '\n[profile.dev.package."*"]\nopt-level = 2\n'
open(p, 'w').write(t2)
EOF
fi
cd "$src/rust" || exit 1
EXCL=(--exclude l7r_phases --exclude l7r_mode_a)
J=(-j ${JOBS:-2})
SET=(-p l7r_shared -p l7r_guard -p l7r_gate_reviews)
log() { printf '%s\t%s\t%s\t%s\t%s\n' "$cfg" "$1" "$2" "$3" "$4" >> "$W/results.tsv"; }
step() {
  name=$1; shift
  l0=$(cut -d' ' -f1 /proc/loadavg); s=$(date +%s.%N)
  "$@" > "$out/$name.log" 2>&1; rc=$?
  e=$(date +%s.%N); l1=$(cut -d' ' -f1 /proc/loadavg)
  log "$name" "$(echo "$e - $s" | bc)" "rc=$rc" "load $l0->$l1"
  [ -d target-timings ] && true
  for f in "$tgt"/cargo-timings/cargo-timing-2*.html; do [ -e "$f" ] && mv "$f" "$out/$name-timing.html"; done
  return $rc
}
export CARGO_TARGET_DIR=$tgt CARGO_TERM_COLOR=never
for s in "$@"; do
  case $s in
    build-all) step build-all cargo "+$tc" build --workspace "${J[@]}" --timings ;;
    nr-all) step nr-all cargo "+$tc" test --workspace --no-run "${J[@]}" --timings ;;
    nr-proc) step nr-proc cargo "+$tc" test --workspace "${EXCL[@]}" --no-run "${J[@]}" --timings ;;
    inc)
      echo "// 477 T655 trial edit" >> gate/crates/lane/src/lib.rs
      step inc-leaf-lane cargo "+$tc" test --workspace "${EXCL[@]}" --no-run "${J[@]}" --timings
      echo "// 477 T655 trial edit" >> guard/shared/src/lib.rs
      step inc-low-shared cargo "+$tc" test --workspace "${EXCL[@]}" --no-run "${J[@]}" --timings ;;
    run-proc) step run-proc cargo "+$tc" test --workspace "${EXCL[@]}" --no-fail-fast "${J[@]}" ;;
    nr-set) step nr-set cargo "+$tc" test "${SET[@]}" --no-run "${J[@]}" --timings ;;
    inc-set)
      echo "// 477 T655 trial edit" >> guard/src/lib.rs
      step inc-leaf-guard cargo "+$tc" test "${SET[@]}" --no-run "${J[@]}" --timings
      echo "// 477 T655 trial edit" >> guard/shared/src/lib.rs
      step inc-low-shared cargo "+$tc" test "${SET[@]}" --no-run "${J[@]}" --timings ;;
    run-set*) step "$s" cargo "+$tc" test "${SET[@]}" --no-fail-fast "${J[@]}" -- --test-threads=4 ;;
    clippy-set) step clippy-set cargo "+$tc" clippy "${SET[@]}" --all-targets "${J[@]}" -- --cap-lints warn ;;
    clippy-proc) step clippy-proc cargo "+$tc" clippy --workspace "${EXCL[@]}" --all-targets "${J[@]}" -- --cap-lints warn ;;
  esac
done
