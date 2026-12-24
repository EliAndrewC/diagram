#!/usr/bin/env bash
# test-l7r-gate.6.sh - the sixth shard of l7r-gate.sh's suite: A POOL TREE THAT DID NOT EDIT THE TOOLS RUNS THEIR SHARED BUILD (feature
# 461 T213; scripts/hooks/lib/tool-source.sh's `tools_same`). A scratch checkout in the new shape (476 T69: the coordinator's tree under
# its `.worktrees/`, the registry naming it) with the tools on (`staged`, a good build of develop) and a builder's tree at develop
# beside it, with two fake cargos - the tree's own build answers `own`, a builder's cheap one (the dev profile) `cheap`, the tools' `develop
# <VERSION>` - so a tree that matches runs the shared one, a lane's tree whose tool sources differ its own, and a builder's a kept one.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_KEPT L7R_GATE_KEPT_SAID L7R_GATE_OWN_BUILD

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate/crates/core" "$M/rust/gate/crates/checks" "$M/rust/gate/crates/lane" "$M/rust/gate/crates/rustc" "$M/rust/guard" "$M/docs/settings" "$M/docs"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$ROOT/scripts/hooks/lib/tool-store.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo v1 > "$M/VERSION"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
echo a > "$M/rust/gate/crates/core/lib.rs"; echo a > "$M/docs/x.md"
for k in checks lane rustc; do echo a > "$M/rust/gate/crates/$k/lib.rs"; done
# the manifests the switch home walks for a command's dependency closure (477 T74): checks builds on core, core on the guard's shared
# crate (the table form too); lane is only a dev-dependency of checks, not in the binary
mkdir -p "$M/rust/guard/shared"; echo a > "$M/rust/guard/shared/lib.rs"; : > "$M/rust/guard/shared/Cargo.toml"
printf '[package]\nname = "c"\n\n[dependencies]\nl7r_gate_core = { path = "../core" }\n\n[dev-dependencies]\nl7r_gate_lane = { path = "../lane" }\n' \
  > "$M/rust/gate/crates/checks/Cargo.toml"
printf '[package]\nname = "k"\n\n[dependencies.l7r_shared]\npath = "../../../guard/shared"\n' > "$M/rust/gate/crates/core/Cargo.toml"
printf '{\n  "hand-in-base": {\n    "state": "staged",\n    "why": "t"\n  }\n}\n' > "$M/docs/settings/switches.json"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base && git -C "$M" branch develop
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; L="$M/.worktrees/b1"
git -C "$M" worktree add -q --detach "$C"
# the registry as the pool writes it (serde_json, pretty): the builder's tree, then the coordinator's
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "476",\n      "tasks": [\n        "T69"\n      ],\n      "since": "t"\n    },\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$L" "$C" > "$M/.git/builder-pool.json"
# develop <version> [<file> <text>]: develop moved one commit, its VERSION <version>, and <file> (a tool source) rewritten where named
develop() {
  local w="$M/.worktrees/dw"; rm -rf "$w"; git -C "$C" worktree add -q "$w" develop 2>/dev/null
  echo "$1" > "$w/VERSION"; [ -n "${2:-}" ] && echo "$3" > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q -m "$1"; git -C "$C" worktree remove --force "$w"
}
cat > "$TMP/cargo-own" <<'EOF'
#!/usr/bin/env bash
echo own >> "$OWN_CALLS"
d=tool said=own; case "$*" in *"--profile dev"*) d=debug said=cheap ;; esac
mkdir -p "$CARGO_TARGET_DIR/$d"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "%s $*"\n' "$said" > "$CARGO_TARGET_DIR/$d/$b"; chmod +x "$CARGO_TARGET_DIR/$d/$b"; done
EOF
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
v=$(cat VERSION); echo "$v" >> "$OWN_CALLS.tools"
[ -e BREAK ] && exit 101
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "develop %s guard"\n' "$v" > "$CARGO_TARGET_DIR/tool/l7r-guard"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\ncase " $* " in *" handed "*) echo "$L7R_GATE_KEPT|$L7R_GATE_TREE|$L7R_GATE_BUILD"; exit ;; *" fresh "*) echo "fresh=$L7R_GATE_FRESH"; exit ;; esac\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
export L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_CARGO="$TMP/cargo-tools" OWN_CALLS="$TMP/own-calls" \
  L7R_GATE_TARGET="$TMP/own-target" L7R_GATE_CARGO="$TMP/cargo-own"
refresh() { L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 "$C/scripts/gates/l7r-gate.sh" > /dev/null 2>&1; }  # the runners' query: waits
# tree [<rev>]: the builder's tree afresh at <rev> (develop), its own target empty, as a handout leaves it
tree() {
  git -C "$C" worktree remove --force "$L" 2>/dev/null; rm -rf "$L" "$TMP/b1-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$L" "${1:-develop}" 2>/dev/null
}
# roled <role> [<rev>]: `tree` as the tree of a role, the lane's or a review's, until `pooled`
roled() { git -C "$C" worktree remove --force "$L" 2>/dev/null; L="$M/.worktrees/$1"; tree "${2:-develop}"; }
pooled() { git -C "$C" worktree remove --force "$L" 2>/dev/null; L="$M/.worktrees/b1"; }
lgate() { L7R_GATE_TARGET="${LT:-$TMP/b1-target}" "$L/scripts/gates/l7r-gate.sh" "$@" 2>/dev/null; }
owns() { { wc -l < "$OWN_CALLS"; } 2>/dev/null | tr -d ' ' || echo 0; }
refresh
dev1=$(git -C "$C" rev-parse develop)

# 1. a tree at develop, its tool sources as the good build's: the shared build, no build of its own, for both tools
tree
is "matching tree: the shared l7r-gate" "develop v1 l7r-gate x" "$(lgate x)"
is "matching tree: the shared l7r-rust" "develop v1 l7r-rust y" "$(lgate rust y)"
is "matching tree: no build of its own" 0 "$(owns)"
is "matching tree: the answer is kept against the commit it matched" "$dev1" "$(cat "$TMP/b1-target/tool/.tools-same.l7r-gate" 2>/dev/null)"
# an edit outside the tools' sources does not matter
echo b > "$L/docs/x.md"
is "a docs edit: still shared" "develop v1 l7r-gate x" "$(lgate x)"

# 2. each way the sources of the lane's tree differ keeps its own build; a builder's runs the kept one, whatever it edited (the GM,
# 2026-12-23: "Unless we are modifying the code for a tool itself, we do not rebuild the tool in a builder")
for f in rust/gate/lib.rs rust/gate/crates/core/lib.rs rust/guard/lib.rs rust/guard/shared/lib.rs rust/gate/new.rs rust/Cargo.lock; do
  tree; echo b > "$L/$f"
  is "a builder's edit of $f: the kept build, none its own" "develop v1 l7r-gate x 0" "$(lgate x) $(owns)"
  git -C "$L" add -A; git -C "$L" commit -qm own
  is "and once committed" "develop v1 l7r-gate x 0" "$(lgate x) $(owns)"
done
roled land; lgate x > /dev/null; echo b > "$L/rust/gate/lib.rs"
is "an uncommitted gate edit (after a kept match): its own" "own x" "$(lgate x)"
tree; echo b > "$L/rust/guard/lib.rs"
is "an uncommitted guard edit: its own" "own x" "$(lgate x)"
tree; echo n > "$L/rust/gate/new.rs"
is "a new untracked gate file: its own" "own x" "$(lgate x)"
tree; echo b > "$L/rust/Cargo.lock"; git -C "$L" commit -qam lock
is "a committed workspace change: its own" "own x" "$(lgate x)"
tree; echo b > "$L/rust/gate/lib.rs"
is "l7r-rust's sources are its own: a gate-only edit outside them still shares l7r-rust" "develop v1 l7r-rust y" "$(lgate rust y)"
pooled; tree; echo b > "$L/rust/gate/crates/core/lib.rs"
is "an edit of l7r-rust's own sources: the kept l7r-rust, none built" "develop v1 l7r-rust y 0" "$(lgate rust y) $(owns)"
roled land; echo b > "$L/rust/gate/crates/core/lib.rs"
is "the lane's tree, an edit of l7r-rust's own sources: its own l7r-rust" "own y" "$(lgate rust y)"
pooled

