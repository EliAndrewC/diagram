#!/usr/bin/env bash
# test-l7r-gate.10.sh - the tenth shard of l7r-gate.sh's suite: THE COORDINATOR'S TREE COMPILES NO TOOL (497 T30, widened by the GM,
# 2026-12-24). A scratch checkout in the new shape - the coordinator's tree standing at staging, commits past develop's kept build - in
# which every command runs develop's copy; one line says so where that copy is older than the code there, by git; L7R_GATE_OWN_BUILD=1
# alone builds the tree's own, said and logged. And WHOSE SCRIPTS A REFRESH RUNS: develop's kept ones, whichever tree's call starts it.
# Two fake cargos: the tree's own answers `own`, the tools' `kept <VERSION>`.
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
cp "$ROOT/scripts/hooks/lib/"{tool-source,tool-refresh,tool-command,lld-path,build-slot,build-slot-pool,tool-store,put-back}.sh "$M/scripts/hooks/lib/"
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
gate() { L7R_GATE_TARGET="$TMP/target" "$C/scripts/gates/l7r-gate.sh" "$@" 2>"$TMP/err"; }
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
# behind <crate>: the line, for a command that crate runs
behind() { printf '%s' "l7r-gate: develop's l7r-gate, ${kept:0:10}, runs this; coordinator is ahead of it in rust/gate/crates/$1 or what that builds on, so it may misread data written for the newer code, until develop takes that; L7R_GATE_OWN_BUILD=1 builds and runs the tree's own"; }

# 1. every command of a tree two tool commits past the kept build, the ones that built the tree's own before 2026-12-24 among them
past
is "a brief runs develop's copy at once" "kept v1 builder-brief T1" "$(gate builder-brief T1)"
is "one line says it is behind the tree" "$(behind task)" "$(cat "$TMP/err")"
L7R_GATE_KEPT_SAID=1 gate builder-brief T1 > /dev/null; is "said once a make" "" "$(cat "$TMP/err")"
for c in "check x" "land --file-staged" "land --hand-in T1" "builder-done T1" "lane watchdog" "lane wait" "measure work-budget" "stamp x" "make-docs x" "switches x" "builder-new x" "builder-brief --newflag=1"; do
  # shellcheck disable=SC2086 # (each command's words, split on purpose)
  is "$c: develop's copy" "kept v1 $c" "$(gate $c)"
done
echo e > "$C/rust/gate/crates/core/lib.rs"; echo e > "$C/rust/gate/crates/core/new.rs"
is "an uncommitted edit and a new file: develop's copy" "kept v1 check x" "$(gate check x)"
past; commit mine rust/gate/crates/core/lib.rs mine
is "a tool commit neither staging nor develop holds: develop's copy" "kept v1 check x" "$(gate check x)"
is "L7R_GATE_STALE_OK and L7R_GATE_TOOLS change nothing" "kept v1 check x, kept v1 check x" "$(L7R_GATE_STALE_OK=1 gate check x), $(L7R_GATE_TOOLS=1 gate check x)"
sleep 1
is "nothing built for any of it, then or since" "0 no" "$(owns) $([ -e "$TOOLS/staging" ] && echo yes || echo no)"

# 2. the line is said where git can tell, and only there: by the command's crate and all that builds on (477 T74)
quiet() { # <label> <command word>...: nothing said
  local l=$1; shift; gate "$@" > /dev/null; is "$l: nothing said" "" "$(cat "$TMP/err")"
}
git -C "$C" checkout -qf --detach develop; git -C "$C" clean -qfd; quiet "at develop" check x
commit t1 specs/f/tasks.md t1; quiet "ahead by a spec alone" check x
commit t2 rust/gate/crates/lane/lib.rs t2; quiet "ahead in the lane crate, a check" check x
gate lane wait > /dev/null; is "ahead in the lane crate, a lane command: said" "$(behind lane)" "$(cat "$TMP/err")"
commit t3 rust/gate/crates/core/lib.rs "// a word"; git -C "$C" checkout -q --detach develop
commit t4 rust/gate/crates/core/lib.rs t4; gate check x > /dev/null
is "ahead in core, which checks builds on: said" "$(behind checks)" "$(cat "$TMP/err")"
L7R_GATE_HOOK=1 gate check x > /dev/null; is "a hook's query says nothing" "" "$(cat "$TMP/err")"
L7R_GATE_TOOLS=1 gate check x > /dev/null; is "nor a runner's" "" "$(cat "$TMP/err")"
quiet "nor a question of the layout" layout common

