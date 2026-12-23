#!/usr/bin/env bash
# test-l7r-gate.10.sh - the tenth shard of l7r-gate.sh's suite: A COMMAND OF THE COORDINATOR'S TREE WAITS FOR NO BUILD (497 T30). A
# scratch checkout in the new shape - the coordinator's tree standing at staging, two commits past develop's kept build - whose briefs
# and filings run the newest kept build its HEAD holds, one line naming it, while the matching build is made detached; each case where
# the older tool would be wrong builds the tree's own, as before. Two fake cargos: the tree's own answers `own`, the tools' `kept <VERSION>`.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_HOOK L7R_GATE_STARTED L7R_GATE_KEPT L7R_GATE_KEPT_SAID L7R_GATE_OWN_BUILD

M="$TMP/main"; G="$M/rust/gate"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$G/src" "$G/crates/task/src" "$G/crates/land/src/land" "$G/crates/checks/src/checks" "$G/crates/core" "$M/rust/guard" "$M/docs/settings"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"{tool-source,tool-refresh,lld-path,build-slot,tool-store}.sh "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo v1 > "$M/VERSION"; echo a > "$M/rust/guard/lib.rs"; echo a > "$G/crates/core/lib.rs"
echo 'Some("builder-brief" | "builder-done" | "tick") Some("land") Some("check") Some("switches") "lane" "wait" "watchdog" "measure" "task-time" "work-budget" "stamp" "make-docs"' > "$G/src/lib.rs"; : > "$G/Cargo.toml"
for c in task land checks lane measure tree cohort ci; do mkdir -p "$G/crates/$c"; printf '[dependencies]\nk = { path = "../core" }\n' > "$G/crates/$c/Cargo.toml"; done
echo '"builder-brief" "--since"' > "$G/crates/task/src/lib.rs"; echo '"--file-staged" "--hand-in"' > "$G/crates/land/src/land.rs"
echo a > "$G/crates/land/src/land/process_refs.rs"; echo a > "$G/crates/checks/src/checks/process_idents.rs"
printf 'builder-brief:\n\t@"scripts/gates/l7r-gate.sh" builder-brief "$(T)"\nfile-staged:\n\t@MSG= $(LAND_RUN) --file-staged\n' > "$M/Makefile"
printf '{\n  "hand-in-base": {\n    "state": "staged",\n    "why": "t"\n  }\n}\n' > "$M/docs/settings/switches.json"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base && git -C "$M" branch develop && git -C "$M" branch staging
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; git -C "$M" worktree add -q --detach "$C"
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$C" > "$M/.git/builder-pool.json"
cat > "$TMP/cargo-own" <<'SH'
#!/usr/bin/env bash
echo own >> "$CALLS"; mkdir -p "$CARGO_TARGET_DIR/tool"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "own $*"\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
SH
cat > "$TMP/cargo-tools" <<'SH'
#!/usr/bin/env bash
v=$(cat VERSION); echo "$v" >> "$CALLS.tools"; [ -e BREAK ] && exit 101
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in l7r-guard l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "kept %s $*"\n' "$v" > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
SH
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
export L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_CARGO="$TMP/cargo-tools" CALLS="$TMP/calls" L7R_GATE_CARGO="$TMP/cargo-own"
gate() { L7R_GATE_TARGET="$TMP/target" "$C/scripts/gates/l7r-gate.sh" "$@" 2>"$TMP/err" 7>&-; }
owns() { if [ -e "$CALLS" ]; then wc -l < "$CALLS" | tr -d ' '; else echo 0; fi; }
# commit <version> [<file> <text>]: a commit in the coordinator's tree
commit() { echo "$1" > "$C/VERSION"; [ -n "${2:-}" ] && { mkdir -p "$(dirname "$C/$2")"; echo "$3" > "$C/$2"; }; git -C "$C" add -A; git -C "$C" commit -qm "$1"; }
staging_here() { git -C "$C" update-ref refs/heads/staging HEAD; }
# past [<file> <text>]: the coordinator's tree afresh, its own build gone, at a staging two commits past the kept build - the task's
# crate and the crate beneath it moved, then <file> - and a filing atop it
past() {
  git -C "$C" checkout -qf --detach develop; git -C "$C" clean -qfd; rm -rf "$TMP/target" "$CALLS"
  commit s1 rust/gate/crates/core/lib.rs "s$((n += 1))"; commit s2 "${1:-rust/guard/lib.rs}" "${2:-s$n}"; staging_here
  commit filing specs/f/tasks.md "t$n"
}
n=0
L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 gate > /dev/null  # develop's kept build: the runners' query waits for it
kept=$(git -C "$C" rev-parse develop)
# staging's own look held off: its build is "being made" until the lock is let go
mkdir -p "$TOOLS/staging"; exec 7> "$TOOLS/staging/lock"; flock 7
line="l7r-gate: this command runs the kept build ${kept:0:10}, older than this tree's tools, while theirs is built; L7R_GATE_OWN_BUILD=1 builds and runs the tree's own (497 T30)"

