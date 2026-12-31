#!/usr/bin/env bash
# test-claims-gate.sh - the companion suite for claims-gate.sh (rust/guard/guide/04-writing-a-guard.md: a guard ships with its companion). It
# drives the guard on a small real engine tree in a throwaway git repository - an owed claim, a recorded one, an introduced
# finding, a pre-existing one, the escape with and without a reason, and a tree with no engine - rather than grepping it.
# GUARD_EDIT_OK: feature 316 - the new gate's companion.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE="$HERE/../../scripts/gates/claims-gate.sh"
GUARD_LOG_DIR="$(mktemp -d)"; export GUARD_LOG_DIR
T="$(mktemp -d)"
trap 'rm -rf "$T" "$GUARD_LOG_DIR"' EXIT

pass=0; fail=0
ok() { if [ "$1" = "$2" ]; then pass=$((pass+1)); else fail=$((fail+1)); printf '  FAIL %s: got %s want %s\n' "$3" "$1" "$2"; fi; }
# a fixture is a repository of its own, so it is told what this project says of itself (S3176)
. "$HERE/fixture-lists.sh"
g() { git -C "$T" -c user.name=t -c user.email=t@t "$@" >/dev/null 2>&1; }

# a tree with no engine: silent
g init -q -b main; g commit -q --allow-empty -m root
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "no engine, silent"

S="$T"
# a Rust engine unit (feature 449 T158: the claims tools read no `.py` unit since the Python's deletion)
mkdir -p "$S/rust/phases/src" "$S/research/questions" "$S/buildings" "$S/.settings"
cat > "$S/rust/phases/src/lib.rs" <<'RS'
// Research:
//     plumbing - NONE

// Research: dry share - research/questions/0033-row-villages-resson.html
pub fn far_row(x: u32) -> u32 {
    x * 2
}
RS
printf '<h2 id="row-villages-resson">Row villages</h2>\n<p>Farms face the street.</p>\n' > "$S/research/questions/0033-row-villages-resson.html"
fixture_lists "$S"
printf '## Walls\n<!-- Research: walls - CONVENTION -->\n' > "$S/buildings.md"
printf '### Country shrine (a village district'"'"'s shrine)\n<!-- Research: precinct - UNRESEARCHED -->\n' > "$S/buildings/programs.md"

# Asserts RESEARCH_CLAIMS_CHECKED.owed_refused.
# owed: refused, naming the claim and the command
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "owed claims refuse"
case "$out" in *"owed (new): rust/phases/src/lib.rs::far_row#dry share"*"make claims-bundle"*) ok y y "names the claim and the command" ;; *) ok n y "names the claim and the command" ;; esac

# Asserts RESEARCH_CLAIMS_CHECKED.push_escape.
# the escape: no reason refused, a reason passes and is logged in the clone's run records (.git/karo-records)
( cd "$T" && CLAIMS_OK=1 "$GATE" >/dev/null 2>&1 ); ok "$?" 1 "CLAIMS_OK without a reason"
( cd "$T" && CLAIMS_OK="a fixture with nothing checked" "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "CLAIMS_OK with a reason"
ok "$(find "$S/.git/karo-records/bypass-log" -name '*.json' | wc -l | tr -d ' ')" 1 "the reason is in the bypass log"

# every claim recorded IN-STEP: passes; then committed as the base - recorded as a check's reply is, through the Rust claims tools
# (feature 449 T82: the fixture's Python over `claims.py` ported with it, `ask:449-T069-suites`)
B="$(mktemp -d)"
LG="$HERE/../../scripts/gates/karo-gate.sh"
"$LG" claims --root "$T" bundle --owed --out "$B/b" >/dev/null 2>&1
jq -r 'keys[] | "VERDICT \(.) IN-STEP - the fixture [§]"' "$B/b/units.json" > "$B/reply.txt"
under_make "$LG" claims --root "$T" record --bundle "$B/b" --reply "$B/reply.txt" >/dev/null 2>&1; ok "$?" 0 "the fixture's verdicts recorded"
rm -rf "$B"
( cd "$T" && "$GATE" >/dev/null 2>&1 ); ok "$?" 0 "every claim recorded"
g add -A; g commit -q -m base

# Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
# a finding on unchanged code against an IN-STEP base (a re-judgment): a CARRY, refused until filed, the tip naming the command
# (feature 385 FR-013, the GM 2026-10-17: "Yes, please lock in option three.") - with the claims switch at `clean` (feature 445)
mkdir -p "$S/.settings" && printf '[claims]\nstate = "clean"\n' > "$S/.settings/switches.toml"
jq '.["rust/phases/src/lib.rs::far_row#dry share"].verdict = "DRIFTED"' "$S/docs/generated/claims-index.json" > "$S/docs/generated/claims-index.json.new" && mv "$S/docs/generated/claims-index.json.new" "$S/docs/generated/claims-index.json"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "an unfiled carry refuses"
case "$out" in *"carry: DRIFTED"*) ok y y "says carry" ;; *) ok n y "says carry" ;; esac
case "$out" in *'`make claims-carry F=<n>` files it as an open'*) ok y y "names make claims-carry" ;; *) ok n y "names make claims-carry" ;; esac