# 3. develop moves: a tree at the new tip whose tools did not change shares the new build; a tree left at the old tip, when the tools
# did change, shares the build kept from before
develop v2
refresh; tree
is "develop moved, tools unchanged: the new build" "develop v2 l7r-gate x" "$(lgate x)"
tree "$dev1"
is "a tree at the old tip, tools unchanged since: the new build" "develop v2 l7r-gate x" "$(lgate x)"
dev2=$(git -C "$C" rev-parse develop)
develop v3 rust/gate/lib.rs c
refresh; tree "$dev2"
is "a tree behind a tools change: the build kept from before" "develop v2 l7r-gate x" "$(lgate x)"
roled land "$dev1"; echo z > "$L/rust/gate/lib.rs"
is "a lane's tree matching no kept build: its own" "own x" "$(lgate x)"
pooled

# the kept builds (L7R_TOOLS_KEEP, a GUESS knob): a tree two tool changes behind still shares while its build is among them; past
# them the oldest goes
dev3=$(git -C "$C" rev-parse develop)
develop v4 rust/gate/lib.rs d; refresh; dev4=$(git -C "$C" rev-parse develop); tree "$dev2"
is "two tools changes behind, its build kept: shared" "develop v2 l7r-gate x" "$(lgate x)"
# (the builder's tree removed first: a tree standing at a build keeps it, 3b; the checkout's and the coordinator's HEADs, at dev1,
# keep dev1's)
git -C "$C" worktree remove --force "$L"
L7R_TOOLS_KEEP=2 develop v5 rust/gate/lib.rs e; L7R_TOOLS_KEEP=2 refresh
is "the kept builds: the newest two, at L7R_TOOLS_KEEP=2, and the checkout's and coordinator's HEAD's" "$(printf '%s\n' "$dev1" "$dev4" "$(git -C "$C" rev-parse develop)" | sort)" \
  "$(ls -d "$TOOLS"/good.*/ | sed 's|.*/good\.||; s|/$||' | sort)"
roled land "$dev3"
is "a lane's tree past the kept builds: its own" "own x" "$(lgate x)"
pooled

# 3b. A BUILD A LIVE TREE NAMES OUTLASTS THE KEPT BUILDS (461 T217): a tree's `.tools-same.*` stamp, under its own target
# (L7R_TOOLS_TARGETS/<the tree's name>), and a tree's HEAD each keep the build they name past L7R_TOOLS_KEEP; a removed tree's
# stamp keeps nothing
export L7R_TOOLS_TARGETS="$TMP/targets"
dev5=$(git -C "$C" rev-parse develop)
tree; echo b > "$L/docs/x.md"; git -C "$L" commit -qam docs   # HEAD names no build, its tool sources dev5's
is "a tree past develop by a docs commit: shared" "develop v5 l7r-gate x" "$(LT="$TMP/targets/b1" lgate x)"
is "its stamp names develop's build" "$dev5" "$(cat "$TMP/targets/b1/tool/.tools-same.l7r-gate" 2>/dev/null)"
git -C "$C" worktree add -q --detach "$M/.worktrees/b2" "$dev5" 2>/dev/null   # HEAD names dev5's build; no stamp
L7R_TOOLS_KEEP=2 develop v6 rust/gate/lib.rs f; L7R_TOOLS_KEEP=2 refresh
dev6=$(git -C "$C" rev-parse develop)
git -C "$C" worktree remove --force "$M/.worktrees/b2"; git -C "$C" worktree add -q --detach "$M/.worktrees/b2" "$dev6" 2>/dev/null
L7R_TOOLS_KEEP=2 develop v7 rust/gate/lib.rs g; L7R_TOOLS_KEEP=2 refresh
L7R_TOOLS_KEEP=2 develop v8 rust/gate/lib.rs h; L7R_TOOLS_KEEP=2 refresh
is "a build a live tree's stamp names: kept past L7R_TOOLS_KEEP=2" yes "$([ -d "$TOOLS/good.$dev5" ] && echo yes)"
is "a build a live tree's HEAD names: kept past L7R_TOOLS_KEEP=2" yes "$([ -d "$TOOLS/good.$dev6" ] && echo yes)"
is "the stamped tree, three tools changes on: still shared" "develop v5 l7r-gate x" "$(LT="$TMP/targets/b1" lgate x)"
is "the stamped tree: no build of its own" 0 "$(owns)"
git -C "$C" worktree remove --force "$L"; git -C "$C" worktree remove --force "$M/.worktrees/b2"
L7R_TOOLS_KEEP=2 develop v9 rust/gate/lib.rs i; L7R_TOOLS_KEEP=2 refresh
is "a removed tree's stamp and HEAD keep nothing: the newest two and the checkout's and coordinator's HEAD's" 3 "$(ls -d "$TOOLS"/good.*/ | wc -l | tr -d ' ')"
is "a removed tree's stamped build: gone" no "$([ -d "$TOOLS/good.$dev5" ] && echo yes || echo no)"
unset L7R_TOOLS_TARGETS

# 4. HOOKS-TEST'S PRINT-FRESH (461 T215): a matching tree names the shared build, so its run builds no l7r-gate of its own, and a call
# handed that name (L7R_GATE_FRESH) runs it unwalked, writing the walk's roots as the recorder's c-tree lines, as one naming the tree's
# own build does; a tree that edited a tool source still names its own
tree
shared="$TOOLS/good.$(git -C "$C" rev-parse develop)/l7r-gate"
is "print-fresh in a matching tree: the shared build's binary" "$shared" "$(L7R_GATE_PRINT_FRESH=1 lgate)"
is "print-fresh in a matching tree: no build of its own" 0 "$(owns)"
echo b > "$L/rust/gate/lib.rs"
is "a call handed the shared build: run unwalked (no build though a source moved)" "develop v9 l7r-gate x" \
  "$(L7R_GATE_FRESH="$shared" L7R_TEST_DEP_LOG="$TMP/dep.log" L7R_TEST_DEP_FILE=s.sh lgate x)"
is "a call handed the shared build: no build of its own" 0 "$(owns)"
is "a call handed the shared build: the walk's roots as c-tree lines" "$(printf 's.sh\tc-tree\t%s' "$L/rust/gate")" \
  "$(grep -F "$L/rust/gate" "$TMP/dep.log" | head -1)"
is "a call handed a binary under no kept build: walks, and runs the kept one" "develop v9 l7r-gate x 0" \
  "$(L7R_GATE_FRESH="$TMP/elsewhere/good.x/l7r-gate" lgate x) $(owns)"
# A BUILDER'S OWN BUILD IS THE CHEAP ONE, of a name nothing stores, adopts or shares
is "print-fresh in a builder's tree that edited a tool source: its cheap binary" "$TMP/b1-target/cheap/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 lgate)"
is "built once, asked twice; none at the tool profile's place or in the store" "$TMP/b1-target/cheap/l7r-gate 1 no 0" \
  "$(L7R_GATE_PRINT_FRESH=1 lgate) $(owns) $([ -e "$TMP/b1-target/tool/l7r-gate" ] && echo yes || echo no) $(grep -lx 'echo "cheap $\*"' "$TOOLS"/store/*/* "$TOOLS"/good.*/* 2>/dev/null | wc -l)"