# 1. a tree two tool commits past its kept build
past
is "a brief runs the kept build at once" "kept v1 builder-brief T1" "$(gate builder-brief T1)"
is "one line names it" "$line" "$(cat "$TMP/err")"
is "a filing runs it too" "kept v1 land --file-staged" "$(gate land --file-staged)"
is "and a tick" "kept v1 tick T1" "$(gate tick T1)"
L7R_GATE_KEPT_SAID=1 gate builder-brief T1 > /dev/null; is "said once a make" "" "$(cat "$TMP/err")"
is "and what coordinates or reports: the lane's words" "kept v1 lane wait" "$(gate lane wait)"
is "the watchdog's stop" "kept v1 lane watchdog stop" "$(gate lane watchdog stop)"
is "a figure" "kept v1 measure task-time" "$(gate measure task-time)"
is "a setting" "kept v1 switches x" "$(gate switches x)"
is "no build waited on" 0 "$(owns)"

# 2. the newest kept build the HEAD holds, never one of a commit it lacks
old=$(git -C "$C" rev-parse HEAD~1); cp -r "$TOOLS/good.$kept" "$TOOLS/good.$old"; echo "$old" > "$TOOLS/good.$old/commit"
sed -i 's/kept v1/kept newer/' "$TOOLS/good.$old/l7r-gate"; touch -d '-1 hour' "$TOOLS/good.$old"
commit s3 rust/gate/crates/core/lib.rs newest; staging_here
is "the newest commit's build, whenever it was made" "kept newer builder-brief T1" "$(gate builder-brief T1)"
past
is "a kept build of a commit the HEAD lacks is passed over" "kept v1 builder-brief T1" "$(gate builder-brief T1)"
rm -rf "$TOOLS/good.$old"

# 3. the cases where the older tool would be wrong build the tree's own
own() { # <label> <command word>...
  local l=$1; shift; is "$l: its own" "own $*" "$(gate "$@")"
}
past; own "a check, which judges the tree's records (477 T72)" check x
past; own "a hand-in, whose work may change a writer (497 T20)" land --hand-in T1
past; own "a hand-in by its other word" builder-done T1
past; own "the watchdog, which runs on for hours" lane watchdog
past; own "a measure verb that judges" measure work-budget
past; own "a key a verdict is kept by" stamp x
past; own "a writer of a record the checks compare" make-docs x
past; echo e > "$C/rust/gate/crates/core/lib.rs"; own "an uncommitted edit of a tool" builder-brief T1
past; echo e > "$C/rust/gate/crates/core/new.rs"; own "a new untracked tool file" builder-brief T1
past; commit mine rust/gate/crates/core/lib.rs mine; own "a tool commit neither staging nor develop holds" builder-brief T1
past rust/gate/src/lib.rs 'Some("builder-new")'; own "a command the older build does not know" builder-new x
past rust/gate/src/lib.rs '"lane" "newverb"'; own "a second word the older build does not know" lane newverb
past; own "a flag the older build does not know" builder-brief --newflag=1
past Makefile "$(sed 's/"$(T)"/"$(T)" "$(NEW)"/' "$M/Makefile")"; own "a command whose recipe calls it another way now" builder-brief T1
past rust/gate/crates/process_checks/src/checks/process_idents.rs new; own "a filing, the generated lists' writer changed" land --file-staged
is "a brief beside it, which writes none: the kept build" "kept v1 builder-brief T1" "$(rm -rf "$TMP/target"; gate builder-brief T1)"
past; export L7R_GATE_OWN_BUILD=1; own "L7R_GATE_OWN_BUILD=1" builder-brief T1; unset L7R_GATE_OWN_BUILD

