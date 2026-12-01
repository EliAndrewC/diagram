#!/usr/bin/env bash
# static-run.sh - make static's steps, every one run and every red reported together (feature 468 T17).
# Run: scripts/gates/static-run.sh   (make static runs it; exit 0 = every step green, 1 = any step red, 2 = a usage error)
#
# WHY (468 T17; the GM 2026-12-01: "separate things that can be shown to work independently so that we don't have to rerun
# everything every time"): make static's steps were the lines of one make recipe, and make stops a recipe at its first failing line,
# so a lint red hid the coverage, dead-code, spec-lint and audit steps after it - lane-69-1.log's lint was red and `rust cover` and
# `rust dead` never ran, and r100 met a coverage red "the gate log never reached"; each hidden red cost one more fix-up round. Here
# every step runs, each a unit of its own, and the run ends with one line naming every red, as make done's phases already do.
#
# SIDE BY SIDE: no step reads what another writes - the Rust checks each keep their results in their own kept file a crate and a
# command (`rust/gate/crates/rustc/src/rustc/kept.rs`), share the one run's directory lock (`runlock.rs`: the outermost make above
# them is one run), and each compile takes a machine-wide build slot (`slot.rs`), which keeps the machine's compiles bounded as
# before; the rest read the tree and write only their own temporary directories. So every step starts at once and the wall time is
# the longest step's, not their sum (measured in specs/468-landing-lane-pipeline: `rust lint` and `rust cover` are nearly all of it).
#
# REUSE: the Rust steps keep each crate's green result and run again only where its inputs moved (449 T93), so a second attempt
# re-runs only the crates its fix touched; the other steps are seconds each and run beside the Rust ones, hidden in their wall time.
#
# OUTPUT: each step's output is shown whole as the step ends (in the order they end, so a red is seen while the rest still run), under
# a header `== static: <step> == <green|RED> <seconds> s`; the last line names every red step.
#
# Seams for the suite (tests/hooks/test-static-run.sh): STATIC_GATE (the gate launcher), STATIC_LAYOUT (layout_carry.sh),
# STATIC_ROOT (the tree). LINT_OWN=<rev> reaches `rust lint --own` (462 T581).
set -uo pipefail
ROOT=${STATIC_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null)}
[ -n "$ROOT" ] || { echo "static-run.sh: not in a git tree - run it as make static from the clone or a pool tree" >&2; exit 2; }
G=${STATIC_GATE:-$ROOT/scripts/gates/l7r-gate.sh}
LAYOUT=${STATIC_LAYOUT:-$ROOT/scripts/reviews/layout_carry.sh}
# each run is recorded in the usage log as the check `static-run`, passed or refused, as closing-checks.sh records its own
record() { "$G" log usage --tool static-run --kind check --outcome "$1" >/dev/null 2>&1 || true; }

# the steps, in make static's old order: a label (the words the gate log is searched by) and its command
LABELS=(); CMDS=()
step() { LABELS+=("$1"); shift; CMDS+=("$(printf '%q ' "$@")"); }
step "check file-scale --selftest"    "$G" check file-scale --selftest
step "check file-scale"               "$G" check file-scale .
step "check question-size --all"      "$G" check question-size --all
step "claims coverage --rust"         "$G" claims --root "$ROOT" coverage --rust
if [ -n "${LINT_OWN:-}" ]; then
  step "rust lint --own $LINT_OWN"    "$G" rust lint --own "$LINT_OWN"
else
  step "rust lint"                    "$G" rust lint
fi
step "rust format --check"            "$G" rust format --check
step "rust cover"                     "$G" rust cover
step "rust dead"                      "$G" rust dead
step "check spec-lint --selftest"     "$G" check spec-lint --selftest
step "check spec-lint --delta"        "$G" check spec-lint --delta .
step "check audit-register --selftest" "$G" check audit-register --selftest
step "check audit-register --delta"   "$G" check audit-register --delta "$ROOT"
step "check conflict --selftest"      "$G" check conflict --selftest
step "check conflict --tracked"       "$G" check conflict --tracked .
step "check guard-deps"               "$G" check guard-deps --root "$ROOT"
step "make-docs --check"              "$G" make-docs . --check
step "layout_carry --selftest"        bash "$LAYOUT" --selftest

W=$(mktemp -d "${TMPDIR:-/tmp}/static-run.XXXXXX") || exit 2
declare -A AT=()
stop() { local p; for p in "${!AT[@]}"; do kill -TERM "$p" 2>/dev/null; done; wait; rm -rf "$W"; exit 143; }
trap stop TERM INT
trap 'rm -rf "$W"' EXIT

T0=$(date +%s%N)
for i in "${!LABELS[@]}"; do
  ( cd "$ROOT" && s=$(date +%s%N); eval "${CMDS[$i]}" > "$W/$i.log" 2>&1 </dev/null; rc=$?
    printf '%s %s\n' "$rc" "$(( ($(date +%s%N) - s) / 100000000 ))" > "$W/$i.rc"; exit "$rc" ) &
  AT[$!]=$i
done

red=()
while [ "${#AT[@]}" -gt 0 ]; do
  wait -n -p done_pid; i=${AT[$done_pid]}; unset "AT[$done_pid]"
  read -r rc tenths < "$W/$i.rc" 2>/dev/null || { rc=1; tenths=0; }
  secs="$((tenths / 10)).$((tenths % 10))"
  if [ "$rc" = 0 ]; then verdict=green; else verdict=RED; red+=("$i"); fi
  printf '\n\033[1m== static: %s ==\033[0m %s %s s\n' "${LABELS[$i]}" "$verdict" "$secs"
  cat "$W/$i.log"
done

wall=$(( ($(date +%s%N) - T0) / 100000000 ))
if [ "${#red[@]}" -gt 0 ]; then
  names=""; for i in $(printf '%s\n' "${red[@]}" | sort -n); do names="$names, ${LABELS[$i]}"; done
  printf '\n\033[1mstatic FAILED: %s of %s steps red - %s\033[0m (every step ran, %s.%s s: fix them together, then re-run once)\n' \
    "${#red[@]}" "${#LABELS[@]}" "${names#, }" "$((wall / 10))" "$((wall % 10))"
  record refused
  exit 1
fi
printf '\nstatic: all %s steps green (%s.%s s)\n' "${#LABELS[@]}" "$((wall / 10))" "$((wall % 10))"
record passed