is "the run it names (L7R_GATE_FRESH) runs it" "cheap x 1" "$(L7R_GATE_FRESH="$TMP/b1-target/cheap/l7r-gate" lgate x) $(owns)"
roled land; echo b > "$L/rust/gate/lib.rs"
is "print-fresh in a lane's tree that edited a tool source: its own binary" "$TMP/b1-target/tool/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 lgate)"
tree
printf '{\n  "hand-in-base": {\n    "state": "origin",\n    "why": "t"\n  }\n}\n' > "$C/docs/settings/switches.json"
is "origin: its own" "own x" "$(lgate x)"

# 5. THE LAYOUT COMMAND RUNS THROUGH THIS WRAPPER (463 T070): `layout <name>` reaches the binary as any subcommand does, and a `layout`
# asked from inside a layout call's own wrapper - a sourced library asking it before the exec - is refused at once, not run again
# forever. A scratch copy of the wrapper whose tool-source library asks `layout` the way a careless edit would.
is "layout: reaches the binary with its words" "own layout role-tree b1" "$(lgate layout role-tree b1)"
P=$TMP/loop; mkdir -p "$P/scripts/gates" "$P/scripts/hooks/lib"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$P/scripts/gates/"; cp "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$ROOT/scripts/hooks/lib/tool-store.sh" "$P/scripts/hooks/lib/"
cat > "$P/scripts/hooks/lib/tool-source.sh" <<'LIB'
tools_at() { echo ask >> "$LOOP_CALLS"; "$HERE/l7r-gate.sh" layout shape > /dev/null 2>> "$LOOP_ERR"; }
tools_clone_of() { TOOLS_CLONE=; }
LIB
out=$(LOOP_CALLS="$TMP/loop-calls" LOOP_ERR="$TMP/loop-err" L7R_GATE_TARGET="$TMP/loop-target" timeout 30 "$P/scripts/gates/l7r-gate.sh" x 2>/dev/null)
is "a library that asks layout inside the wrapper: the call still ends and answers" "own x" "$out"
# each sourcing asks once (the wrapper sources the library in two places), each nested ask refused: a handful, not thousands
is "a library that asks layout inside the wrapper: a few asks, bounded" yes "$([ "$(wc -l < "$TMP/loop-calls" 2>/dev/null)" -le 4 ] && echo yes)"
is "the refusal names the loop" yes "$(grep -q "asked from inside a layout call's own wrapper" "$TMP/loop-err" 2>/dev/null && echo yes)"
# a marker whose wrapper has exec'd or ended (a detached child asking later) is no loop
is "a stale marker: answered" "own layout shape" "$(L7R_GATE_IN_LAYOUT=999999999 lgate layout shape)"

# 6. THE SWITCH HOME JUDGES WITH THE BUILD OF WHAT IT HAS CHECKED OUT (477 T72): the coordinator's tree runs develop's tools build,
# but where its checkout's crate of the command differs from that build's commit, the tree's own build runs it - on 2026-12-07 a
# `check process-idents` there at staging printed 8 false problems, develop's reader judging staging's re-keyed baseline (479 T30).
# A command whose crate matches, and a runner's call (L7R_GATE_TOOLS), still run the tools.
printf '{\n  "hand-in-base": {\n    "state": "staged",\n    "why": "t"\n  }\n}\n' > "$C/docs/settings/switches.json"
develop v10; refresh
git -C "$C" checkout -q --detach develop
cgate() { L7R_GATE_TARGET="$TMP/c-target" "$C/scripts/gates/l7r-gate.sh" "$@" 2>/dev/null; }
is "switch home at develop: a check runs the tools" "develop v10 l7r-gate check x" "$(cgate check x)"
echo c > "$C/rust/gate/crates/checks/lib.rs"; git -C "$C" commit -qm staging -- rust/gate/crates/checks/lib.rs
is "switch home past develop in the checks crate: a check runs its own build" "own check x" "$(cgate check x)"
is "switch home past develop in the checks crate: a lane command, its crate develop's, runs the tools" "develop v10 l7r-gate lane x" \
  "$(cgate lane x)"
is "switch home past develop in the checks crate: a runner's call runs the tools" "develop v10 l7r-gate check x" \
  "$(L7R_GATE_TOOLS=1 cgate check x)"
is "switch home: l7r-rust's crate develop's, the tools" "develop v10 l7r-rust y" "$(cgate rust y)"
echo d > "$C/rust/gate/crates/rustc/lib.rs"
is "switch home: an uncommitted edit of l7r-rust's crate, its own" "own y" "$(cgate rust y)"
git -C "$C" checkout -q -- rust/gate/crates/rustc/lib.rs; echo n > "$C/rust/gate/crates/lane/new.rs"
is "switch home: a new untracked file in the lane crate, its own" "own lane x" "$(cgate lane x)"
rm -f "$C/rust/gate/crates/lane/new.rs"; git -C "$C" checkout -q --detach develop
is "switch home back at develop: the tools again" "develop v10 l7r-gate check x" "$(cgate check x)"

# 7. THE COMMAND'S CRATES ARE ITS DEPENDENCY CLOSURE (477 T74): a change in a crate the command's crate builds on - core, or the
# guard's shared crate core builds on - is staging's reader too, so the tree's own build runs it; a dev-dependency is not in the
# binary, and `plan` runs the checks crate's lint as well as its own.
echo c > "$C/rust/gate/crates/core/lib.rs"
is "switch home: a check over an edited core (its dependency), its own" "own check x" "$(cgate check x)"
is "switch home: an edited core, the lane command's crate builds on none of it, the tools" "develop v10 l7r-gate lane x" "$(cgate lane x)"
git -C "$C" checkout -q -- rust/gate/crates/core/lib.rs
is "switch home: core put back, the tools again" "develop v10 l7r-gate check x" "$(cgate check x)"
echo c > "$C/rust/guard/shared/lib.rs"; git -C "$C" commit -qm staging -- rust/guard/shared/lib.rs
is "switch home: the guard's shared crate committed past develop, two steps down, its own" "own check x" "$(cgate check x)"
git -C "$C" checkout -q --detach develop
echo n > "$C/rust/gate/crates/lane/new.rs"
is "switch home: a change in a dev-dependency alone, the tools" "develop v10 l7r-gate check x" "$(cgate check x)"
rm -f "$C/rust/gate/crates/lane/new.rs"; echo c > "$C/rust/gate/crates/checks/lib.rs"
is "switch home: plan over an edited checks crate (its lint), its own" "own plan x" "$(cgate plan x)"
git -C "$C" checkout -q -- rust/gate/crates/checks/lib.rs
is "switch home: all put back, the tools" "develop v10 l7r-gate check x" "$(cgate check x)"
is "the match keeps the closure walked, the dev-dependency left out" "checks core shared" \
  "$(tail -n +2 "$TMP/c-target/tool/.tools-home.checks" | sed 's|.*/||' | tr '\n' ' ' | sed 's/ $//')"
is "a kept match answers again with no walk" "develop v10 l7r-gate check x" "$(cgate check x)"