# Asserts RESEARCH_CLAIMS_CHECKED.switch_decides.
# ...and at `report`, the shipped state (feature 445, the GM 2026-10-28: "basically ignore claims so long as they are properly
# marked and show up in the claims report"), the same carry passes as a warning
mkdir -p "$S/.settings" && printf '[claims]\nstate = "report"\n' > "$S/.settings/switches.toml"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 0 "at report a carry passes"
case "$out" in *"carry: DRIFTED"*) ok y y "warns the carry at report" ;; *) ok n y "warns the carry at report" ;; esac

# the same finding at both ends: pre-existing, passes with the warning at report - and refuses at clean, an open finding
g add -A; g commit -q -m drift
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 0 "a pre-existing finding passes at report"
case "$out" in *"pre-existing: DRIFTED"*) ok y y "warns pre-existing" ;; *) ok n y "warns pre-existing" ;; esac
mkdir -p "$S/.settings" && printf '[claims]\nstate = "clean"\n' > "$S/.settings/switches.toml"
out="$( cd "$T" && "$GATE" 2>&1 )"; ok "$?" 1 "a pre-existing finding refuses at clean"
case "$out" in *"open (DRIFTED)"*) ok y y "names the open finding" ;; *) ok n y "names the open finding" ;; esac

# Asserts RESEARCH_CLAIMS_CHECKED.owed_refused.
# A RUST-ONLY TREE (feature 444 T40, SC-017): with no Python engine at all, an owed Rust claim still refuses - the guard once read
# `[ -d map-data/hamletgen ] || exit 0`, which passes every run once the Python hamlet engine is deleted
R="$(mktemp -d)"
git -C "$R" init -q -b main; git -C "$R" -c user.name=t -c user.email=t@t commit -q --allow-empty -m root
mkdir -p "$R/rust/phases/src" "$R/rust/parked/src" "$R/research/questions"
cat > "$R/rust/phases/src/lib.rs" <<'RS'
// Research:
//     plumbing - NONE

// Research: dry share - research/questions/0033-row-villages-resson.html
pub fn far_row(x: u32) -> u32 {
    x * 2
}
RS
cp "$R/rust/phases/src/lib.rs" "$R/rust/parked/src/lib.rs"
fixture_lists "$R"
cp "$S/research/questions/0033-row-villages-resson.html" "$R/research/questions/"
out="$( cd "$R" && "$GATE" 2>&1 )"; ok "$?" 1 "an owed Rust claim refuses with no Python engine"
case "$out" in *"owed (new): rust/phases/src/lib.rs::far_row#dry share"*) ok y y "names the Rust claim" ;; *) ok n y "names the Rust claim" ;; esac
case "$out" in *"rust/parked/"*) ok n y "a parked stage is claimed by nothing" ;; *) ok y y "a parked stage is claimed by nothing" ;; esac
rm -rf "$R"

printf 'test-claims-gate: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
