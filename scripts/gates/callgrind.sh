#!/usr/bin/env bash
# TOOL_RECORD: a measurement, not a check; each run is seen in the directory it writes with what it was made for (its run.txt)
# callgrind.sh - `make callgrind CMD="<karo-gate arguments>" REF=<commit> | BIN=<karo-gate> FOR=<IDENT, F<n> or S<n>> [SLUG=] [TOP=40]` (feature 472 T21): runs a gate
# tool under `valgrind --tool=callgrind`, against THIS tree's data, and writes under
# `measurements/<UTC date>/callgrind-<slug>/<short REF, or bin-<digest>>/` of what the run is made for (FOR=: a process decision, a feature, or
# the standalone tasks; `karo_text::measurements` holds the places): `run.txt` (the program, the command, the total instructions, the exit),
# `self.txt` and `inclusive.txt` (callgrind_annotate's top TOP functions by their own and their inclusive instructions) and
# `callgrind.out.gz` (the profile) and `stdout.txt.gz` (the command's output), both gzipped: as text each is past the 1,000-line
# bar (a task-time report 1,272 lines, 2026-12-01); run.txt carries the output's sha256, so a before and an after compare at once.
#
# WHY: 472 T20 could not measure 472 T10's saving through make - no target profiled a command, `karo-gate.sh` has no wrapper
# channel, `make-only-hooks` refuses running the gate's binary directly, and `perf_event_paranoid` = 4 blocks perf - so the
# callgrind figures in the specs (451 T91, 462 T571, 462 T623, 472 T09) were each taken by hand.
#
# IT COMPILES NOTHING (the GM, 2026-12-24: "are you sure that these commands actually need to compile an old version at all?"). The before
# is REF=, develop's kept build whose tool sources are that commit's (`tool-source.sh kept-at`); with none kept it stops and names the
# nearest that is. The after is BIN=, the `karo-gate` the change's own tree has built already (KARO_GATE_OWN_BUILD=1 there).
# The binary runs from this tree's top with `KARO_GATE_TREE` set to it, as `karo-gate.sh` runs it, so `--root .` is this tree.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
set -uo pipefail
# ONE BLOCK, READ WHOLE BEFORE IT RUNS: bash reads a script as it goes, and a run lasts minutes (a command takes ten times as long under
# callgrind) - an edit of this file mid-run broke the run in flight ("syntax error near unexpected token", 2026-12-01).
{
die() { echo "make callgrind: $*" >&2; exit 2; }
[ -n "${CMD:-}" ] || die 'no CMD - the karo-gate arguments to run, e.g. CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h" REF=<commit>'
[ -n "${REF:-}${BIN:-}" ] || die 'no REF and no BIN - REF=develop (or a commit) runs the build kept of it, BIN=<path> a karo-gate your tree has built'
[ -z "${REF:-}" ] || [ -z "${BIN:-}" ] || die 'REF and BIN both - one program a run: the before by REF=, then the after by BIN='
{ command -v valgrind && command -v callgrind_annotate; } >/dev/null || die 'valgrind or callgrind_annotate is not installed: apt-get install valgrind'
root=$(git rev-parse --show-toplevel) || die 'not inside a git tree'
# PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision
case ${FOR:-} in
  S[0-9]*) home=specs/open/standalone-tasks ;;
  F[0-9]*) home=$(cd "$root" && find specs/open/features specs/closed/features -maxdepth 1 -name "${FOR#F}-*" 2>/dev/null | head -1) ;;
  [A-Z]*) home=docs/process/$FOR ;;
  *) die 'no FOR - what the run is made for, whose measurements/ it is saved in: a process decision (FOR=GATE_TIME_ATTRIBUTED), a feature (FOR=F451) or a standalone task (FOR=S118)' ;;
esac
[ -n "$home" ] && [ -d "$root/$home" ] || die "FOR=$FOR names no process decision, feature or standalone task here"
top=${TOP:-40}  # PROCESS: NONE - how many functions the two lists print
case $top in ''|*[!0-9]*) die "TOP=$top is no number" ;; esac
if [ -n "${BIN:-}" ]; then
  [ -f "$BIN" ] && [ -x "$BIN" ] || die "BIN=$BIN is no program"
  bin=$(realpath "$BIN"); short=bin-$(sha256sum < "$bin" | cut -c1-10) from="binary: $bin"
else
  sha=$(git -C "$root" rev-parse --verify --quiet "$REF^{commit}") || die "REF=$REF names no commit here: git -C $root fetch, or name one git log shows"
  short=$(git -C "$root" rev-parse --short=10 "$sha") from="ref: $sha"
  bin=$(bash "$root/scripts/hooks/lib/tool-source.sh" kept-at "$root" karo-gate "$sha") || die "nothing run for REF=$REF (above); it compiles none"
fi
slug=${SLUG:-$(printf '%s' "$CMD" | tr -cs 'A-Za-z0-9' '-' | cut -c1-40 | sed 's/^-*//; s/-*$//')}
out="$root/$home/measurements/$(date -u +%F)/callgrind-$slug/$short"
mkdir -p "$out" || die "cannot make $out"
echo "make callgrind: running $bin $CMD under callgrind" >&2

prof=$out/callgrind.out
read -r -a args <<< "$CMD"
t0=$(date +%s)
( cd "$root" && KARO_GATE_TREE="$root" KARO_GATE_FRESH="$bin" valgrind --tool=callgrind --trace-children=no \
    --callgrind-out-file="$prof" "$bin" "${args[@]}" ) > "$out/stdout.txt" 2> "$out/valgrind.txt"
run_rc=$?
secs=$(( $(date +%s) - t0 ))
[ -s "$prof" ] || die "callgrind wrote no profile (exit $run_rc): $out/valgrind.txt"
total=$(sed -n 's/^summary: *//p; s/^totals: *//p' "$prof" | head -1)
callgrind_annotate --inclusive=no "$prof" | head -n $(( top + 25 )) > "$out/self.txt"
callgrind_annotate --inclusive=yes "$prof" | head -n $(( top + 25 )) > "$out/inclusive.txt"
gzip -f "$prof"
said=$(sha256sum < "$out/stdout.txt" | cut -d' ' -f1)
gzip -f "$out/stdout.txt"
{
  echo "$from"
  echo "command: karo-gate $CMD"
  echo "run from: $root (data), the program: $bin"
  echo "instructions (Ir): $total"
  echo "output sha256: $said"
  echo "exit: $run_rc; wall under callgrind: $secs s; measured $(date -u +%FT%TZ)"
} > "$out/run.txt"
cat "$out/run.txt"
echo "make callgrind: wrote $out (self.txt, inclusive.txt, callgrind.out.gz, stdout.txt.gz, valgrind.txt)"
exit "$run_rc"
}