# 8. THE SWITCH HOME'S OWN BUILD STANDS WHILE THE COMMAND'S CLOSURE DOES (477 T353): past develop in the checks crate, the tree's own
# build runs a check; a later commit touching only the lane crate (no part of a check's closure) makes that build older than the
# sources, but it was built from a commit holding the whole closure, so it runs again with no build - where every such move rebuilt it
# (66 to 90 s on 2026-12-10). A move inside the closure, an uncommitted edit there, or a build made over uncommitted sources builds again.
git -C "$C" checkout -q --detach develop
echo e > "$C/rust/gate/crates/checks/lib.rs"; git -C "$C" commit -qm staging2 -- rust/gate/crates/checks/lib.rs
before=$(owns); is "own build past develop: a check runs it" "own check x" "$(cgate check x)"
is "own build past develop: built once" 1 "$(( $(owns) - before ))"
sleep 1; echo e > "$C/rust/gate/crates/lane/lib.rs"; git -C "$C" commit -qm lane-only -- rust/gate/crates/lane/lib.rs
before=$(owns); is "a move outside the check's closure: its own build runs" "own check x" "$(cgate check x)"
is "a move outside the check's closure: no build" 0 "$(( $(owns) - before ))"
is "a move outside the check's closure: no build, kept" 0 "$(( $(cgate check x >/dev/null; owns) - before ))"
sleep 1; echo f > "$C/rust/guard/shared/lib.rs"; git -C "$C" commit -qm shared -- rust/guard/shared/lib.rs
before=$(owns); is "a move inside the closure (the guard's shared crate): built again" "own check x" "$(cgate check x)"
is "a move inside the closure: one build" 1 "$(( $(owns) - before ))"
sleep 1; echo g > "$C/rust/gate/crates/core/lib.rs"
before=$(owns); cgate check x > /dev/null
is "an uncommitted edit inside the closure: built again" 1 "$(( $(owns) - before ))"
git -C "$C" checkout -q -- rust/gate/crates/core/lib.rs; sleep 1; echo f > "$C/rust/gate/crates/lane/lib.rs"
git -C "$C" commit -qm lane-again -- rust/gate/crates/lane/lib.rs
before=$(owns); cgate check x > /dev/null
is "a build made over an uncommitted edit stands for no later move: built again" 1 "$(( $(owns) - before ))"
git -C "$C" checkout -q --detach develop

# 9. STAGING'S TOOLS ARE KEPT TOO (495 T36): while staging holds a tool change develop lacks, a tree standing there that edited no tool
# runs one shared build of staging's tip, made beside develop's and never the `good` one, where it built its own at its first judging
# command (decide 104 such builds, 11,222 s, 2026-12-18 and 19)
staged_build() { cat "$OWN_CALLS.tools" 2>/dev/null | grep -cx "$1"; }
# staging <version> [<file> <text>]: staging moved to one commit past develop, as `develop` moves it
staging() {
  local w="$M/.worktrees/sw"; rm -rf "$w"; git -C "$C" worktree add -q --detach "$w" "${BASE:-develop}" 2>/dev/null
  echo "$1" > "$w/VERSION"; [ -n "${2:-}" ] && echo "$3" > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q -m "$1"; git -C "$w" update-ref refs/heads/staging HEAD; git -C "$C" worktree remove --force "$w"
}
develop v11; refresh; staging s1 rust/gate/lib.rs s1
st1=$(git -C "$C" rev-parse staging); dev11=$(git -C "$C" rev-parse develop)
pooled; tree staging; mkdir -p "$TOOLS/staging"; exec 7> "$TOOLS/staging/lock"; flock 7
is "a builder's tree at staging, its build being made: the nearest kept one at once, not waited for" "develop v11 l7r-gate x 0 0" "$(lgate x 7>&-) $(owns) $(staged_build s1)"
exec 7>&-
look() { L7R_TOOLS_DIR="$TOOLS" HOME="$TMP" bash "$C/scripts/hooks/lib/tool-source.sh" check "$C"; }
kept_at() { local _; for _ in $(seq 300); do [ -e "$TOOLS/good.$1/clone" ] && return 0; sleep 0.1; done; return 1; }
look; kept_at "$st1"
is "a builder's tree at staging, its build kept: that one, the nearest, not develop's" "develop s1 l7r-gate x 0" "$(lgate x) $(owns)"
echo b > "$L/rust/gate/lib.rs"
is "and over an edit of a tool" "develop s1 l7r-gate x 0" "$(lgate x) $(owns)"
roled land staging
is "a tree at staging, ahead of develop in a tool: staging's shared build" "develop s1 l7r-gate x" "$(lgate x)"
is "a tree at staging, l7r-rust's own sources develop's: develop's build of it" "develop v11 l7r-rust y" "$(lgate rust y)"
is "a tree at staging: no build of its own" 0 "$(owns)"
tree staging
is "a second tree at staging: print-fresh names the same build" "$TOOLS/good.$st1/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 lgate)"
is "staging's tools: built once" 1 "$(staged_build s1)"
is "staging's build is never the one the hooks and runners run" "$dev11" "$(cat "$TOOLS/good/commit")"
BASE=staging staging s2
tree staging
is "staging moved, no tool changed: the kept build still answers" "develop s1 l7r-gate x" "$(lgate x)"
is "staging moved, no tool changed: nothing built" "0 0" "$(staged_build s2) $(owns)"
for v in 12 13 14; do L7R_TOOLS_KEEP=2 develop "v$v"; L7R_TOOLS_KEEP=2 refresh; done
is "develop's later builds never push staging's out" "develop s1 l7r-gate x" "$(lgate x)"
tree staging; echo b > "$L/rust/gate/lib.rs"
is "a tree at staging that edits a tool: its own" "own x" "$(lgate x)"

# staging's tools that do not build: each tree's own, tried once until staging moves; develop's good build untouched
staging s3a rust/gate/lib.rs s3; BASE=staging staging s3 BREAK x
tree staging
is "staging's tools do not build: the tree's own" "own x" "$(lgate x)"
tree staging; lgate x > /dev/null
is "staging's tools do not build: tried once" 1 "$(staged_build s3)"
is "staging's tools do not build: develop's are not marked failed" no "$([ -e "$TOOLS/failed" ] && echo yes || echo no)"

# a hook's query never waits for it: skipped at once (exit 75, 489 T01) where the build is not there yet
git -C "$L" rm -q BREAK; echo s4 > "$L/rust/gate/lib.rs"; echo s4 > "$L/VERSION"; git -C "$L" add -A; git -C "$L" commit -qm s4
git -C "$L" update-ref refs/heads/staging HEAD; st4=$(git -C "$C" rev-parse staging)
mkdir -p "$TOOLS/staging"; exec 7> "$TOOLS/staging/lock"; flock 7
tree staging; L7R_GATE_HOOK=1 lgate x > /dev/null 7>&-
is "a hook's query at staging, its tools not built yet: skipped, not waited on" 75 $?
exec 7>&-
for _ in $(seq 100); do flock -n "$TMP/b1-target/tool/.gate-detached.lock" true && break; sleep 0.1; done
tree staging
is "the next call at staging: its shared build" "develop s4 l7r-gate x" "$(lgate x)"

# A TIP THAT MOVES WHILE A LOOK RUNS IS LOOKED AT WHEN IT ENDS (501 T73): `check` alone, as staging's mover runs it, and no gate call
# after. The first look's cargo is held on `go`; the second tip's own `check` finds the lock held and leaves. A tree at the first tip,
# waiting meanwhile, leaves with that tip's build though the lock is held on through the second's.
cat > "$TMP/cargo-held" <<EOF
#!/usr/bin/env bash
v=\$(cat VERSION); : > "$TMP/began.\$v"
for _ in \$(seq 300); do [ -e "$TMP/go.\$v" ] && break; sleep 0.1; done
exec "$TMP/cargo-tools" "\$@"
EOF
chmod +x "$TMP/cargo-held"
until_there() { local _; for _ in $(seq 300); do [ -e "$1" ] && return 0; sleep 0.1; done; return 1; }
look_held() { L7R_TOOLS_CARGO="$TMP/cargo-held" L7R_TOOLS_DIR="$TOOLS" HOME="$TMP" bash "$C/scripts/hooks/lib/tool-source.sh" check "$C"; }
BASE=staging staging s5 rust/gate/lib.rs s5; st5=$(git -C "$C" rev-parse staging); look_held
until_there "$TMP/began.s5"
is "staging moved: the look at its tip starts, no gate call asking" yes "$([ -e "$TMP/began.s5" ] && echo yes || echo no)"
tree staging; L7R_GATE_TARGET="$TMP/b1-target" "$L/scripts/gates/l7r-gate.sh" x > "$TMP/waited" 2> "$TMP/waiting" & waiter=$!
for _ in $(seq 100); do grep -q "waiting for the shared build of staging's tools" "$TMP/waiting" && break; sleep 0.1; done
BASE=staging staging s6 rust/gate/lib.rs s6; st6=$(git -C "$C" rev-parse staging); look_held
: > "$TMP/go.s5"; until_there "$TMP/began.s6"
is "moved again meanwhile: the running look takes the newer tip next" yes "$([ -e "$TMP/began.s6" ] && echo yes || echo no)"
for _ in $(seq 100); do kill -0 "$waiter" 2>/dev/null || break; sleep 0.1; done
is "a tree waiting at the first tip leaves with its build, the second still compiling" "develop s5 l7r-gate x" "$(cat "$TMP/waited")"
: > "$TMP/go.s6"; wait "$waiter"; until_there "$TOOLS/good.$st6/clone"
is "both tips' tools kept, each built once" "yes yes 1 1" \
  "$([ -e "$TOOLS/good.$st5/clone" ] && echo yes) $([ -e "$TOOLS/good.$st6/clone" ] && echo yes) $(staged_build s5) $(staged_build s6)"
