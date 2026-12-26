#!/usr/bin/env bash
# 477 T735: l7r_shared's, l7r_guard's and l7r_gate_checks' tests and builds at the workspace's opt-level 0, 1 and 2 and at HEAD's
# profile (workspace 0, l7r_guard and the map crates 2), on a git-archive copy of the tree's HEAD, each config its own source copy and
# fresh target, every dependency kept at 2. Follows 477 T661's bench.sh (docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-opt-level-0/).
# usage: bench.sh <config: o0|o1|o2|head|s2> <steps...> (s2: HEAD's profile with l7r_shared kept at 2 by its own package entry, the lever priced)
# steps: nr (clean test --no-run of the three together, --timings), warm (each crate's test --no-run on its own: `-p` of one crate
#        resolves features apart from the three together, so l7r_gate_checks alone rebuilt 15 crates after nr; cargo keeps both),
#        run-<tag> (each crate's tests, warm, default threads), ser-<tag> (each crate's tests, warm, --test-threads=1),
#        edit-<tag> (a private fn appended to l7r_shared's lib.rs, then each crate's test --no-run on its own, warm; then one appended to
#        l7r_guard's and to l7r_gate_checks', each its own crate's --no-run), drop (remove the config's target and copy)
set -u
W=/tmp/claude-1000/477-t735-w
cfg=$1; shift
src=$W/src-$cfg; tgt=$W/target-$cfg; out=$W/out/$cfg
mkdir -p "$out"
if [ ! -d "$src" ]; then
  cp -a "$W/base" "$src"
  case $cfg in
    head) ;;
    s2) printf '\n[profile.dev.package.l7r_shared]\nopt-level = 2\n' >> "$src/rust/Cargo.toml" ;;
    o0|o1|o2)
      # the workspace's own crates at the config's level, l7r_guard's own entry (477 T691 r595) dropped so it follows them; every
      # dependency and the map crates keep their HEAD entries at 2
      python3 - "$src/rust/Cargo.toml" "${cfg#o}" <<'PY' || exit 1
import sys, re
p, opt = sys.argv[1], sys.argv[2]
t = open(p).read()
t2 = re.sub(r'(\[profile\.dev\]\n)opt-level = 0\n', r'\1opt-level = ' + opt + '\n', t, count=1)
assert t2 != t or opt == '0'
t3 = re.sub(r'\[profile\.dev\.package\.l7r_guard\]\nopt-level = 2\n', '', t2, count=1)
assert t3 != t2
open(p, 'w').write(t3)
PY
      ;;
    *) echo "config o0|o1|o2|head|s2" >&2; exit 2 ;;
  esac
fi
cd "$src/rust" || exit 1
J=(-j ${JOBS:-3})
CRATES=(l7r_shared l7r_guard l7r_gate_checks)
SET=(-p l7r_shared -p l7r_guard -p l7r_gate_checks)
# one line a step: config, step, wall s, user s, sys s, rc, load at start -> end
step() {
  name=$1; shift
  l0=$(cut -d' ' -f1 /proc/loadavg)
  /usr/bin/time -o "$out/$name.time" -f '%e\t%U\t%S' "$@" > "$out/$name.log" 2>&1 < /dev/null; rc=$?
  l1=$(cut -d' ' -f1 /proc/loadavg)
  printf '%s\t%s\t%s\trc=%s\tload %s->%s\n' "$cfg" "$name" "$(tail -1 "$out/$name.time")" "$rc" "$l0" "$l1" >> "$W/results.tsv"
  for f in "$tgt"/cargo-timings/cargo-timing-2*.html; do [ -e "$f" ] && mv "$f" "$out/$name-timing.html"; done
  return $rc
}
export CARGO_TARGET_DIR=$tgt CARGO_TERM_COLOR=never GIT_CONFIG_PARAMETERS="'core.fsync=none'"
fresh_tmp() { export TMPDIR=$W/tmp-$cfg-$1; rm -rf "$TMPDIR"; mkdir -p "$TMPDIR"; }
probe() { printf '\n// 477 T735 trial edit\n#[allow(dead_code)]\nfn t735_probe_%s() -> u32 {\n    1\n}\n' "$2" >> "$1"; }
for s in "$@"; do
  case $s in
    nr) step nr cargo +1.87.0 test "${SET[@]}" --no-run "${J[@]}" --timings ;;
    run-*) for c in "${CRATES[@]}"; do fresh_tmp "$s-$c"; step "$s-$c" cargo +1.87.0 test -p "$c" --no-fail-fast "${J[@]}"; done ;;
    ser-*) for c in "${CRATES[@]}"; do fresh_tmp "$s-$c"; step "$s-$c" cargo +1.87.0 test -p "$c" --no-fail-fast "${J[@]}" -- --test-threads=1; done ;;
    warm) for c in "${CRATES[@]}"; do step "warm-$c" cargo +1.87.0 test -p "$c" --no-run "${J[@]}"; done ;;
    edit-*)
      probe guard/shared/src/lib.rs "shared_${s#edit-}"
      for c in "${CRATES[@]}"; do step "$s-shared-$c" cargo +1.87.0 test -p "$c" --no-run "${J[@]}"; done
      probe guard/src/lib.rs "guard_${s#edit-}"; step "$s-guard" cargo +1.87.0 test -p l7r_guard --no-run "${J[@]}"
      probe gate/crates/checks/src/lib.rs "checks_${s#edit-}"; step "$s-checks" cargo +1.87.0 test -p l7r_gate_checks --no-run "${J[@]}" ;;
    drop) du -sh "$tgt" > "$out/target-size.txt"; rm -rf "$tgt" "$src" "$W"/tmp-$cfg-* ;;
  esac
done