# 3. L7R_GATE_OWN_BUILD=1: the tree's own, said aloud and logged; the tree's next call is develop's again
past; mkdir -p "$TMP/log"
is "L7R_GATE_OWN_BUILD=1: the tree's own" "own check x" "$(L7R_GATE_OWN_BUILD=1 gate check x)"
is "said aloud" 1 "$(grep -c "^l7r-gate: L7R_GATE_OWN_BUILD=1: coordinator builds and runs its own l7r-gate, not develop's kept copy; logged as own-build" "$TMP/err")"
is "built once" 1 "$(owns)"
is "the next call: develop's copy, though the tree has a build" "kept v1 check x" "$(gate check x)"

# 4. every other tree that is no builder's compiles none either, the main checkout among them; a builder's is shard 6's
for k in land review tooling pages pages2; do
  git -C "$C" worktree add -q --detach "$M/.worktrees/$k" HEAD
  is "the $k tree: develop's copy" "kept v1 check x" "$(L7R_GATE_TARGET="$TMP/t-$k" "$M/.worktrees/$k/scripts/gates/l7r-gate.sh" check x 2>/dev/null)"
done
is "the main checkout: develop's copy" "kept v1 check x" "$(L7R_GATE_TARGET="$TMP/t-main" "$M/scripts/gates/l7r-gate.sh" check x 2>/dev/null)"
is "none of them built" 1 "$(owns)"

# 5. none kept and develop does not build: refused with one line, nothing compiled; a hook's query is skipped
w="$M/.worktrees/dw"; git -C "$C" worktree add -q "$w" develop; : > "$w/BREAK"; git -C "$w" add -A; git -C "$w" commit -qm break
cp -a "$TOOLS" "$TMP/tools-was"; rm -rf "$TOOLS"/good*
gate check x > /dev/null; rc=$?
is "none kept: refused, the copy to run named" "1 l7r-gate.sh: refused - coordinator compiles no l7r-gate: it runs develop's kept copy, $TOOLS/good/l7r-gate, and none is there (why: $TOOLS/build.log; mend it on develop, whose next refresh builds it); L7R_GATE_OWN_BUILD=1 builds and runs the tree's own" \
  "$rc $(tail -n 1 "$TMP/err")"
rm -f "$TMP/target/tool/l7r-gate"; L7R_GATE_HOOK=1 gate check x > /dev/null; is "a hook's query: skipped" 75 "$?"
is "nothing compiled for either" 1 "$(owns)"
rm -rf "$TOOLS"; mv "$TMP/tools-was" "$TOOLS"; rm "$w/BREAK"

# 6. THE REFRESH RUNS DEVELOP'S KEPT SCRIPTS, whichever tree's call starts it: a tree that lacks a library its own copy needs stamped
# develop's da1aba9e79 failed (2026-12-24)
echo v2 > "$w/VERSION"; git -C "$w" add -A; git -C "$w" commit -qm v2; v2=$(git -C "$C" rev-parse develop)
mkdir -p "$TOOLS/good.$kept/scripts/hooks"; cp -r "$ROOT/scripts/hooks/lib" "$TOOLS/good.$kept/scripts/hooks/"; echo "$M" > "$TOOLS/good.$kept/main-checkout"
rm "$M/.worktrees/land/scripts/hooks/lib/tool-store.sh" "$C/scripts/hooks/lib/tool-store.sh"
L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 L7R_GATE_TARGET="$TMP/t-land" "$M/.worktrees/land/scripts/gates/l7r-gate.sh" > /dev/null 2>&1
is "a call of a tree that lacks a library: develop's new tip built all the same" "$v2 no" "$(cat "$TOOLS/good/commit") $([ -e "$TOOLS/failed" ] && echo failed || echo no)"

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.10.sh: all passed"
exit "$FAILED"