flock "$TOOLS/staging/lock" true

# develop taking staging's tip takes its kept build, not built again: the promotion's runner waits on no compile
git -C "$C" update-ref refs/heads/develop "$st4"; refresh
is "develop promoted to staging's tip: its kept build is the good one" "$st4 develop s4 l7r-gate lane" \
  "$(cat "$TOOLS/good/commit") $(L7R_GATE_TOOLS=1 cgate lane)"
is "develop promoted to staging's tip: not built again" 1 "$(staged_build s4)"

# 10. A TREE AT DEVELOP WAITS FOR DEVELOP'S BUILD (489 T67): a pool tree is handed out at develop's tip, whose shared build may still be
# compiling; its first command built the same program beside it (11 builds, 1,526 s, 2026-12-17 and 18)
develop v20 rust/gate/lib.rs v20; tree
is "a tree at develop, its shared build not made yet: waited for and run" "develop v20 l7r-gate x" "$(lgate x)"
is "a tree at develop, its shared build not made yet: built once, none its own" "1 0" "$(staged_build v20) $(owns)"
develop v21 rust/gate/lib.rs v21; tree; echo b > "$L/rust/gate/lib.rs"
is "a tree at develop that edits a tool: its own" "own x" "$(lgate x)"
refresh

# the refresh goes on to a newer develop under the one lock: the tree runs its own commit's build once kept, not waiting for the next
develop v22 rust/gate/lib.rs v22; dev22=$(git -C "$C" rev-parse develop); tree
exec 7> "$TOOLS/lock"; flock 7
lgate x > "$TMP/waited" 7>&- & waiter=$!
for _ in $(seq 100); do [ -s "$TMP/waited" ] && break; sleep 0.02; done
is "a tree at develop while the refresh holds the lock: no build of its own" "0 0" "$(wc -c < "$TMP/waited" | tr -d ' ') $(owns)"
mkdir "$TMP/kept"; cp "$TOOLS/good/"l7r-* "$TMP/kept/"; echo "$dev22" > "$TMP/kept/commit"; echo "$C" > "$TMP/kept/clone"
printf '#!/usr/bin/env bash\necho "kept $*"\n' > "$TMP/kept/l7r-gate"; mv -T "$TMP/kept" "$TOOLS/good.$dev22"
timeout 20 tail --pid="$waiter" -f /dev/null
is "its commit's build kept, the lock still held: run at once" "kept x" "$(cat "$TMP/waited")"
exec 7>&-; wait "$waiter"; refresh

# develop's tools that do not build: the tree's own, tried once; a hook's query never waits (489 T01)
develop v23 BREAK x; develop v24 rust/gate/lib.rs v24; tree
is "develop's tools do not build: the tree's own" "own x" "$(lgate x)"
tree; lgate x > /dev/null
is "develop's tools do not build: tried once" 1 "$(staged_build v24)"
git -C "$L" rm -q BREAK; echo v25 > "$L/VERSION"; git -C "$L" add -A; git -C "$L" commit -qm v25
git -C "$L" update-ref refs/heads/develop HEAD
exec 7> "$TOOLS/lock"; flock 7
tree; L7R_GATE_HOOK=1 lgate x > /dev/null 7>&-
is "a hook's query at develop, its tools not built yet: skipped, not waited on" 75 $?
exec 7>&-
for _ in $(seq 100); do flock -n "$TMP/b1-target/tool/.gate-detached.lock" true && break; sleep 0.1; done

pooled
# 11. THE RUST CHECKS' PROGRAM BESIDE AN EDIT OF A CRATE IT ONLY BUILDS ON (489 T66): a builder's tree at a develop commit that edits
# the guard's shared crate runs that commit's kept l7r-rust - 56 rebuilds, 2,871 s, 2026-12-17 and 18 - and one line says so. So does one
# that edits the rustc, core or tree crate or the workspace's files, stands outside develop or at a commit with no kept build: the kept
# build nearest its HEAD (ten builds, 39 minutes, 2026-12-23). A role's tree builds its own; a command the kept build lacks and the
# setting the line names build a builder's cheap one
btree() { tree "$@"; git -C "$L" checkout -q -B task/489-T66; }   # a builder's tree: on its task branch, as the handout leaves it
shared_edit() { echo "${1:-b}" > "$L/rust/guard/shared/lib.rs"; }
said() { L7R_GATE_TARGET="$TMP/b1-target" "$L/scripts/gates/l7r-gate.sh" "$@" 2>&1 >/dev/null; }
develop v30 rust/gate/crates/core/lib.rs v30; refresh; dev30=$(git -C "$C" rev-parse develop)
btree; shared_edit
is "a builder's shared-crate edit: develop's kept l7r-rust" "develop v30 l7r-rust y" "$(lgate rust y)"
is "a builder's shared-crate edit: no build of its own" 0 "$(owns)"
line="l7r-gate: l7r-rust is develop's kept build, ${dev30:0:10}, without this tree's edits of the crates it builds on (the checks it runs compile them); L7R_GATE_OWN_BUILD=1 builds and runs the tree's own (489 T66)"
is "its one line names the build's commit and the setting" "$line" "$(said rust y)"
is "the program is handed the line, the tree and the build's id" "$line|$L|{\"commit\": \"$dev30\", \"dirty\": {}}" "$(lgate rust handed)"
is "said already in this make: not said again, still handed on" "|$line" "$(L7R_GATE_KEPT_SAID=1 said rust y)|$(L7R_GATE_KEPT_SAID=1 lgate rust handed | cut -d'|' -f1)"
shared_edit c
is "another shared-crate edit: the kept build still" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
is "the setting: the tree's own" "cheap y" "$(L7R_GATE_OWN_BUILD=1 lgate rust y)"
btree; shared_edit
is "print-fresh: the tree's own build, which a suite tests" "$TMP/b1-target/cheap/l7r-rust" "$(L7R_GATE_PRINT_FRESH=1 lgate rust)"
btree; shared_edit
is "l7r-gate over the same edit: the kept build, none its own" "develop v30 l7r-gate x 0" "$(lgate x) $(owns)"
for k in core tree rustc; do
  btree; shared_edit; lgate rust y > /dev/null; before=$(owns)
  mkdir -p "$L/rust/gate/crates/$k"; echo n > "$L/rust/gate/crates/$k/new.rs"
  is "an edit of the $k crate, after a kept answer: the kept build still, none its own" "0 develop v30 l7r-rust y 0" "${before:-0} $(lgate rust y) $(owns)"