# every command the gate dispatches today is on one list: `tools_older_key`'s, or the ones that build, here with that function's reasons;
# its commands are each area program's `VERBS` and l7r-gate's own (`lane_verb`), since the split into one program per area (499 T38)
verbs() {
  { awk '/^pub const VERBS/ { on = 1 } on { print } on && /\];/ { on = 0 }' "$ROOT"/rust/gate/programs/*/src/lib.rs; sed -n "/^fn lane_verb/,/^}/p" "$ROOT/rust/gate/src/lib.rs"; } \
    | sed "s|//.*||" | grep -oE "\"[a-z][a-z-]+\"" | tr -d "\"" | sort -u
}
builds=" lane-step rust check plan claims impl-check record registry reviews gm-review arbiter ci cohort preflight push-gate push-checks close-check checks-close pool stamp delta content-ids coverage-exempt diff-run work-budget-bundle make-docs claim patch budget-change tunables research-backlog trial-start trial-review builder-done land "
sorted() { # the commands on neither list, or on both
  . "$ROOT/scripts/hooks/lib/tool-source.sh"; local c on
  for c in $(verbs); do
    on=0; tools_older_key "$c" x && on=1; case $builds in *" $c "*) on=$((on + 1)) ;; esac; [ "$on" = 1 ] || printf "%s:%s " "$c" "$on"
  done
}
is "each command of the dispatch is sorted: an older build may answer it, or it builds (a new one: name it in tools_older_key or here)" "" "$(sorted)"
is "the dispatch was read" yes "$([ "$(verbs | wc -l)" -gt 40 ] && echo yes)"

# 4. the matching build is made detached: staging's, where the tree's tools are its tip's; the tree's own where they are no tip's
past; gate builder-brief T1 > /dev/null; exec 7>&-
gate builder-brief T1 > /dev/null
for _ in $(seq 100); do [ "$(sed -n 1p "$TOOLS/staging/at" 2>/dev/null)" = "$(git -C "$C" rev-parse staging)" ] && break; sleep 0.1; done
is "then staging's kept build, the same code, with no word" "kept s2 builder-brief T1 " "$(gate builder-brief T1) $(cat "$TMP/err")"
is "a check runs it too" "kept s2 check x" "$(gate check x)"
is "no build of the tree's own" 0 "$(owns)"
exec 7> "$TOOLS/staging/lock"; flock 7
past; git -C "$C" branch -qf ahead HEAD; commit s9 rust/gate/crates/core/lib.rs ahead; staging_here; git -C "$C" checkout -q --detach ahead
is "a tree behind staging's tip: the kept build meanwhile" "kept v1 builder-brief T1" "$(gate builder-brief T1)"
for _ in $(seq 100); do [ -s "$TMP/target/tool/l7r-gate.build.json" ] && flock -n "$TMP/target/tool/.gate-detached.lock" true && break; sleep 0.1; done
is "its own build made detached answers next" "own builder-brief T1 1" "$(gate builder-brief T1) $(owns)"
exec 7>&-

# 5. staging's tools that do not build: the tree's own, whose refusal names the fault
past BREAK x
(cd "$C" && HOME="$TMP" setsid -w flock "$TOOLS/staging/lock" bash "$C/scripts/hooks/lib/tool-source.sh" staging "$C") > /dev/null 2>&1
is "staging's build marked failed" failed "$(sed -n 2p "$TOOLS/staging/at")"
own "staging's tools do not build" builder-brief T1

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.10.sh: all passed"
exit "$FAILED"
