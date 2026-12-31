#!/usr/bin/env bash
# claims-gate.sh - the CLAIMS GATE: no research claim of the engine or the building maps' procedures lands owed a check, and no
# finding the delta introduced lands at all (feature 316).
#
# GUARD_EDIT_OK: feature 316 - a NEW push gate. The GM, 2026-10-02, accepting the session's rule: an owed row blocks; a
# drifted row the change introduces blocks; a pre-existing drifted row is a warning, as feature 296 was treated (*"it is
# okay for this to not block landing something on main but that it gives us a warning"*). `karo-gate claims gate` decides
# it (spec FR-010, plan D7): OWED is a claim with no index row or whose code or cited research moved since its row; a
# FINDING (DRIFTED, NEEDS-RESEARCH, MISLABELED, UNCLAIMED, CANNOT-TELL) is INTRODUCED when the merge base held its unit
# IN-STEP, or held no row and the delta changed its code or its question's findings; a finding at both ends is
# PRE-EXISTING whatever changed, and only printed.
#
# WHY IT REFUSES RATHER THAN REPORTS: the project's standing rule (feature 234, the GM): *"If it is unenforced, then it is
# not a doctrine."* It checks that a check was RECORDED at the content being pushed, never that it was good - the judgment
# is `impl-drift`'s. CLAIMS_OK="<reason>" discharges, to the guard log and the bypass records (<common .git>/karo-records).
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 0
# GUARD_EDIT_OK: karo S2944 - the tools stand in karo since the split: its scripts, as its push names them, else the running build's
# PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind
TOOLS="${KARO_SCRIPTS:-$HOME/.cache/l7r-tools/running/scripts}"
if [ ! -x "$TOOLS/gates/karo-gate.sh" ] || [ ! -f "$TOOLS/hooks/lib/guardlog.sh" ]; then
  printf '%s: the tools are not at %s (karo-gate.sh, guardlog.sh), so nothing was checked: `make running-build` in karo\n' "$(basename "$0" .sh)" "$TOOLS" >&2; exit 1
fi
export KARO_PROJECT_TREE="$ROOT"
# shellcheck source=/dev/null
. "$TOOLS/hooks/lib/guardlog.sh"

# A fixture tree with no engine in it has no claims to hold: silent, as entry-gate is on a tree with no record. THE ENGINE IS THE
# RUST STAGES NOW (feature 444 T40): the Python hamlet engine is deleted, and a guard on its directory alone passed every run.
[ -d "$ROOT/rust/phases" ] || [ -d "$ROOT/map-data/hamletgen" ] || exit 0

# PROCESS: RESEARCH_CLAIMS_CHECKED.push_escape
if [ -n "${CLAIMS_OK:-}" ]; then
  if ! "$TOOLS/gates/karo-gate.sh" escape reason-ok <<<"$CLAIMS_OK" >/dev/null; then
    guard_log claims-gate blocked "$CLAIMS_OK" CLAIMS_OK-no-reason
    printf 'claims-gate: CLAIMS_OK needs a REASON, not just a value - two words and eight characters.\n' >&2
    printf 'It ships with the push: say which claims are owed or newly found and why they may land unchecked.\n' >&2
    exit 1
  fi
  guard_log claims-gate escaped "$CLAIMS_OK" claims-ok
  BL="$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)/karo-records/bypass-log/$(date -u +%Y-%m)"
  mkdir -p "$BL" 2>/dev/null || true
  "$TOOLS/gates/karo-gate.sh" log gate-bypass claims-gate "$BL" "CLAIMS_OK: $CLAIMS_OK" 2>/dev/null || true
  printf 'claims-gate: BYPASSED (CLAIMS_OK) - %s\n  recorded in the bypass records (<common .git>/karo-records) - `make audit` lists it\n' "$CLAIMS_OK"
  exit 0
fi

# GUARD_EDIT_OK: feature 430 T04 (D4) - a delta holding nothing this gate judges, or a pass already stored for its exact content,
# is not judged again (`karo-gate push-gate`); a refusal is never stored, so nothing the gate would refuse is let through
if why="$("$TOOLS/gates/karo-gate.sh" push-gate skip claims 2>/dev/null)"; then printf '  %s\n' "$why"; exit 0; fi
# PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused
# PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides
OUT="$("$TOOLS/gates/karo-gate.sh" claims --root "$ROOT" gate 2>&1)"; rc=$?
[ -n "$OUT" ] && printf '%s\n' "$OUT" | grep -v 'REFUSED' | sed 's/^/  /'
[ "$rc" -eq 0 ] && { "$TOOLS/gates/karo-gate.sh" push-gate pass claims 2>/dev/null; exit 0; }

guard_log claims-gate blocked "$(printf '%s' "$OUT" | grep 'REFUSED' | head -c 400)" claims
printf '\n\033[1mCLAIMS GATE: research claims owed a check, a finding this delta introduced, or one to carry.\033[0m\n' >&2
printf 'The claims switch (.settings/switches.toml) is at %s: at report only an owed claim or a form problem refuses; at clean every open finding the claims report lists does too (feature 445).\n' "$("$TOOLS/gates/karo-gate.sh" switches state claims 2>/dev/null || echo "a state that make switches could not read")" >&2
printf '%s\n' "$OUT" | grep 'REFUSED' | sed 's/^claims-gate: REFUSED /  /' | head -40 >&2
n="$(printf '%s\n' "$OUT" | grep -c 'REFUSED')"
[ "$n" -gt 40 ] && printf '  ... and %s more (`make claims-owed`)\n' "$((n - 40))" >&2
printf '\nAn OWED claim: `make claims-bundle MODULE=<file>` (or OWED=1), dispatch `impl-drift` on the MANIFEST it prints, save\n' >&2
printf 'its reply to a file, then `make claims-checked BUNDLE=<dir> REPLY=<file>`. An INTRODUCED finding: fix the code or the\n' >&2
printf 'claim and re-check it. A CARRY (a page edit'"'"'s finding on unchanged code): `make claims-carry F=<n>` files it as an open\n' >&2
printf 'task of the feature being landed (of 405 when the delta holds no engine code), and the push goes ahead (feature 385 FR-013).\n' >&2
printf 'A claim past its round cap: `make\n' >&2
printf 'arbiter-ask SUBJECT=<id> WHY="<the rounds>" REVIEW=claims:<key>[;<key>]` - an accept is recorded as its verdict, no\n' >&2
printf 'escape needed (the GM 2026-10-24). CLAIMS_OK="<why>" discharges every\n' >&2
printf 'refusal, to the bypass records.\n\n' >&2
exit 1
