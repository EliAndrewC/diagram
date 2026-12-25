#!/usr/bin/env bash
# 477 T661: the workspace's own opt-level 0 against 2 (dependencies kept at 2) over the lane, land and task crates' tests, on a
# git-archive copy of the tree's HEAD, each config its own source copy and fresh target. Follows 477 T655's bench.sh.
# usage: bench.sh <config: o0|o2> <steps...>
# steps: nr (clean test --no-run of the set, --timings), run4-<tag> (the set's tests at --test-threads=4),
#        ser-<tag> (the set's tests at --test-threads=1), sig (two signature edits of l7r_shared, each rebuilt warm, --timings)
set -u
W=/tmp/claude-1000/-diagram--worktrees-b6/477-t661
cfg=$1; shift
case $cfg in o0) opt=0 ;; o2) opt=2 ;; *) echo "config o0|o2" >&2; exit 2 ;; esac
src=$W/src-$cfg; tgt=$W/target-$cfg; out=$W/out/$cfg
mkdir -p "$out"
if [ ! -d "$src" ]; then
  cp -a "$W/base" "$src"
  # the trial's profile: the workspace's own crates at $opt, every dependency kept at 2 (a no-op at 2, kept so both read alike)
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
J=(-j ${JOBS:-3})
SET=(-p l7r_gate_lane -p l7r_gate_land -p l7r_gate_task)
log() { printf '%s\t%s\t%s\t%s\t%s\n' "$cfg" "$1" "$2" "$3" "$4" >> "$W/results.tsv"; }
step() {
  name=$1; shift
  l0=$(cut -d' ' -f1 /proc/loadavg); s=$(date +%s.%N)
  "$@" > "$out/$name.log" 2>&1 < /dev/null; rc=$?
  e=$(date +%s.%N); l1=$(cut -d' ' -f1 /proc/loadavg)
  log "$name" "$(echo "$e - $s" | bc)" "rc=$rc" "load $l0->$l1"
  for f in "$tgt"/cargo-timings/cargo-timing-2*.html; do [ -e "$f" ] && mv "$f" "$out/$name-timing.html"; done
  return $rc
}
export CARGO_TARGET_DIR=$tgt CARGO_TERM_COLOR=never GIT_CONFIG_PARAMETERS="'core.fsync=none'"
fresh_tmp() { export TMPDIR=$W/tmp-$cfg-$1; rm -rf "$TMPDIR"; mkdir -p "$TMPDIR"; }
for s in "$@"; do
  case $s in
    nr) step nr cargo +1.87.0 test "${SET[@]}" --no-run "${J[@]}" --timings ;;
    run4-*) fresh_tmp "$s"; step "$s" cargo +1.87.0 test "${SET[@]}" --no-fail-fast "${J[@]}" -- --test-threads=4 ;;
    ser-*) fresh_tmp "$s"; step "$s" cargo +1.87.0 test "${SET[@]}" --no-fail-fast "${J[@]}" -- --test-threads=1 ;;
    sig)
      # an exported item added: l7r_shared's interface changes, so every crate built on it is rebuilt
      printf '\n// 477 T661 trial edit\npub fn t661_probe() -> u32 {\n    1\n}\n' >> guard/shared/src/lib.rs
      step sig-add cargo +1.87.0 test "${SET[@]}" --no-run "${J[@]}" --timings
      # the item's signature changed
      sed -i 's/pub fn t661_probe() -> u32 {/pub fn t661_probe() -> u64 {/' guard/shared/src/lib.rs
      step sig-change cargo +1.87.0 test "${SET[@]}" --no-run "${J[@]}" --timings ;;
  esac
done