done
any="l7r-gate: l7r-rust is a kept build, ${dev30:0:10}, without what this tree or its base changes in that program (its crates' own tests try the change, and promotion builds it); L7R_GATE_OWN_BUILD=1 builds and runs the tree's own"
is "its line says the program's own change is not in it" "$any" "$(said rust y)"
is "the program is handed that line, the tree and the build's id" "$any|$L|{\"commit\": \"$dev30\", \"dirty\": {}}" "$(lgate rust handed)"
is "the setting, over an edit of its own crate: the tree's own" "cheap y" "$(L7R_GATE_OWN_BUILD=1 lgate rust y)"
btree; echo n > "$L/rust/gate/crates/core/new.rs"
is "print-fresh, over an edit of its own crate: the tree's own" "$TMP/b1-target/cheap/l7r-rust" "$(L7R_GATE_PRINT_FRESH=1 lgate rust)"
# the one case that builds: a command or a flag the tree's program has and the kept one lacks, which would answer a usage refusal
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "a command the tree adds, another command run: the kept build" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
is "a word no build knows: the kept build, which refuses it" "develop v30 l7r-rust y --typo 0" "$(lgate rust y --typo) $(owns)"
is "a command the tree adds: its own" "cheap recount" "$(lgate rust recount)"
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "a flag the tree adds: its own" "cheap y --fast=2" "$(lgate rust y --fast=2)"
btree; mkdir -p "$L/rust/gate/crates/core/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/core/src/words.rs"
is "a word added in a crate the program only builds on: the kept build, no exception" "develop v30 l7r-rust recount --fast 0" "$(lgate rust recount --fast) $(owns)"
btree; mkdir -p "$L/rust/gate/crates/checks/src"; echo '"new-check"' > "$L/rust/gate/crates/checks/src/words.rs"
is "a check the tree adds: l7r-gate built, the cheap one" "cheap check new-check 1" "$(lgate check new-check) $(owns)"
is "another check: the kept build" "develop v30 l7r-gate check x 1" "$(lgate check x) $(owns)"
btree; echo '"new-check"' > "$L/rust/guard/shared/words.rs"
is "the same word in a shared crate alone: the kept build" "develop v30 l7r-gate check new-check 0" "$(lgate check new-check) $(owns)"
btree; shared_edit; echo b > "$L/rust/Cargo.lock"
is "an edit of the workspace's lockfile: the kept build" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
# A POOL TREE A HAND-IN DETACHED, or one handed out over a conflict, is a builder's still (b7 and b9, 2026-12-23)
tree; shared_edit
is "a pool tree on no branch: the kept l7r-rust, none its own" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
for k in land review; do
  roled "$k"; shared_edit
  is "the $k tree: its own" "own y" "$(lgate rust y)"
