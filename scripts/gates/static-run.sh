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
# EACH STEP'S OWN LINE THE MOMENT IT ENDS (468 T29; the GM 2026-12-01, of every red reported together at the end: "is it better than
# having them report in parallel?"): the printed output above reaches no reader while the run goes on where make done keeps it
# (at rust-only its statics run beside the tests into static.log, shown after them), so the lane read a coverage red's files only
# when the whole gate ended. Each step, as it ends and from its own subshell, writes one `Phase` line to the feature's event log
# (`l7r-gate measure event-log phase`, the one writer): step `static`, its label as `name`, its span and exit code, and for a red its
# whole output kept in the common git directory as `log` (`l7r-static-failed/<utc>-<step index>-p<pid>.log`, the hook suites' form,
# 451 T414) and its first STATIC_FINDINGS non-blank lines (a GUESS knob, 3) as `findings`. The lane's stream (468 T18,
# `rust/gate/crates/lane_batch/src/run/stream.rs`) reads each red step's kept log as part of the attempt's output, each step its
# own unit, so a cover red owes its fix-up within seconds while the tests still run. STATIC_FAILED_KEEP (a GUESS knob, 50) bounds
# the kept logs, the oldest removed once a run before the fan-out; no reader but a person and the stream opens them.
#
# Seams for the suite (tests/hooks/test-static-run.sh): STATIC_GATE (the gate launcher), STATIC_LAYOUT (layout_carry.sh),
# STATIC_GUARD (the guard launcher), STATIC_ROOT (the tree). LINT_OWN=<rev> reaches `rust lint --own` (462 T581).
# THE LINT IN ONE WIDE SLOT (468 T225): the lint step asks `--wide`, every owed crate's passes side by side under one wide build slot
# (`rust/gate/crates/rustc/src/rustc/lint/wide.rs`), where a builder's lint takes the small lane one pass at a time.
set -uo pipefail
ROOT=${STATIC_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null)}
[ -n "$ROOT" ] || { echo "static-run.sh: not in a git tree - run it as make static from the clone or a pool tree" >&2; exit 2; }
G=${STATIC_GATE:-$ROOT/scripts/gates/l7r-gate.sh}
LAYOUT=${STATIC_LAYOUT:-$ROOT/scripts/reviews/layout_carry.sh}
GUARD=${STATIC_GUARD:-$ROOT/scripts/hooks/l7r-guard.sh}
# each run is recorded in the usage log as the check `static-run`, passed or refused, as closing-checks.sh records its own
record() { "$G" log usage --tool static-run --kind check --outcome "$1" >/dev/null 2>&1 || true; }

# the steps, in make static's old order: a label (the words the gate log is searched by) and its command
LABELS=(); CMDS=()
step() { LABELS+=("$1"); shift; CMDS+=("$(printf '%q ' "$@")"); }
# PROCESS: FILE_LINE_CAP.over_bar_refused
step "check file-scale --selftest"    "$G" check file-scale --selftest
step "check file-scale"               "$G" check file-scale .
step "check question-size --all"      "$G" check question-size --all
step "check md-size --all"            "$G" check md-size --all
# PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
step "claims coverage --rust"         "$G" claims --root "$ROOT" coverage --rust
if [ -n "${LINT_OWN:-}" ]; then
  step "rust lint --own $LINT_OWN"    "$G" rust lint --own "$LINT_OWN" --wide
else
  step "rust lint"                    "$G" rust lint --wide
fi
# PROCESS: RUST_FORMATTED_ON_COMMIT.gate_check_kept
step "rust format --check"            "$G" rust format --check
# PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full
step "rust cover"                     "$G" rust cover
step "rust dead"                      "$G" rust dead
step "check spec-lint --selftest"     "$G" check spec-lint --selftest
# PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
step "check spec-lint --delta"        "$G" check spec-lint --delta .
step "check audit-register --selftest" "$G" check audit-register --selftest
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
step "check audit-register --delta"   "$G" check audit-register --delta "$ROOT"
# PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tracked_scanned
step "check conflict --selftest"      "$G" check conflict --selftest
step "check conflict --tracked"       "$G" check conflict --tracked .
# PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
step "check guard-deps"               "$G" check guard-deps --root "$ROOT"
# PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out
step "check coverage-marks"           "$G" check coverage-marks --root "$ROOT"
# the rules that only a read of the whole tree can ask, once unit tests of the crates that hold them (491 T30)
step "check tree-scans"               "$G" check tree-scans --root "$ROOT"
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
step "guard deps --check"             env L7R_GUARD_RUN=$$ L7R_GUARD_BUILD_SECS=600 "$GUARD" deps --check
step "make-docs --check"              "$G" make-docs . --check
step "layout_carry --selftest"        bash "$LAYOUT" --selftest

COMMON=$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
KEEP=${STATIC_FAILED_KEEP:-50}; case $KEEP in '' | *[!0-9]*) KEEP=50 ;; esac
FINDINGS=${STATIC_FINDINGS:-3}; case $FINDINGS in '' | *[!0-9]*) FINDINGS=3 ;; esac
# the kept logs bounded once a run, before any step keeps its own
if [ -n "$COMMON" ] && [ -d "$COMMON/l7r-static-failed" ]; then
  ls "$COMMON/l7r-static-failed" | grep -E '^[0-9]{8}T[0-9.]+Z-.+\.log$' | sort | head -n "-$KEEP" \
    | while IFS= read -r f; do rm -f "$COMMON/l7r-static-failed/$f"; done
fi
# step <i>'s Phase line (the header's EACH STEP'S OWN LINE): <rc> <t0> <t1> its outcome and span, its log $W/<i>.log
said() {
  local i=$1 rc=$2 t0=$3 t1=$4 kept="" name f args=()
  name=${LABELS[$i]//:/-}
  if [ "$rc" != 0 ]; then
    if [ -n "$COMMON" ]; then
      f=$(date -u +%Y%m%dT%H%M%S.%NZ)-$i-p$$.log
      mkdir -p "$COMMON/l7r-static-failed" && cp "$W/$i.log" "$COMMON/l7r-static-failed/.$f.part" \
        && mv -f "$COMMON/l7r-static-failed/.$f.part" "$COMMON/l7r-static-failed/$f" && kept=l7r-static-failed/$f
    fi
    while IFS= read -r f; do args+=(--finding "$f"); done < <(sed -e 's/\x1b\[[0-9;]*m//g' "$W/$i.log" | grep -v '^[[:space:]]*$' | head -n "$FINDINGS" | cut -c1-300)
  fi
  "$G" measure event-log phase --root "$ROOT" --src static "${args[@]}" "static:$t0:$t1:$rc:$name:$kept" >/dev/null 2>&1 || true
}
W=$(mktemp -d "${TMPDIR:-/tmp}/static-run.XXXXXX") || exit 2
declare -A AT=()
stop() { local p; for p in "${!AT[@]}"; do kill -TERM "$p" 2>/dev/null; done; wait; rm -rf "$W"; exit 143; }
trap stop TERM INT
trap 'rm -rf "$W"' EXIT

T0=$(date +%s%N)
for i in "${!LABELS[@]}"; do
  ( cd "$ROOT" && s=$(date +%s%N); eval "${CMDS[$i]}" > "$W/$i.log" 2>&1 </dev/null; rc=$?; e=$(date +%s%N)
    printf '%s %s\n' "$rc" "$(( (e - s) / 100000000 ))" > "$W/$i.rc"
    said "$i" "$rc" "${s:0:-9}.${s: -9}" "${e:0:-9}.${e: -9}"; exit "$rc" ) &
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
