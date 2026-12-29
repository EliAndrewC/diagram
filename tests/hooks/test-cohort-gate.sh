#!/usr/bin/env bash
# test-cohort-gate.sh - the companion suite for cohort-gate.sh (rust/guard/guide/04-writing-a-guard.md: a guard ships with its companion). It drives
# the gate on a small engine tree in a throwaway git repository - main's engine and a branch that changes it - with cohort
# records written as cohort_audit writes them: none, the escape, a landing and a fresh record, a seed newly failing against
# main's baseline, the same seed failing on main too, a failing fresh seed.
# GUARD_EDIT_OK: feature 386 - the new gate's companion.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE="$HERE/../../scripts/gates/cohort-gate.sh"
source "$HERE/makefile.sh"  # project_copy
GUARD_LOG_DIR="$(mktemp -d)"; export GUARD_LOG_DIR
T="$(mktemp -d)"
trap 'rm -rf "$T" "$GUARD_LOG_DIR"' EXIT

pass=0; fail=0
ok() { if [ "$1" = "$2" ]; then pass=$((pass+1)); else fail=$((fail+1)); printf '  FAIL %s: got %s want %s\n' "$3" "$1" "$2"; fi; }
g() { git -C "$T" -c user.name=t -c user.email=t@t "$@" >/dev/null 2>&1; }
# rec <utc> <commit> <first seed> <failing seeds, comma-separated or empty>: a record as cohort_audit.write_record writes it - 48
# fixed seeds, the pinned rows and a 48-seed fresh block from 12345
rec() {
  mkdir -p "$T/.git/karo-records/cohort-log"
  jq -n --arg utc "$1" --arg commit "$2" --argjson first "$3" --arg bad "$4" '
    ($bad | split(",") | map(select(. != "") | tonumber)) as $b
    | def seed($n; extra): ($b | index($n)) as $hit
        | {seed: $n, households: 12, pins: {}, how: "rolled", verdict: (if $hit then "fail" else "pass" end)} + extra
          + {failures: (if $hit then ["lane_knots"] else [] end), counts: (if $hit then {lane_knots: 1} else {} end), form: "linear"};
    (([range($first; $first + 48), range(901; 907)] | map(seed(.; {}))) + ([range(12345; 12345 + 48)] | map(seed(.; {fresh: true})))) as $seeds
    | {utc: $utc, clone: "t", feature: "", commit: $commit, first_seed: $first, households: null, count: ($seeds | length), served: 0, seeds: $seeds}
  ' > "$T/.git/karo-records/cohort-log/$1-t-1.json"
}

# a tree with no cohort-landing target: silent
g init -q -b main; g commit -q --allow-empty -m root
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "no cohort-landing target, silent"

mkdir -p "$T/map-data" "$T/pool" "$T/scripts/gates"
# THE LANDING COHORT REFUSES AT `integrated` ONLY (feature 444 FR-023): the fixture throws the port switch there, where these cases live
mkdir -p "$T/.settings" && printf '[port]\nstate = "integrated"\n' > "$T/.settings/switches.toml"
project_copy "$HERE/../.." "$T"  # the cohort is answered by a program that the project lists
# the target stands in a piece of the Makefile, as the project's does (S1813): a gate that read the root file alone went silent
mkdir -p "$T/scripts/make"; printf 'include $(MAKE_PARTS)maps.mk\n' > "$T/Makefile"; printf 'cohort-landing:\n\t@true\n' > "$T/scripts/make/maps.mk"
printf '{"x": 1}\n' > "$T/pool/rows.json"; printf 'p\n' > "$T/pool/p.txt"
g add -A; g commit -q -m "main's engine"; base="$(git -C "$T" rev-parse --short HEAD)"
g checkout -q -b work
printf '{"x": 2}\n' > "$T/pool/rows.json"; g commit -qam "the work's engine"; head="$(git -C "$T" rev-parse --short HEAD)"

# no record on the landed engine: refused, naming the command
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "no landing record refuses"
case "$out" in *"no landing cohort"*"make cohort-landing"*) ok y y "names the missing record and the command" ;; *) ok n y "names the missing record and the command" ;; esac

# the escape: no reason refused, a reason passes and is logged in the clone's run records (.git/karo-records)
( cd "$T" && COHORT_OK=1 "$GATE" >/dev/null 2>&1 ); ok "$?" 1 "COHORT_OK without a reason"
( cd "$T" && COHORT_OK="a fixture with nothing rolled" "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "COHORT_OK with a reason"
ok "$(find "$T/.git/karo-records/bypass-log" -name '*.json' | wc -l | tr -d ' ')" 1 "the reason is in the bypass log"

# a record of MAIN's engine is not the landing record
rec 20261001T000000Z "$base" 1 ""
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "a record of main's engine does not count"

# the landing record on the landed engine, two fresh seeds failing: lands, the rate printed
rec 20261002T000000Z "$head" 1 "12350,12360"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 0 "the landing record passes, its failing fresh seeds no refusal"
case "$out" in *"fresh block from seed 12345: 2 of 48 failed (4%) - seeds 12350, 12360"*) ok y y "prints the fresh rate, never refuses on it" ;; *) ok n y "prints the fresh rate, never refuses on it" ;; esac

# seed 5 passes on main's engine and fails on the landed one: a regression, refused
rec 20261003T000000Z "$head" 1 "5"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "a seed newly failing refuses"
case "$out" in *"seed 5 NEWLY FAILING"*) ok y y "names the regressed seed" ;; *) ok n y "names the regressed seed" ;; esac

# seed 5 failing the same way on main's engine too: pre-existing, lands
rec 20261003T000100Z "$base" 1 "5"; rec 20261003T000200Z "$head" 1 "5"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 0 "a pre-existing failure passes"
case "$out" in *"seed 5 PRE-EXISTING"*) ok y y "prints it pre-existing" ;; *) ok n y "prints it pre-existing" ;; esac

# a commit of docs under map-data/ is the same engine: the landing record still counts (the GM, 2026-10-18); a `.py` file's docstring and
# comment did too, by codeid.py's AST id, until 449 T247 deleted it; the engine file is a pool spec since 477 T697 left `.py` out of it, as the cohort crate's own fixtures
printf 'docs\n' > "$T/map-data/CLAUDE.md"
g add -A; g commit -qm "docs"
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "a docs commit keeps the landing record"
printf '{"x": 2, "why": "rows"}\n' > "$T/pool/rows.json"; g commit -qam "a note"
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 1 "any byte of an engine file moves the landing record since 449 T247"
printf '{"x": 3}\n' > "$T/pool/rows.json"; g commit -qam "a code token"
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 1 "a code token moved: the landing record no longer counts"

# THE SWITCH AT rust-only (feature 449 T223): the same tree, its landing record stale, lands with no check run - a note, not the
# check's 17.7 s for notes alone (its own note, "a Rust-stage landing", would show had it run)
mkdir -p "$T/.settings" && printf '[port]\nstate = "rust-only"\n' > "$T/.settings/switches.toml"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 0 "rust-only: the gated push owes no landing cohort"
case "$out" in *"rust-only - no landing cohort owed"*) ok y y "rust-only: says why it passes" ;; *) ok n y "rust-only: says why it passes" ;; esac
case "$out" in *"Rust-stage landing"*|*"REFUSED"*) ok n y "rust-only: the check is not run" ;; *) ok y y "rust-only: the check is not run" ;; esac

printf 'test-cohort-gate: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