done
roled check; echo n > "$L/rust/gate/crates/core/new.rs"
is "the check tree, l7r-rust's own crate changed: its own, which promotion judges by" "own y" "$(lgate rust y)"
pooled
builder() { (. "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_builder_tree "$1" && echo yes || echo no); }
for k in b1 b12 tool-rule; do
  mkdir -p "$TMP/as/.worktrees/$k" "$TMP/as/.git/worktrees/$k"; echo "gitdir: $TMP/as/.git/worktrees/$k" > "$TMP/as/.worktrees/$k/.git"
  is "$k is a tree work is done in" yes "$(builder "$TMP/as/.worktrees/$k")"
done
roles=$(sed -n 's/^pub const ROLES: .*= \[\(.*\)\];/\1/p' "$ROOT/rust/guard/shared/base/src/builder_pool.rs" | tr -d '",' | sed 's/COORDINATOR/coordinator/; s/CHECK/check/')
is "the roles are read from the pool's own list" 6 "$(wc -w <<< "$roles")"
for k in $roles pages2; do
  mkdir -p "$TMP/as/.worktrees/$k" "$TMP/as/.git/worktrees/$k"; echo "gitdir: $TMP/as/.git/worktrees/$k" > "$TMP/as/.worktrees/$k/.git"
  is "$k, a role's tree, is no builder's" no "$(builder "$TMP/as/.worktrees/$k")"
done
btree; echo c > "$L/docs/x.md"; git -C "$L" commit -qam docs; shared_edit
is "a HEAD outside develop and staging: the kept build" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
btree; shared_edit; lgate rust y > /dev/null; git -C "$L" commit -qam shared
is "the edit committed, after a kept answer: the kept build still" "develop v30 l7r-rust y 0" "$(lgate rust y) $(owns)"
develop v31 rust/gate/crates/core/lib.rs v31; refresh; btree "$dev30"; shared_edit
is "a tree behind develop: its own commit's kept build" "develop v30 l7r-rust y" "$(lgate rust y)"
btree "$dev30"; shared_edit; rm -rf "$TOOLS/good.$dev30"
is "its commit's build not kept: the nearest its HEAD holds, not a newer develop's" "develop v25 l7r-rust y 0" "$(lgate rust y) $(owns)"
# THE ANSWER IS KEPT, a stamp a command line: asked again with nothing moved it compares nothing; an edit asks anew
btree; mkdir -p "$L/rust/gate/crates/rustc/src" "$TMP/gits"; echo n > "$L/rust/gate/crates/core/new.rs"; lgate rust recount > /dev/null
printf '#!/usr/bin/env bash\necho "$*" >> "%s/asked"\nexec %s "$@"\n' "$TMP/gits" "$(command -v git)" > "$TMP/gits/git"; chmod +x "$TMP/gits/git"
is "the same command again: the kept build, no compare" "develop v31 l7r-rust recount 0" "$(PATH="$TMP/gits:$PATH" lgate rust recount) $(grep -cE ' (diff|grep|rev-list) ' "$TMP/gits/asked")"
is "a flag more is another question" 1 "$(PATH="$TMP/gits:$PATH" lgate rust recount --fast > /dev/null; grep -c ' rev-list ' "$TMP/gits/asked")"
echo '"recount"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "the command then added by the tree's own code: built" "cheap recount" "$(lgate rust recount)"
# WHY NO KEPT BUILD RAN (499 T84): the build's Phase line names the ask that failed, as `--kept-why`, for `make tool-builds`
printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$@" > "%s/phase-args"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
why() { rm -f "$TMP/phase-args"; L7R_TOOL_PHASE_GATE="$TMP/phase-gate" lgate "$@" > /dev/null; sed -n '/^--kept-why$/{n;p}' "$TMP/phase-args" 2>/dev/null; }
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "the Phase line: the kept build has not the command" 'the kept build has no "recount"' "$(why rust recount)"
roled check; echo n > "$L/rust/gate/crates/core/new.rs"
is "the Phase line: own paths edited" "own paths edited" "$(why rust y)"
roled land; shared_edit
is "the Phase line: no task branch" "no task branch" "$(why rust y)"
rm -rf "$TMP/b1-target"
is "the Phase line: a command with no kept-build rule" "no kept-build rule" "$(why x)"
pooled; btree; shared_edit
is "the Phase line: the tree's own build asked" "own build asked" "$(L7R_GATE_OWN_BUILD=1 why rust y)"
# 12. A COMMAND WHOSE CRATES THE BUILDER DID NOT EDIT (489 T64): a builder's tree that edited another crate runs a kept build that holds
# the command's own crates and all they build on - 23 rebuilds, 1,857 s, 2026-12-17 and 18 - silently, being the same code. The crates
# are those the gate's dispatch runs for it: a task command the lane's, every command the dispatch, the close check's cohort and claims
w="$M/.worktrees/dw"; git -C "$C" worktree add -q "$w" develop 2>/dev/null
for k in plan task cohort claims measure; do
  mkdir -p "$w/rust/gate/crates/$k"; echo a > "$w/rust/gate/crates/$k/lib.rs"
  printf '[package]\nname = "%s"\n\n[dependencies]\nl7r_gate_core = { path = "../core" }\n' "$k" > "$w/rust/gate/crates/$k/Cargo.toml"
done
printf '[package]\nname = "lane"\n\n[dependencies]\nl7r_gate_task = { path = "../task" }\n' > "$w/rust/gate/crates/lane/Cargo.toml"
printf '[package]\nname = "rustc"\n\n[dependencies]\nl7r_gate_core = { path = "../core" }\n' > "$w/rust/gate/crates/rustc/Cargo.toml"
mkdir -p "$w/rust/gate/src"; echo a > "$w/rust/gate/src/lib.rs"
{ printf '[package]\nname = "gate"\n\n[dependencies]\n'; for k in checks plan lane cohort claims measure; do printf '%s = { path = "crates/%s" }\n' "$k" "$k"; done; } > "$w/rust/gate/Cargo.toml"
git -C "$w" add -A && git -C "$w" commit -qm manifests; git -C "$C" worktree remove --force "$w"
develop v32; refresh; dev32=$(git -C "$C" rev-parse develop)
edit() { echo "${2:-e}" > "$L/rust/gate/$1"; }   # edit <path under rust/gate> [<text>]
# kept_said <version> <word>...: the kept l7r-gate ran though it lacks an edit of the command's own code: none built, and the line says so
kept_said() {
  local v=$1; shift
  is "$label" "develop $v l7r-gate $* 0 1" "$(lgate "$@") $(owns) $(said "$@" | grep -c 'l7r-gate is a kept build, .* without what this tree or its base changes in that program')"
}
btree; edit crates/lane/lib.rs
is "a lane edit, make decide's command: the kept build" "develop v32 l7r-gate plan decide" "$(lgate plan decide)"
is "a lane edit, a check: the kept build" "develop v32 l7r-gate check x" "$(lgate check x)"
is "a lane edit, commands that run none of it: no build of its own" 0 "$(owns)"
is "a kept build of the same code: nothing said" "" "$(said plan decide)"
is "the tree and the build's id are handed on" "|$L|{\"commit\": \"$dev32\", \"dirty\": {}}" "$(lgate check handed)"
is "no fresh binary is handed on: a later command of the edited crate asks for itself" "fresh=" "$(lgate check fresh)"
is "its kept answer pins no build (tools_prune keeps .tools-same.* alone)" "" "$(ls -A "$TMP/b1-target/tool" | grep '^\.tools-same')"
is "print-fresh, after a kept answer: the tree's own build, which a suite tests" "$TMP/b1-target/cheap/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 lgate)"
btree; edit crates/lane/lib.rs
is "L7R_GATE_OWN_BUILD=1: the tree's own" "cheap plan decide" "$(L7R_GATE_OWN_BUILD=1 lgate plan decide)"
for v in lane task-add builder-next queue tick land; do
  btree; edit crates/lane/lib.rs
  label="a lane edit, $v, which runs lane code: the kept build, said" kept_said v32 "$v"
done
for k in checks plan; do
  btree; edit crates/lane/lib.rs; lgate plan decide > /dev/null; edit "crates/$k/lib.rs"
  label="an edit of the $k crate, after a silent kept answer: make decide says so" kept_said v32 plan decide
done
btree; edit crates/checks/lib.rs
label="a checks edit, push-checks, which runs the checks: the kept build, said" kept_said v32 push-checks
btree; edit src/lib.rs
label="an edit of the dispatch: the kept build, said" kept_said v32 check x
btree; edit Cargo.toml "$(cat "$L/rust/gate/Cargo.toml"; echo '# e')"
label="an edit of the gate's manifest: the kept build, said" kept_said v32 check x
btree; edit crates/core/new.rs
label="a new untracked file in a crate it builds on: the kept build, said" kept_said v32 check x
btree; echo b > "$L/rust/Cargo.lock"
label="an edit of the lockfile: the kept build, said" kept_said v32 check x
btree; edit crates/lane/lib.rs
label="a command no crate is named for: the whole gate, the kept build, said" kept_said v32 x
tree; edit crates/lane/lib.rs
is "a pool tree on no branch, a lane edit, a check: the kept build" "develop v32 l7r-gate check x 0" "$(lgate check x) $(owns)"
roled land; edit crates/lane/lib.rs
is "the lane's tree: its own" "own check x" "$(lgate check x)"
pooled
btree; edit crates/lane/lib.rs; git -C "$L" commit -qam lane
is "the lane edit committed: a check runs the kept build still" "develop v32 l7r-gate check x" "$(lgate check x)"
btree; echo b > "$L/rust/guard/lib.rs"
is "a guard edit outside what l7r-rust builds on: the kept l7r-rust, nothing said" "develop v32 l7r-rust y|" "$(lgate rust y)|$(said rust y)"
btree; edit crates/lane/lib.rs
is "a hook's query: the kept build, not skipped" "develop v32 l7r-gate check x" "$(L7R_GATE_HOOK=1 lgate check x)"

# 13. A PAPERWORK COMMAND BESIDE AN EDIT OF A CRATE IT ONLY BUILDS ON (489 T65): in a builder's tree at a develop commit, the commands
# `tools_paperwork` names run that commit's kept l7r-gate - 33 rebuilds, 2,879 s, 2026-12-17 and 18 - and one line says so; over an
# edit of the crate the command lives in the nearest kept build runs, its line the other one's
line="l7r-gate: this command runs develop's kept build, ${dev32:0:10}, without this tree's edits of the crates it builds on; L7R_GATE_OWN_BUILD=1 builds and runs the tree's own (489 T65)"
while IFS='|' read -r words homes; do
  btree; shared_edit
  is "a shared-crate edit, $words: the kept build" "develop v32 l7r-gate $words" "$(lgate $words)"
  is "a shared-crate edit, $words: kept again, none its own, the one line" "develop v32 l7r-gate $words 0 $line" "$(lgate $words) $(owns) $(said $words)"
  for k in $homes; do
    btree; shared_edit; lgate $words > /dev/null; mkdir -p "$L/rust/gate/crates/$k"; edit "crates/$k/new.rs"
    label="$words, an edit of its own crate $k after a kept answer: the kept build, said" kept_said v32 $words
  done
done <<'EOP'
plan decide 1 T1|plan checks
plan delta 1|plan checks
plan record 1 f --as spec-fidelity|plan
plan record-task 1 T1 f|plan
plan record-blocks 1 f|plan
plan arbiter-accept 1 t|plan
check process-idents --refs I .|checks process_checks
measure task-time --root .|measure measure_time
task-withdraw 1 T1|task
claims --root . triage|claims
EOP
for k in core cohort claims; do
  btree; edit "crates/$k/lib.rs"
  is "an edit of the $k crate, which make decide only builds on: the kept build" "develop v32 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
done
btree; shared_edit
is "the program is handed the line, the tree and the build's id" "$line|$L|{\"commit\": \"$dev32\", \"dirty\": {}}" "$(lgate plan decide handed)"
is "the setting: the tree's own" "cheap plan decide" "$(L7R_GATE_OWN_BUILD=1 lgate plan decide)"
btree; shared_edit
is "print-fresh over a shared-crate edit: the tree's own l7r-gate" "$TMP/b1-target/cheap/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 lgate plan decide)"
tree; shared_edit
is "a paperwork command in a pool tree on no branch: the kept build" "develop v32 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
roled check; shared_edit
is "a paperwork command in the check tree: its own" "own plan decide" "$(lgate plan decide)"
pooled
btree; echo c > "$L/docs/x.md"; git -C "$L" commit -qam docs; shared_edit
is "a paperwork command at a HEAD outside develop: the kept build" "develop v32 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
btree; shared_edit; lgate plan decide > /dev/null; git -C "$L" commit -qam shared
is "a paperwork command, the edit committed after a kept answer: the kept build" "develop v32 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
develop v33 rust/gate/crates/core/lib.rs v33; refresh; btree "$dev32"; shared_edit
is "a paperwork command behind develop: its own commit's kept build" "develop v32 l7r-gate plan decide" "$(lgate plan decide)"
btree "$dev32"; shared_edit; rm -rf "$TOOLS/good.$dev32"
is "a paperwork command, its commit's build not kept: the nearest its HEAD holds, not a newer develop's" "develop v31 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"

# 14. AN OLDER DEVELOP BUILD OF THE SAME OWN CODE (499 T78): a builder's tree on a develop commit the shared build skipped runs the newest
# kept build of a commit it descends from whose own crates are HEAD's - 16 builds, 2,513 s, in the day to 2026-12-20T22:29Z - and the line
# says it is an older commit's; one whose own crates differ, and a newer develop's (13, above), build the tree's own
develop v34 rust/guard/shared/lib.rs v34; refresh; dev34=$(git -C "$C" rev-parse develop)
develop v35 rust/guard/shared/lib.rs v35; dev35=$(git -C "$C" rev-parse develop)
git -C "$C" rev-parse develop > "$TOOLS/failed"   # develop's tip never built: the build develop moved past
older="develop's kept build, ${dev34:0:10} (of an older commit than this tree's ${dev35:0:10}, its own crates the same), without this tree's edits of"
btree; shared_edit
is "a skipped commit, a shared-crate edit: the older kept l7r-rust, none its own" "develop v34 l7r-rust y 0" "$(lgate rust y) $(owns)"
is "its line names the older build and the tree's commit" "l7r-gate: l7r-rust is $older the crates it builds on (the checks it runs compile them); L7R_GATE_OWN_BUILD=1 builds and runs the tree's own (489 T66)" "$(said rust y)"
is "kept again: the same build and line, none its own" "develop v34 l7r-rust y 0 l7r-gate: l7r-rust is $older" "$(lgate rust y) $(owns) $(said rust y | sed 's/ the crates it builds on.*//')"
btree; shared_edit
is "a skipped commit, make decide: the older kept build, the line" "develop v34 l7r-gate plan decide 0 l7r-gate: this command runs $older the crates it builds on; L7R_GATE_OWN_BUILD=1 builds and runs the tree's own (489 T65)" "$(lgate plan decide) $(owns) $(said plan decide)"
develop v36 rust/gate/crates/core/lib.rs v36; git -C "$C" rev-parse develop > "$TOOLS/failed"; btree; shared_edit
is "a skipped commit whose own crates moved since the older build (core, l7r-rust's own): that build, none its own" "develop v34 l7r-rust y 0" "$(lgate rust y) $(owns)"
btree; shared_edit
is "the same commit, make decide, which only builds on core: the older build" "develop v34 l7r-gate plan decide" "$(lgate plan decide)"

develop v36b rust/gate/crates/core/lib.rs v36b; git -C "$C" rev-parse develop > "$TOOLS/failed"; roled check; shared_edit
is "the Phase line: no kept build held HEAD's paths" "no kept build held HEAD's paths" "$(why rust y)"
pooled

# what the lane runs is built from the hand-in: the commit that holds the edit, on staging and then on develop
staging s5 rust/guard/shared/lib.rs s5; roled land staging
is "the hand-in on staging: its tree's l7r-rust is built from it" "develop s5 l7r-rust y" "$(lgate rust y)"
is "the hand-in on staging: its tree's paperwork commands are built from it" "develop s5 l7r-gate plan decide" "$(lgate plan decide)"
pooled

# a shared build made between the tree's look at the kept ones and its ask whether one is owed: run, not built beside (489 T66). The
# git shim holds the tree's compare until staging's look has settled, 10 s at the most
staging s6 rust/gate/lib.rs s6; roled land staging; mkdir -p "$TMP/shim"
printf '#!/usr/bin/env bash\ncase "$*" in "-C %s diff --quiet"*) for _ in $(seq 100); do [ "$(head -1 "%s/staging/at" 2>/dev/null)" = %s ] && break; sleep 0.1; done ;; esac\nexec %s "$@"\n' \
  "$L" "$TOOLS" "$(git -C "$C" rev-parse staging)" "$(command -v git)" > "$TMP/shim/git"; chmod +x "$TMP/shim/git"
is "staging's shared build made during the tree's look: run, none its own" "develop s6 l7r-gate x 0" "$(PATH="$TMP/shim:$PATH" lgate x) $(owns)"
pooled

# 13. A BUILDER'S TREE AT STAGING, AND THE COMPARE'S PRICE (516 T26). Trees are handed out at staging's tip, which develop lacks: the kept
# build of that commit, or of one HEAD holds, answers there too - `make decide` stood in line for a compiler in a tree with no edit.
develop v37 rust/gate/crates/core/lib.rs v37; refresh; staging s7 rust/guard/shared/lib.rs s7; st7=$(git -C "$C" rev-parse staging); look; kept_at "$st7"
btree staging; shared_edit
is "a builder's tree at staging, a shared-crate edit, make decide: staging's kept build, none its own" "develop s7 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
BASE=staging staging s8 rust/guard/shared/lib.rs s8; printf '%s\nfailed\n' "$(git -C "$C" rev-parse staging)" > "$TOOLS/staging/at"
btree staging; shared_edit
is "staging's tip has no kept build, make decide: the one of a commit it holds, none its own" "develop s7 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
btree staging; shared_edit; echo e > "$L/rust/gate/crates/plan/lib.rs"
is "the same tree, the plan crate edited: that build still" "develop s7 l7r-gate plan decide 0" "$(lgate plan decide) $(owns)"
# a tree brought to a kept build's sources by an edit not committed is that build's: a file changed, and one removed
btree "$st7"; git -C "$L" show develop:rust/guard/shared/lib.rs > "$TMP/shared.rs"; cp "$TMP/shared.rs" "$L/rust/guard/shared/lib.rs"
is "an uncommitted edit back to develop's: develop's build, none its own" "develop v37 l7r-gate x 0" "$(lgate x) $(owns)"
develop v38 rust/gate/crates/core/extra.rs x; btree; rm "$L/rust/gate/crates/core/extra.rs"
is "an uncommitted removal back to a kept build's: that build, none its own" "develop v37 l7r-gate x 0" "$(lgate x) $(owns)"
# one git process reads every kept build's paths: a tree that matches none asks no `git diff` of any
cat > "$TMP/shim/git" <<EOF
#!/usr/bin/env bash
for w in "\$@"; do [ -e "$TOOLS/good.\$w" ] && [[ "\$*" == *"diff --quiet"* ]] && echo "\$w" >> "$TMP/diffs"; done
exec $(command -v git) "\$@"
EOF
refresh; btree; echo own > "$L/rust/gate/crates/plan/lib.rs"; rm -f "$TMP/diffs"
is "a tree no kept build matches: the nearest" "develop v38 l7r-gate plan decide" "$(PATH="$TMP/shim:$PATH" lgate plan decide)"
# (but the one of the good build, or of HEAD's, for a tree that differs from it in comments alone, 516 T51: two builds, however many are kept)
is "a tree no kept build matches: no git diff but the good build's and HEAD's" "several yes" \
  "$([ "$(ls -d "$TOOLS"/good.*/ | wc -l)" -gt 2 ] && echo several) $([ "$(sort -u "$TMP/diffs" 2>/dev/null | wc -l)" -le 2 ] && echo yes || sort "$TMP/diffs" | uniq -c | tr '\n' ' ')"
btree; printf '%s\n// a word\n' "$(cat "$L/rust/gate/crates/plan/lib.rs")" > "$L/rust/gate/crates/plan/lib.rs"
is "a tree that edited comments alone: the kept build, none its own" "0" "$(lgate plan decide > /dev/null; owns)"

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.6.sh: all passed"
exit "$FAILED"
