#!/usr/bin/env bash
# Tests for scripts/gates/static-run.sh (`make static`, feature 468 T17): every step runs and every red is reported together - a
# lint red no longer hides the coverage, dead-code, spec-lint and audit steps after it - the steps run side by side, and LINT_OWN
# reaches `rust lint --own`.
# Run: tests/hooks/test-static-run.sh   (exit 0 = all green)
#
# Each case runs `make static` in a fixture git tree holding this tree's Makefile and static-run.sh, a stub gate launcher
# (scripts/gates/l7r-gate.sh) that records its calls and fails the steps the case names, and a stub layout_carry.sh.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/../.."
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
. "$HERE/seen.sh"

# a fixture tree: $1 its directory
fixture() {
  local d=$1; mkdir -p "$d/scripts/gates" "$d/scripts/reviews"
  cp "$SRC/Makefile" "$d/"
  [ -e "$SRC/scripts/gates/static-run.sh" ] && cp "$SRC/scripts/gates/static-run.sh" "$d/scripts/gates/"
  git -C "$d" init -q
  # the stub gate: STUB_RED holds the words of each red step's call, one a line; STUB_WAIT_<k> makes a step wait for another's start
  cat > "$d/scripts/gates/l7r-gate.sh" <<'EOF'
#!/usr/bin/env bash
d=$(dirname "$0"); [ "$1" = log ] && { echo "$*" >> "$d/usage"; exit 0; }
echo "$*" >> "$d/calls"
case "$*" in "rust lint"*) touch "$d/lint.started" ;; "rust cover"*) touch "$d/cover.started" ;; esac
if [ -n "${STUB_PAIR:-}" ]; then
  case "$*" in
    "rust lint"*) for _ in $(seq 1 100); do [ -e "$d/cover.started" ] && break; sleep 0.05; done; [ -e "$d/cover.started" ] || { echo "lint ran alone"; exit 3; } ;;
    "rust cover"*) for _ in $(seq 1 100); do [ -e "$d/lint.started" ] && break; sleep 0.05; done; [ -e "$d/lint.started" ] || { echo "cover ran alone"; exit 3; } ;;
  esac
fi
while IFS= read -r w; do
  [ -n "$w" ] || continue
  case "$*" in "$w"*) echo "rust-checks: $w FAILED on rust/stub"; exit 1 ;; esac
done <<< "${STUB_RED:-}"
echo "ran $*"
EOF
  printf '#!/usr/bin/env bash\necho "layout ran $*" >> "$(dirname "$0")/../gates/calls"\n' > "$d/scripts/reviews/layout_carry.sh"
  chmod +x "$d/scripts/gates/"*.sh "$d/scripts/reviews/layout_carry.sh"
}

echo "== 1. lint and coverage both red: both reported, every step after them run =="
fixture "$T/a"
out=$(cd "$T/a" && STUB_RED=$'rust lint\nrust cover' make --no-print-directory static 2>&1); rc=$?
[ "$rc" != 0 ] && ok "the run is red (exit $rc)" || no "the run is red" "(exit $rc)"
seen out -q 'lint FAILED on rust/stub' && ok "lint's red is shown" || no "lint's red is shown" "$out"
seen out -q 'cover FAILED on rust/stub' && ok "coverage's red is shown" || no "coverage's red is shown" "$out"
seen out -q 'static FAILED: 2 of 17 steps red - rust lint, rust cover' \
  && ok "the last line names both reds" || no "the last line names both reds" "$(tail -3 <<< "$out")"
for w in "rust dead" "check spec-lint --delta" "check audit-register --delta" "check guard-deps" "make-docs . --check" "layout ran --selftest"; do
  grep -q "^$w" "$T/a/scripts/gates/calls" 2>/dev/null && ok "the step after the reds ran: $w" || no "the step after the reds ran: $w"
done
n=$(wc -l < "$T/a/scripts/gates/calls" 2>/dev/null || echo 0)
[ "$n" = 17 ] && ok "all 17 steps ran" || no "all 17 steps ran" "($n)"
grep -qx 'log usage --tool static-run --kind check --outcome refused' "$T/a/scripts/gates/usage" 2>/dev/null \
  && ok "the red run is recorded refused" || no "the red run is recorded refused" "$(cat "$T/a/scripts/gates/usage" 2>/dev/null)"

echo "== 2. all green: exit 0, each step's output under its header =="
fixture "$T/b"
out=$(cd "$T/b" && make --no-print-directory static 2>&1); rc=$?
[ "$rc" = 0 ] && ok "the run is green" || no "the run is green" "(exit $rc) $out"
seen out -q 'static: all 17 steps green' && ok "the green line" || no "the green line" "$(tail -2 <<< "$out")"
seen out -q '== static: rust dead ==.* green [0-9.]* s' && ok "a step's header" || no "a step's header"
seen out -q '^ran rust dead$' && ok "a step's output shown" || no "a step's output shown"
grep -qx 'log usage --tool static-run --kind check --outcome passed' "$T/b/scripts/gates/usage" 2>/dev/null \
  && ok "the green run is recorded passed" || no "the green run is recorded passed" "$(cat "$T/b/scripts/gates/usage" 2>/dev/null)"

echo "== 3. the steps run side by side: lint and coverage each wait to see the other start =="
fixture "$T/c"
out=$(cd "$T/c" && STUB_PAIR=1 make --no-print-directory static 2>&1); rc=$?
[ "$rc" = 0 ] && ok "lint and cover ran at once" || no "lint and cover ran at once" "$(grep -E 'alone|FAILED' <<< "$out")"

echo "== 4. LINT_OWN reaches rust lint --own; a red outside the Rust steps is named =="
fixture "$T/d"
out=$(cd "$T/d" && STUB_RED='check conflict --tracked' make --no-print-directory static LINT_OWN=origin/main 2>&1); rc=$?
grep -qx 'rust lint --own origin/main' "$T/d/scripts/gates/calls" && ok "lint --own origin/main" || no "lint --own origin/main" "$(grep lint "$T/d/scripts/gates/calls")"
seen out -q 'static FAILED: 1 of 17 steps red - check conflict --tracked' && ok "a non-Rust red named" || no "a non-Rust red named" "$(tail -2 <<< "$out")"

echo
echo "static-run: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
