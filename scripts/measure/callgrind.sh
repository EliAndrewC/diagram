#!/usr/bin/env bash
# TOOL_RECORD: a measurement, not a check; each run is seen in the directory it writes under docs/records/measurements/ (its run.txt)
# callgrind.sh - `make callgrind CMD="<l7r-gate arguments>" REF=<commit> [SLUG=] [TOP=40] [JOBS=]` (feature 472 T21): runs a gate
# tool, `l7r-gate` as built at REF, under `valgrind --tool=callgrind`, against THIS tree's data, and writes under
# `docs/records/measurements/<UTC date>/callgrind-<slug>/<short REF>/`: `run.txt` (the ref, the command, the total instructions, the exit),
# `self.txt` and `inclusive.txt` (callgrind_annotate's top TOP functions by their own and their inclusive instructions) and
# `callgrind.out.gz` (the profile) and `stdout.txt.gz` (the command's output), both gzipped: as text each is past the 1,000-line
# bar (a task-time report 1,272 lines, 2026-12-01); run.txt carries the output's sha256, so a before and an after compare at once.
#
# WHY: 472 T20 could not measure 472 T10's saving through make - no target profiled a command, `l7r-gate.sh` has no wrapper
# channel, `make-only-hooks` refuses running the gate's binary directly, and `perf_event_paranoid` = 4 blocks perf - so the
# callgrind figures in the specs (451 T91, 462 T571, 462 T623, 472 T09) were each taken by hand.
#
# HOW IT BUILDS REF, with no worktree: `git archive REF` into a stage, synced into one kept source copy by CONTENT
# (`rsync --checksum`, no times kept), so only the files that differ from the last ref built take a new mtime and cargo's
# incremental tool profile rebuilds just them; a ref's tar times are its commit's, older than the last build, and copied as they
# are they would leave a changed file unrebuilt. The build is the launcher's (`cargo build --profile tool -p l7r_gate`, from the
# copy's root so its `.cargo/config.toml` links), under a wide build slot as the launcher's own (`../hooks/lib/build-slot.sh`).
# The copy is `~/.cache/l7r-callgrind/src` (`L7R_CALLGRIND_SRC`), the target `~/.cache/l7r-cargo-target/callgrind`
# (`L7R_CALLGRIND_TARGET`): one ref at a time, a before and an after run back to back, so the second build is incremental.
# The binary runs from this tree's top with `L7R_GATE_TREE` set to it, as `l7r-gate.sh` runs it, so `--root .` is this tree.
# JOBS caps cargo's jobs (its default where empty): on a night when memory is tight.
set -uo pipefail
# ONE BLOCK, READ WHOLE BEFORE IT RUNS: bash reads a script as it goes, and a run lasts minutes (a build, then ten under
# callgrind) - an edit of this file mid-run broke the run in flight ("syntax error near unexpected token", 2026-12-01).
{
die() { echo "make callgrind: $*" >&2; exit 2; }
[ -n "${CMD:-}" ] || die 'no CMD - the l7r-gate arguments to run, e.g. CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h" REF=<commit>'
[ -n "${REF:-}" ] || die 'no REF - the commit whose l7r-gate runs, e.g. REF=HEAD or REF=7c3b9bea20^'
{ command -v valgrind && command -v callgrind_annotate; } >/dev/null || die 'valgrind or callgrind_annotate is not installed: apt-get install valgrind'
root=$(git rev-parse --show-toplevel) || die 'not inside a git tree'
sha=$(git -C "$root" rev-parse --verify --quiet "$REF^{commit}") || die "REF=$REF names no commit here: git -C $root fetch, or name one git log shows"
short=$(git -C "$root" rev-parse --short=10 "$sha")
slug=${SLUG:-$(printf '%s' "$CMD" | tr -cs 'A-Za-z0-9' '-' | cut -c1-40 | sed 's/^-*//; s/-*$//')}
top=${TOP:-40}
case $top in ''|*[!0-9]*) die "TOP=$top is no number" ;; esac
out="$root/docs/records/measurements/$(date -u +%F)/callgrind-$slug/$short"
real=$(getent passwd "$UID" | cut -d: -f6)
src=${L7R_CALLGRIND_SRC:-$real/.cache/l7r-callgrind/src}
target=${L7R_CALLGRIND_TARGET:-$real/.cache/l7r-cargo-target/callgrind}
cargo=$real/.cargo/bin/cargo; [ -x "$cargo" ] || cargo=cargo

stage=$(mktemp -d "${TMPDIR:-/tmp}/l7r-callgrind-stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
# ONLY WHAT THE BUILD READS: the Rust tree, cargo's config and the three files outside rust/ an include_str! names
# (docs/settings/builder-policy.txt, scripts/container/*.pin; found 2026-12-01 by resolving every include path). The whole tree
# (246 MB) also failed: the sandbox refuses tar's chmod of tests/hooks/*-hooks.sh, so the extraction exited 2.
git -C "$root" archive "$sha" rust .cargo docs/settings/builder-policy.txt scripts/container | tar -x -C "$stage" \
  || die "git archive $short of rust/, .cargo/, docs/settings/builder-policy.txt and scripts/container/ failed - a path above names what broke"
mkdir -p "$src" "$out" || die "cannot make $src or $out"
rsync -rl --checksum --delete "$stage"/ "$src"/ || die "syncing $short into $src failed"
rm -rf "$stage"

. "$root/scripts/hooks/lib/build-slot.sh"
build_slot_cargo "$cargo"
BUILD_SLOT_TARGET=$target/tool HOME=$real build_slot_take "callgrind $short (pid $$): cargo build --profile tool -p l7r_gate" "" "$root" l7r-gate
echo "make callgrind: building l7r-gate at $short into $target" >&2
t0=$(date +%s)
( cd "$src" && env CARGO_TARGET_DIR="$target" ${JOBS:+CARGO_BUILD_JOBS="$JOBS"} "$cargo" build --profile tool --quiet \
    --manifest-path "$src/rust/Cargo.toml" -p l7r_gate )
rc=$?
build_slot_drop
build_slot_phase "$target/tool/l7r-gate" "$root" "$t0" "$rc" l7r-gate
[ "$rc" -eq 0 ] || die "the build of l7r-gate at $short failed (exit $rc) - its errors are above"
bin=$target/tool/l7r-gate
echo "make callgrind: built in $(( $(date +%s) - t0 )) s; running l7r-gate $CMD under callgrind" >&2

prof=$out/callgrind.out
read -r -a args <<< "$CMD"
t0=$(date +%s)
( cd "$root" && L7R_GATE_TREE="$root" L7R_GATE_FRESH="$bin" valgrind --tool=callgrind --trace-children=no \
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
  echo "ref: $sha"
  echo "command: l7r-gate $CMD"
  echo "run from: $root (data), built from: $src (code at $short)"
  echo "instructions (Ir): $total"
  echo "output sha256: $said"
  echo "exit: $run_rc; wall under callgrind: $secs s; measured $(date -u +%FT%TZ)"
} > "$out/run.txt"
cat "$out/run.txt"
echo "make callgrind: wrote $out (self.txt, inclusive.txt, callgrind.out.gz, stdout.txt.gz, valgrind.txt)"
exit "$run_rc"
}
