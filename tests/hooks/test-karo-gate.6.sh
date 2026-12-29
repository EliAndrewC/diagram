#!/usr/bin/env bash
# test-karo-gate.6.sh - the sixth shard of karo-gate.sh's suite: A POOL TREE THAT DID NOT EDIT THE TOOLS RUNS THEIR SHARED BUILD (feature
# 461 T213; scripts/hooks/lib/tool-source.sh's `tools_same`). A scratch checkout in the new shape (476 T69: the coordinator's tree under
# its `.worktrees/`, the registry naming it) with the tools on (`staged`, a good build of develop) and a builder's tree at develop
# beside it, with two fake cargos - the tree's own build answers `own`, a builder's cheap one (the dev profile) `cheap`, the tools' `develop
# <VERSION>` - so a tree that matches runs the shared one, a builder's whose sources differ a kept one, and the lane's, a review's and the coordinator's develop's whatever they hold.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset KARO_GATE_FRESH KARO_GATE_PRINT_FRESH KARO_GATE_TOOLS KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_KEPT KARO_GATE_KEPT_SAID KARO_GATE_OWN_BUILD

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate/crates/core" "$M/rust/gate/crates/checks" "$M/rust/gate/crates/lane" "$M/rust/gate/crates/rustc" "$M/rust/guard" "$M/.settings" "$M/docs"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo v1 > "$M/VERSION"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
echo a > "$M/rust/gate/crates/core/lib.rs"; echo a > "$M/docs/x.md"
for k in checks lane rustc; do echo a > "$M/rust/gate/crates/$k/lib.rs"; done
# the manifests the switch home walks for a command's dependency closure (477 T74): checks builds on core, core on the guard's shared
# crate (the table form too); lane is only a dev-dependency of checks, not in the binary
mkdir -p "$M/rust/guard/shared"; echo a > "$M/rust/guard/shared/lib.rs"; : > "$M/rust/guard/shared/Cargo.toml"
printf '[package]\nname = "c"\n\n[dependencies]\nkaro_gate_core = { path = "../core" }\n\n[dev-dependencies]\nkaro_gate_lane = { path = "../lane" }\n' \
  > "$M/rust/gate/crates/checks/Cargo.toml"
printf '[package]\nname = "k"\n\n[dependencies.karo_shared]\npath = "../../../guard/shared"\n' > "$M/rust/gate/crates/core/Cargo.toml"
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
d=tool said=own; case "$*" in *"--profile dev "*" --examples") d=debug said=cheap ;; esac  # from the tests' own build (S134)
mkdir -p "$CARGO_TARGET_DIR/$d"
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\necho "%s $*"\n' "$said" > "$CARGO_TARGET_DIR/$d/$b"; chmod +x "$CARGO_TARGET_DIR/$d/$b"; done
EOF
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
v=$(cat VERSION); echo "$v" >> "$OWN_CALLS.tools"
[ -e BREAK ] && exit 101
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\n[ "$1" = --scratch-sweep ] && echo "swept by %s: $*"\necho "develop %s guard"\n' "$v" "$v" > "$CARGO_TARGET_DIR/tool/karo-guard"
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\ncase " $* " in *" handed "*) echo "$KARO_GATE_KEPT|$KARO_GATE_TREE|$KARO_GATE_BUILD"; exit ;; *" fresh "*) echo "fresh=$KARO_GATE_FRESH"; exit ;; esac\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
export KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo-tools" OWN_CALLS="$TMP/own-calls" \
  KARO_GATE_TARGET="$TMP/own-target" KARO_GATE_CARGO="$TMP/cargo-own"
refresh() { KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 "$C/scripts/gates/karo-gate.sh" > /dev/null 2>&1; }  # the runners' query: waits
# tree [<rev>]: the builder's tree afresh at <rev> (develop), its own target empty, as a handout leaves it
tree() {
  git -C "$C" worktree remove --force "$L" 2>/dev/null; rm -rf "$L" "$TMP/b1-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$L" "${1:-develop}" 2>/dev/null
}
# roled <role> [<rev>]: `tree` as the tree of a role, the lane's or a review's, until `pooled`
roled() { git -C "$C" worktree remove --force "$L" 2>/dev/null; L="$M/.worktrees/$1"; tree "${2:-develop}"; }
pooled() { git -C "$C" worktree remove --force "$L" 2>/dev/null; L="$M/.worktrees/b1"; }
lgate() { KARO_GATE_TARGET="${LT:-$TMP/b1-target}" "$L/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }
owns() { { wc -l < "$OWN_CALLS"; } 2>/dev/null | tr -d ' ' || echo 0; }
refresh
dev1=$(git -C "$C" rev-parse develop)

# 1. a tree at develop, its tool sources as the good build's: the shared build, no build of its own, for both tools
tree
is "matching tree: the shared karo-gate" "develop v1 karo-gate x" "$(lgate x)"
is "matching tree: the shared karo-rust" "develop v1 karo-rust y" "$(lgate rust y)"
is "matching tree: no build of its own" 0 "$(owns)"
# S1975: catches the launcher listing the sources' directories, twice a start, in a tree that has no build of its own to read the list
is "matching tree: its sources not looked at, no list written" "" "$(find "$TMP/b1-target" -name '*.looked' 2>/dev/null)"
is "matching tree: the answer is kept against the commit it matched" "$dev1" "$(cat "$TMP/b1-target/tool/.tools-same.karo-gate" 2>/dev/null)"
# an edit outside the tools' sources does not matter
echo b > "$L/docs/x.md"
is "a docs edit: still shared" "develop v1 karo-gate x" "$(lgate x)"

# 2. each way the sources of a tree differ: a builder's runs the kept one, whatever it edited (the GM, 2026-12-23: "Unless we are
# modifying the code for a tool itself, we do not rebuild the tool in a builder"), and the lane's develop's, built by develop alone (the
# GM, 2026-12-24: "We don't want everyone to compile their own version")
for f in rust/gate/lib.rs rust/gate/crates/core/lib.rs rust/guard/lib.rs rust/guard/shared/lib.rs rust/gate/new.rs rust/Cargo.lock; do
  tree; echo b > "$L/$f"
  is "a builder's edit of $f: the kept build, none its own" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
  git -C "$L" add -A; git -C "$L" commit -qm own
  is "and once committed" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
done
roled land; lgate x > /dev/null; echo b > "$L/rust/gate/lib.rs"
is "the lane's tree, an uncommitted gate edit (after a kept match): develop's, none its own" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
tree; echo b > "$L/rust/guard/lib.rs"
is "the lane's tree, an uncommitted guard edit: develop's, none its own" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
tree; echo n > "$L/rust/gate/new.rs"
is "the lane's tree, a new untracked gate file: develop's, none its own" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
tree; echo b > "$L/rust/Cargo.lock"; git -C "$L" commit -qam lock
is "the lane's tree, a committed workspace change: develop's, none its own" "develop v1 karo-gate x 0" "$(lgate x) $(owns)"
tree; echo b > "$L/rust/gate/lib.rs"
is "karo-rust's sources are its own: a gate-only edit outside them still shares karo-rust" "develop v1 karo-rust y" "$(lgate rust y)"
pooled; tree; echo b > "$L/rust/gate/crates/core/lib.rs"
is "an edit of karo-rust's own sources: the kept karo-rust, none built" "develop v1 karo-rust y 0" "$(lgate rust y) $(owns)"
roled land; echo b > "$L/rust/gate/crates/core/lib.rs"
is "the lane's tree, an edit of karo-rust's own sources: develop's" "develop v1 karo-rust y 0" "$(lgate rust y) $(owns)"
pooled

# 3. develop moves: a tree at the new tip whose tools did not change shares the build taken over for it, none made (S2854); a tree left at the old tip, when the tools
# did change, shares the build kept from before
develop v2
refresh; tree
is "develop moved, tools unchanged: the build taken over" "develop v1 karo-gate x" "$(lgate x)"
tree "$dev1"
is "a tree at the old tip, tools unchanged since: the same" "develop v1 karo-gate x" "$(lgate x)"
dev2=$(git -C "$C" rev-parse develop)
develop v3 rust/gate/lib.rs c
refresh; tree "$dev2"
is "a tree behind a tools change: the build kept from before" "develop v1 karo-gate x" "$(lgate x)"
roled land "$dev1"; echo z > "$L/rust/gate/lib.rs"
is "a lane's tree matching no kept build: develop's" "develop v3 karo-gate x 0" "$(lgate x) $(owns)"
pooled

# the kept builds (KARO_TOOLS_KEEP, a GUESS knob): a tree two tool changes behind still shares while its build is among them; past
# them the oldest goes
dev3=$(git -C "$C" rev-parse develop)
develop v4 rust/gate/lib.rs d; refresh; dev4=$(git -C "$C" rev-parse develop); tree "$dev2"
is "two tools changes behind, its build kept: shared" "develop v1 karo-gate x" "$(lgate x)"
# (the builder's tree removed first: a tree standing at a build keeps it, 3b; the checkout's and the coordinator's HEADs, at dev1,
# keep dev1's)
git -C "$C" worktree remove --force "$L"
# from here on the tools' target is a link to a folder elsewhere, as it is where the disk is short
mv "$TOOLS/target" "$TMP/far-target"; ln -s "$TMP/far-target" "$TOOLS/target"
KARO_TOOLS_KEEP=2 develop v5 rust/gate/lib.rs e; KARO_TOOLS_KEEP=2 refresh
is "the kept builds: the newest two, at KARO_TOOLS_KEEP=2, and the checkout's and coordinator's HEAD's" "$(printf '%s\n' "$dev1" "$dev4" "$(git -C "$C" rev-parse develop)" | sort)" \
  "$(ls -d "$TOOLS"/good.*/ | sed 's|.*/good\.||; s|/$||' | sort)"
roled land "$dev3"
is "a lane's tree past the kept builds: develop's" "develop v5 karo-gate x 0" "$(lgate x) $(owns)"
pooled
# the refresh ends by having what later builds replaced removed from its own target, by the guard it just built (S1826)
# Asserts DISK_SWEPT_BY_AGE.tools_replaced
is "a refresh has what later builds replaced removed from its target, a link named by where it leads" "swept by v5: --scratch-sweep replaced $(readlink -f "$TMP/far-target")" \
  "$(grep '^swept by' "$TOOLS/build.log" | tail -1)"

# 3b. A BUILD A LIVE TREE NAMES OUTLASTS THE KEPT BUILDS (461 T217): a tree's `.tools-same.*` stamp, under its own target
# (KARO_TOOLS_TARGETS/<the tree's name>), and a tree's HEAD each keep the build they name past KARO_TOOLS_KEEP; a removed tree's
# stamp keeps nothing
export KARO_TOOLS_TARGETS="$TMP/targets"
dev5=$(git -C "$C" rev-parse develop)
tree; echo b > "$L/docs/x.md"; git -C "$L" commit -qam docs   # HEAD names no build, its tool sources dev5's
is "a tree past develop by a docs commit: shared" "develop v5 karo-gate x" "$(LT="$TMP/targets/b1" lgate x)"
is "its stamp names develop's build" "$dev5" "$(cat "$TMP/targets/b1/tool/.tools-same.karo-gate" 2>/dev/null)"
git -C "$C" worktree add -q --detach "$M/.worktrees/b2" "$dev5" 2>/dev/null   # HEAD names dev5's build; no stamp
KARO_TOOLS_KEEP=2 develop v6 rust/gate/lib.rs f; KARO_TOOLS_KEEP=2 refresh
dev6=$(git -C "$C" rev-parse develop)
git -C "$C" worktree remove --force "$M/.worktrees/b2"; git -C "$C" worktree add -q --detach "$M/.worktrees/b2" "$dev6" 2>/dev/null
KARO_TOOLS_KEEP=2 develop v7 rust/gate/lib.rs g; KARO_TOOLS_KEEP=2 refresh
KARO_TOOLS_KEEP=2 develop v8 rust/gate/lib.rs h; KARO_TOOLS_KEEP=2 refresh
is "a build a live tree's stamp names: kept past KARO_TOOLS_KEEP=2" yes "$([ -d "$TOOLS/good.$dev5" ] && echo yes)"
is "a build a live tree's HEAD names: kept past KARO_TOOLS_KEEP=2" yes "$([ -d "$TOOLS/good.$dev6" ] && echo yes)"
is "the stamped tree, three tools changes on: still shared" "develop v5 karo-gate x" "$(LT="$TMP/targets/b1" lgate x)"
is "the stamped tree: no build of its own" 0 "$(owns)"
git -C "$C" worktree remove --force "$L"; git -C "$C" worktree remove --force "$M/.worktrees/b2"
KARO_TOOLS_KEEP=2 develop v9 rust/gate/lib.rs i; KARO_TOOLS_KEEP=2 refresh
is "a removed tree's stamp and HEAD keep nothing: the newest two and the checkout's and coordinator's HEAD's" 3 "$(ls -d "$TOOLS"/good.*/ | wc -l | tr -d ' ')"
is "a removed tree's stamped build: gone" no "$([ -d "$TOOLS/good.$dev5" ] && echo yes || echo no)"
# 3c. A BUILD A PROCESS RUNS OUTLASTS THEM TOO: a runner whose program develop's moves leave alone stays on the build it started as
dev9=$(git -C "$C" rev-parse develop); mv "$TOOLS/good.$dev9/karo-gate" "$TMP/gate.dev9"; cp "$(readlink -f "$(command -v bash)")" "$TOOLS/good.$dev9/karo-gate"
mkfifo "$TMP/held9"; exec 7<> "$TMP/held9"; "$TOOLS/good.$dev9/karo-gate" -c 'read -r _ <&7' & ran=$!
for v in v9a v9b v9c; do KARO_TOOLS_KEEP=2 develop $v rust/gate/lib.rs $v; KARO_TOOLS_KEEP=2 refresh; done
is "a build a process runs: kept past KARO_TOOLS_KEEP=2" yes "$([ -d "$TOOLS/good.$dev9" ] && echo yes || echo no)"
echo go >&7; wait "$ran"; exec 7>&-
KARO_TOOLS_KEEP=2 develop v9 rust/gate/lib.rs v9d; KARO_TOOLS_KEEP=2 refresh
is "...and gone once it ends" no "$([ -d "$TOOLS/good.$dev9" ] && echo yes || echo no)"

# 3d. AN UNCHANGED PROGRAM IS A LINK OF THE LAST BUILD'S, NOT A COPY: v9's three again under a move of a tool source; a changed one its own
prog() { stat -c %i "$TOOLS/good.$1/$2"; }
was=$(git -C "$C" rev-parse develop); develop v9 rust/gate/lib.rs v9e; refresh; is9=$(git -C "$C" rev-parse develop)
for b in karo-guard karo-gate karo-rust; do is "$b, the same bytes: one file" "$(prog "$was" $b)" "$(prog "$is9" $b)"; done
is "each build's id its own commit" "$was $is9" "$(for s in "$was" "$is9"; do sed 's/.*"commit": "\([^"]*\)".*/\1/' "$TOOLS/good.$s/karo-gate.build.json"; echo; done | xargs)"
develop v9x rust/gate/lib.rs v9f; refresh; now=$(git -C "$C" rev-parse develop)
is "a program that changed: a file of its own" differs "$([ "$(prog "$is9" karo-gate)" = "$(prog "$now" karo-gate)" ] && echo same || echo differs)"
is "...and the one before it as it was" "develop v9 karo-gate x" "$("$TOOLS/good.$is9/karo-gate" x)"
develop v9 rust/gate/lib.rs v9g; refresh
unset KARO_TOOLS_TARGETS

# 4. HOOKS-TEST'S PRINT-FRESH (461 T215): a matching tree names the shared build, so its run builds no karo-gate of its own, and a call
# handed that name (KARO_GATE_FRESH) runs it unwalked, writing the walk's roots as the recorder's c-tree lines, as one naming the tree's
# own build does; a tree that edited a tool source still names its own
tree
shared="$TOOLS/good.$(git -C "$C" rev-parse develop)/karo-gate"
is "print-fresh in a matching tree: the shared build's binary" "$shared" "$(KARO_GATE_PRINT_FRESH=1 lgate)"
is "print-fresh in a matching tree: no build of its own" 0 "$(owns)"
echo b > "$L/rust/gate/lib.rs"
is "a call handed the shared build: run unwalked (no build though a source moved)" "develop v9 karo-gate x" \
  "$(KARO_GATE_FRESH="$shared" KARO_TEST_DEP_LOG="$TMP/dep.log" KARO_TEST_DEP_FILE=s.sh lgate x)"
is "a call handed the shared build: no build of its own" 0 "$(owns)"
is "a call handed the shared build: the walk's roots as c-tree lines" "$(printf 's.sh\tc-tree\t%s' "$L/rust/gate")" \
  "$(grep -F "$L/rust/gate" "$TMP/dep.log" | head -1)"
is "a call handed a binary under no kept build: walks, and runs the kept one" "develop v9 karo-gate x 0" \
  "$(KARO_GATE_FRESH="$TMP/elsewhere/good.x/karo-gate" lgate x) $(owns)"
# A BUILDER'S OWN BUILD IS THE CHEAP ONE, of a name nothing stores, adopts or shares
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.builder_build_cheap.
is "print-fresh in a builder's tree that edited a tool source: its cheap binary" "$TMP/b1-target/cheap/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 lgate)"
is "built once, asked twice; none at the tool profile's place or in the store" "$TMP/b1-target/cheap/karo-gate 1 no 0" \
  "$(KARO_GATE_PRINT_FRESH=1 lgate) $(owns) $([ -e "$TMP/b1-target/tool/karo-gate" ] && echo yes || echo no) $(grep -lx 'echo "cheap $\*"' "$TOOLS"/store/*/* "$TOOLS"/good.*/* 2>/dev/null | wc -l)"
is "the run it names (KARO_GATE_FRESH) runs it" "cheap x 1" "$(KARO_GATE_FRESH="$TMP/b1-target/cheap/karo-gate" lgate x) $(owns)"
# THE TESTS' COMPILER CACHE IS ITS BUILD'S TOO (S1947): their wrapper where it is there; with a kept karo-rust that knows the step, its
# settings, and that server stopped after
# Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
printf '#!/usr/bin/env bash\necho "${RUSTC_WRAPPER:-none} ${SCCACHE_SERVER_UDS:-none}" > "%s"; exec "%s" "$@"\n' "$TMP/wrapped" "$TMP/cargo-own" > "$TMP/cargo-says"
chmod +x "$TMP/cargo-says"
wrapped() { rm -f "$TMP/b1-target/cheap/karo-gate"; KARO_GATE_CARGO="$TMP/cargo-says" KARO_GATE_PRINT_FRESH=1 lgate > /dev/null; cat "$TMP/wrapped"; }
is "its build before any run of the tests: a plain one" "none none" "$(wrapped)"
printf '#!/bin/sh\nexec "$@"\n' > "$TMP/b1-target/one-path.sh"; chmod +x "$TMP/b1-target/one-path.sh"
is "...where the wrapper is, by a kept karo-rust without the step: the wrapper alone" "$TMP/b1-target/one-path.sh none" "$(wrapped)"
rust="${shared%/*}/karo-rust"; cp "$rust" "$TMP/rust.was"
printf '#!/usr/bin/env bash\necho "$*" >> "%s"; [ "$*" != "tool-cache on" ] || printf "RUSTC_WRAPPER=w\\nSCCACHE_SERVER_UDS=s o\\n"\n' "$TMP/steps" > "$TMP/rust.new"
chmod +x "$TMP/rust.new"; cp --remove-destination "$TMP/rust.new" "$rust"
is "...by one that has it: the settings, and the server stopped" "w s o|tool-cache on|tool-cache off s o" "$(wrapped)|$(grep ^tool-cache "$TMP/steps" | paste -sd'|' -)"
cp --remove-destination "$TMP/rust.was" "$rust"; rm "$TMP/b1-target/one-path.sh"; echo own > "$OWN_CALLS"
# a check that takes the build there is (KARO_GATE_AS_BUILT), and a hand-in's lists by it, run what the tree built of its own edit: the
# kept one, without the edit, wrote the lists by the code the work replaced
is "as built, that build current: it runs, though the run names develop's" "cheap x cheap x 1" \
  "$(KARO_GATE_AS_BUILT=1 lgate x) $(KARO_GATE_AS_BUILT=1 KARO_GATE_FRESH="$shared" lgate x) $(owns)"
touch -d '+1 minute' "$L/rust/gate/lib.rs"
is "...a source edited since: the kept one, none built" "develop v9 karo-gate x 1" "$(KARO_GATE_AS_BUILT=1 lgate x) $(owns)"
roled land; echo b > "$L/rust/gate/lib.rs"
is "print-fresh in a lane's tree that edited a tool source: develop's" "$shared" "$(KARO_GATE_PRINT_FRESH=1 lgate)"
tree
d6=$(git -C "$C" rev-parse develop); git -C "$C" update-ref -d refs/heads/develop
is "no develop: its own" "own x" "$(lgate x)"

# 5. THE LAYOUT COMMAND RUNS THROUGH THIS WRAPPER (463 T070): `layout <name>` reaches the binary as any subcommand does, and a `layout`
# asked from inside a layout call's own wrapper - a sourced library asking it before the exec - is refused at once, not run again
# forever. A scratch copy of the wrapper whose tool-source library asks `layout` the way a careless edit would.
is "layout: reaches the binary with its words" "own layout role-tree b1" "$(lgate layout role-tree b1)"
P=$TMP/loop; mkdir -p "$P/scripts/gates" "$P/scripts/hooks/lib"
cp "$ROOT/scripts/gates/karo-gate.sh" "$P/scripts/gates/"; cp "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$P/scripts/hooks/lib/"
cat > "$P/scripts/hooks/lib/tool-source.sh" <<'LIB'
tools_at() { echo ask >> "$LOOP_CALLS"; "$HERE/karo-gate.sh" layout shape > /dev/null 2>> "$LOOP_ERR"; }
tools_clone_of() { TOOLS_CLONE=; }
LIB
out=$(LOOP_CALLS="$TMP/loop-calls" LOOP_ERR="$TMP/loop-err" KARO_GATE_TARGET="$TMP/loop-target" timeout 30 "$P/scripts/gates/karo-gate.sh" x 2>/dev/null)
is "a library that asks layout inside the wrapper: the call still ends and answers" "own x" "$out"
# each sourcing asks once (the wrapper sources the library in two places), each nested ask refused: a handful, not thousands
is "a library that asks layout inside the wrapper: a few asks, bounded" yes "$([ "$(wc -l < "$TMP/loop-calls" 2>/dev/null)" -le 4 ] && echo yes)"
is "the refusal names the loop" yes "$(grep -q "asked from inside a layout call's own wrapper" "$TMP/loop-err" 2>/dev/null && echo yes)"
# a marker whose wrapper has exec'd or ended (a detached child asking later) is no loop
is "a stale marker: answered" "own layout shape" "$(KARO_GATE_IN_LAYOUT=999999999 lgate layout shape)"

# 6. THE COORDINATOR'S TREE RUNS DEVELOP'S COPY, whatever it has checked out or edited, and builds none (the GM, 2026-12-24); that develop's
# may be older than the data there is a line's to say (test-karo-gate.10.sh)
git -C "$C" update-ref refs/heads/develop "$d6"
develop v10; refresh
git -C "$C" checkout -q --detach develop
cgate() { KARO_GATE_TARGET="$TMP/c-target" "$C/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }
is "switch home at develop: a check runs the tools" "develop v9 karo-gate check x" "$(cgate check x)"
rm -f "$OWN_CALLS"
echo c > "$C/rust/gate/crates/checks/lib.rs"; git -C "$C" commit -qm staging -- rust/gate/crates/checks/lib.rs
is "switch home past develop in the checks crate: the tools still" "develop v9 karo-gate check x" "$(cgate check x)"
is "a runner's call too" "develop v9 karo-gate check x" "$(KARO_GATE_TOOLS=1 cgate check x)"
echo d > "$C/rust/gate/crates/rustc/lib.rs"; echo n > "$C/rust/gate/crates/lane/new.rs"
is "switch home, an uncommitted edit and a new file: the tools" "develop v9 karo-rust y, develop v9 karo-gate lane x" "$(cgate rust y), $(cgate lane x)"
is "none of them built a thing" 0 "$(owns)"
git -C "$C" checkout -q -- rust; rm -f "$C/rust/gate/crates/lane/new.rs"; git -C "$C" checkout -q --detach develop

# 9. NO BUILD OF STAGING'S TIP IS MADE AHEAD OF AN ASK (the GM, 2026-12-23): while staging holds a tool change develop lacks, a tree standing
# there runs develop's, and nothing is built; a builder's tree runs the nearest kept build
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.none_built_ahead.
staged_build() { cat "$OWN_CALLS.tools" 2>/dev/null | grep -cx "$1"; }
# staging <version> [<file> <text>]: staging moved to one commit past develop, as `develop` moves it
staging() {
  local w="$M/.worktrees/sw"; rm -rf "$w"; git -C "$C" worktree add -q --detach "$w" "${BASE:-develop}" 2>/dev/null
  echo "$1" > "$w/VERSION"; [ -n "${2:-}" ] && echo "$3" > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q -m "$1"; git -C "$w" update-ref refs/heads/staging HEAD; git -C "$C" worktree remove --force "$w"
}
look() { KARO_TOOLS_DIR="$TOOLS" HOME="$TMP" bash "$C/scripts/hooks/lib/tool-source.sh" check "$C"; }
develop v11; refresh; staging s1 rust/gate/lib.rs s1
pooled; tree staging; look
is "a builder's tree at staging, ahead of develop in a tool: the nearest kept build" "develop v9 karo-gate x 0" "$(lgate x) $(owns)"
roled land staging
is "a tree at staging, karo-rust's own sources develop's: develop's build of it" "develop v9 karo-rust y 0" "$(lgate rust y) $(owns)"
is "a tree at staging, ahead of develop in a tool: develop's, none built" "develop v9 karo-gate x 0" "$(lgate x) $(owns)"
tree staging; sleep 1
is "neither the look nor a tree's call built staging's tools" "0 no" "$(staged_build s1) $([ -e "$TOOLS/staging" ] && echo yes || echo no)"
staging s2; tree staging
is "staging moved, no tool changed: develop's kept build answers, nothing built" "develop v9 karo-gate x 0" "$(lgate x) $(owns)"

staging s4 rust/gate/lib.rs s4; tree staging
is "a hook's query at staging, ahead of develop in a tool: develop's, none built" "develop v9 karo-gate x 0" "$(KARO_GATE_HOOK=1 lgate x) $(owns)"
git -C "$C" update-ref refs/heads/develop "$(git -C "$C" rev-parse staging)"; refresh
is "develop promoted to staging's tip: its tools built then, once" "develop s4 karo-gate lane 1" "$(KARO_GATE_TOOLS=1 cgate lane) $(staged_build s4)"

# 10. PROMOTION'S CHECK TREE COMPILES NOTHING (the GM, 2026-12-24): with no build kept at all it waits for develop's (489 T67), beside any
# kept build it waits for none, and with none to come it is refused
hide() { mkdir "$TMP/hid"; mv "$TOOLS"/good* "$TMP/hid/"; }
unhide() { rm -rf "$TOOLS"/good*; mv "$TMP/hid"/good* "$TOOLS/"; rmdir "$TMP/hid"; }
roled check
exec 7> "$TOOLS/lock"; flock 7; develop v20 rust/gate/lib.rs v20; tree
is "the check tree at develop, that build not made yet: the last kept, not waited for" "develop s4 karo-gate x 0" "$(lgate x 7>&-) $(owns)"
exec 7>&-; hide
is "...and with none kept: waited for and run" "develop v20 karo-gate x" "$(lgate x)"
is "...built once, none its own" "1 0" "$(staged_build v20) $(owns)"
unhide; refresh; echo b > "$L/rust/gate/lib.rs"
is "the check tree with a tool edited: the kept build, none its own" "develop v20 karo-gate x 0" "$(lgate x) $(owns)"

pooled  # a builder's tree is the one that waits for its own commit's build
# the refresh goes on to a newer develop under the one lock: the tree runs its own commit's build once kept, not waiting for the next
develop v22 rust/gate/lib.rs v22; dev22=$(git -C "$C" rev-parse develop); tree
mkdir "$TMP/kept"; cp "$TOOLS/good/"karo-* "$TMP/kept/"; echo "$dev22" > "$TMP/kept/commit"; echo "$C" > "$TMP/kept/clone"
printf '#!/usr/bin/env bash\necho "kept $*"\n' > "$TMP/kept/karo-gate"
exec 7> "$TOOLS/lock"; flock 7; hide
lgate x > "$TMP/waited" 7>&- & waiter=$!
for _ in $(seq 100); do [ -s "$TMP/waited" ] && break; sleep 0.02; done
is "none kept while the refresh holds the lock: no build of its own" "0 0" "$(wc -c < "$TMP/waited" | tr -d ' ') $(owns)"
mv -T "$TMP/kept" "$TOOLS/good.$dev22"; ln -s "good.$dev22" "$TOOLS/good"
timeout 20 tail --pid="$waiter" -f /dev/null
is "its commit's build kept, the lock still held: run at once" "kept x" "$(cat "$TMP/waited")"
mv "$TOOLS/good.$dev22" "$TMP/hid/"; ln -sfn "good.$dev22" "$TMP/hid/good"; rm "$TOOLS/good"; unhide
exec 7>&-; wait "$waiter"; refresh

# develop's tools that do not build, with none kept: the check tree refused, develop's build tried once; beside a kept one, that one, a
# hook's query too (489 T01)
roled check; develop v23 BREAK x; develop v24 rust/gate/lib.rs v24; tree; hide
is "develop's tools do not build, none kept: the check tree refused, none its own" " rc 1 0" "$(lgate x; echo " rc $?") $(owns)"
is "...in one line that names the copy it runs" 1 "$(KARO_GATE_TARGET="$TMP/b1-target" "$L/scripts/gates/karo-gate.sh" x 2>&1 | grep -c "refused - check compiles no karo-gate: it runs develop's kept copy")"
tree; lgate x > /dev/null
is "develop's tools do not build: tried once" 1 "$(staged_build v24)"
unhide; tree
is "...beside a kept one: that one, the query of a hook the same" "kept x, kept x 0" "$(lgate x), $(KARO_GATE_HOOK=1 lgate x) $(owns)"
git -C "$L" rm -q BREAK; echo v25 > "$L/VERSION"; git -C "$L" add -A; git -C "$L" commit -qm v25
git -C "$L" update-ref refs/heads/develop HEAD; refresh

pooled
# 11. THE RUST CHECKS' PROGRAM BESIDE AN EDIT OF A CRATE IT ONLY BUILDS ON (489 T66): a builder's tree at a develop commit that edits
# the guard's shared crate runs that commit's kept karo-rust - 56 rebuilds, 2,871 s, 2026-12-17 and 18 - and one line says so. So does one
# that edits the rustc, core or tree crate or the workspace's files, stands outside develop or at a commit with no kept build: the kept
# build nearest its HEAD (ten builds, 39 minutes, 2026-12-23). A role's tree runs develop's; a command the kept build lacks and the
# setting the line names build a builder's cheap one
btree() { tree "$@"; git -C "$L" checkout -q -B task/489-T66; }   # a builder's tree: on its task branch, as the handout leaves it
shared_edit() { echo "${1:-b}" > "$L/rust/guard/shared/lib.rs"; }
said() { KARO_GATE_TARGET="$TMP/b1-target" "$L/scripts/gates/karo-gate.sh" "$@" 2>&1 >/dev/null; }
develop v30 rust/gate/crates/core/lib.rs v30; refresh; dev30=$(git -C "$C" rev-parse develop)
btree; shared_edit
is "a builder's shared-crate edit: develop's kept karo-rust" "develop v30 karo-rust y" "$(lgate rust y)"
is "a builder's shared-crate edit: no build of its own" 0 "$(owns)"
line="karo-gate: karo-rust is develop's kept build, ${dev30:0:10}, without this tree's edits of the crates it builds on (the checks it runs compile them) (489 T66)"
is "its one line names the build's commit, and to a task that left the tool alone no setting" "$line" "$(said rust y)"
is "the program is handed the line, the tree and the build's id" "$line|$L|{\"commit\": \"$dev30\", \"dirty\": {}}" "$(lgate rust handed)"
is "said already in this make: not said again, still handed on" "|$line" "$(KARO_GATE_KEPT_SAID=1 said rust y)|$(KARO_GATE_KEPT_SAID=1 lgate rust handed | cut -d'|' -f1)"
shared_edit c
is "another shared-crate edit: the kept build still" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
is "the setting, the tool's own code unchanged: the kept build still" "develop v30 karo-rust y 0" "$(KARO_GATE_OWN_BUILD=1 lgate rust y) $(owns)"
is "...said" 1 "$(KARO_GATE_OWN_BUILD=1 said rust y | grep -c "^karo-gate: KARO_GATE_OWN_BUILD is passed over: this task has not changed the code of karo-rust, so a kept build runs")"
is "print-fresh: the kept build's path" "$TOOLS/good.$dev30/karo-rust 0" "$(KARO_GATE_PRINT_FRESH=1 lgate rust) $(owns)"
echo n > "$L/rust/gate/crates/rustc-tests.rs"; echo n > "$L/rust/gate/x.md"
is "a test and a note of the tool's are none of its code" "develop v30 karo-rust y 0" "$(KARO_GATE_OWN_BUILD=1 lgate rust y) $(owns)"
rm "$L/rust/gate/crates/rustc-tests.rs" "$L/rust/gate/x.md"
is "print-fresh for a run that judges the tree's code: the kept build's path still" "$TOOLS/good.$dev30/karo-rust" "$(KARO_SUITE_BUILD=own KARO_GATE_PRINT_FRESH=1 lgate rust)"
btree; shared_edit
is "the setting with a reason: the tree's own" "cheap y" "$(OWN_BUILD_OK="the kept one misreads this" KARO_GATE_OWN_BUILD=1 lgate rust y)"
btree; shared_edit
is "karo-gate over the same edit: the kept build, none its own" "develop v30 karo-gate x 0" "$(lgate x) $(owns)"
for k in core tree rustc; do
  btree; shared_edit; lgate rust y > /dev/null; before=$(owns)
  mkdir -p "$L/rust/gate/crates/$k"; echo n > "$L/rust/gate/crates/$k/new.rs"
  is "an edit of the $k crate, after a kept answer: the kept build still, none its own" "0 develop v30 karo-rust y 0" "${before:-0} $(lgate rust y) $(owns)"
done
any="karo-gate: karo-rust is a kept build, ${dev30:0:10}, without what this tree or its base changes in that program (its crates' own tests try the change); KARO_GATE_OWN_BUILD=1 builds and runs the tree's own"
is "its line says the program's own change is not in it" "$any" "$(said rust y)"
is "the program is handed that line, the tree and the build's id" "$any|$L|{\"commit\": \"$dev30\", \"dirty\": {}}" "$(lgate rust handed)"
is "the setting, over an edit of its own crate: the tree's own" "cheap y" "$(KARO_GATE_OWN_BUILD=1 lgate rust y)"
btree; mkdir -p "$L/rust/gate/crates/rustc"; echo n > "$L/rust/gate/crates/rustc/new.rs"
is "print-fresh, over an edit of its own crate: the tree's own" "$TMP/b1-target/cheap/karo-rust" "$(KARO_GATE_PRINT_FRESH=1 lgate rust)"
# the one case that builds: a command or a flag the tree's program has and the kept one lacks, which would answer a usage refusal
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "a command the tree adds, another command run: the kept build" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
is "a word no build knows: the kept build, which refuses it" "develop v30 karo-rust y --typo 0" "$(lgate rust y --typo) $(owns)"
is "a command the tree adds: its own" "cheap recount" "$(lgate rust recount)"
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "a flag the tree adds: its own" "cheap y --fast=2" "$(lgate rust y --fast=2)"
btree; mkdir -p "$L/rust/gate/crates/core/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/core/src/words.rs"
is "a word added in a crate the program only builds on: the kept build, no exception" "develop v30 karo-rust recount --fast 0" "$(lgate rust recount --fast) $(owns)"
btree; mkdir -p "$L/rust/gate/crates/checks/src"; echo '"new-check"' > "$L/rust/gate/crates/checks/src/words.rs"
is "a check the tree adds: karo-gate built, the cheap one" "cheap check new-check 1" "$(lgate check new-check) $(owns)"
is "another check: the kept build" "develop v30 karo-gate check x 1" "$(lgate check x) $(owns)"
btree; echo '"new-check"' > "$L/rust/guard/shared/words.rs"
is "the same word in a shared crate alone: the kept build" "develop v30 karo-gate check new-check 0" "$(lgate check new-check) $(owns)"
btree; shared_edit; echo b > "$L/rust/Cargo.lock"
is "an edit of the workspace's lockfile: the kept build" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
# A POOL TREE A HAND-IN DETACHED, or one handed out over a conflict, is a builder's still (b7 and b9, 2026-12-23)
tree; shared_edit
is "a pool tree on no branch: the kept karo-rust, none its own" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
for k in land review; do
  roled "$k"; shared_edit
  is "the $k tree: develop's, none its own" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
done
roled check; echo n > "$L/rust/gate/crates/core/new.rs"
is "the check tree, karo-rust's own crate changed: the kept build, none its own" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
is "...asked by the setting: the kept build still" "develop v30 karo-rust y 0" "$(KARO_GATE_OWN_BUILD=1 lgate rust y) $(owns)"
# a command or a flag that copy does not know: not run there, one line, no red, no build
mkdir -p "$L/rust/gate/crates/rustc/src" "$L/rust/gate/crates/checks/src"; echo '"recount" "--fast"' > "$L/rust/gate/crates/rustc/src/words.rs"
echo '"new-check"' > "$L/rust/gate/crates/checks/src/words.rs"
left() { printf "karo-gate.sh: not run in promotion: '%s' - develop's kept %s, %s, has no %s; left to validation" "$1" "$2" "${dev30:0:10}" "$3"; }
is "a command only the snapshot has: left to validation" "$(left recount karo-rust '"recount"') rc 0 0" "$(KARO_GATE_KEPT_SAID=1 said rust recount) rc $(lgate rust recount > /dev/null; echo $?) $(owns)"
is "a flag only the snapshot has: the same" "$(left "y --fast=2" karo-rust '"--fast"')" "$(KARO_GATE_KEPT_SAID=1 said rust y --fast=2)"
is "a check only the snapshot has, by an unbuilt recipe" "$(left "check new-check" karo-gate '"new-check"')" "$(KARO_GATE_TOOLS=1 KARO_GATE_STALE_OK=1 said check new-check)"
is "nothing of it on stdout" "" "$(lgate rust recount)"
is "a word no build knows: the kept build, which refuses it" "develop v30 karo-rust y --typo 0" "$(lgate rust y --typo) $(owns)"
pooled
builder() { (. "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_builder_tree "$1" && echo yes || echo no); }
for k in b1 b12 tool-rule; do
  mkdir -p "$TMP/as/.worktrees/$k" "$TMP/as/.git/worktrees/$k"; echo "gitdir: $TMP/as/.git/worktrees/$k" > "$TMP/as/.worktrees/$k/.git"
  is "$k is a tree work is done in" yes "$(builder "$TMP/as/.worktrees/$k")"
done
roles=$(sed -n '/^pub const ROLES: /,/\];/p' "$ROOT/rust/guard/shared/text/src/builder_pool.rs" | tr '\n' ' ' | sed 's/.*= \[//; s/\];.*//; s/COORDINATOR/coordinator/; s/CHECK_DEVELOP/check-develop/; s/CHECK/check/' | tr -d '",')
is "the roles are read from the pool's own list, on one line or several" 7 "$(wc -w <<< "$roles")"
for k in $roles pages2; do
  mkdir -p "$TMP/as/.worktrees/$k" "$TMP/as/.git/worktrees/$k"; echo "gitdir: $TMP/as/.git/worktrees/$k" > "$TMP/as/.worktrees/$k/.git"
  is "$k, a role's tree, is no builder's" no "$(builder "$TMP/as/.worktrees/$k")"
done
btree; echo c > "$L/docs/x.md"; git -C "$L" commit -qam docs; shared_edit
is "a HEAD outside develop and staging: the kept build" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
btree; shared_edit; lgate rust y > /dev/null; git -C "$L" commit -qam shared
is "the edit committed, after a kept answer: the kept build still" "develop v30 karo-rust y 0" "$(lgate rust y) $(owns)"
develop v31 rust/gate/crates/core/lib.rs v31; refresh; btree "$dev30"; shared_edit
is "a tree behind develop: its own commit's kept build" "develop v30 karo-rust y" "$(lgate rust y)"
btree "$dev30"; shared_edit; rm -rf "$TOOLS/good.$dev30"
is "its commit's build not kept: the nearest its HEAD holds, not a newer develop's" "develop v25 karo-rust y 0" "$(lgate rust y) $(owns)"
# THE ANSWER IS KEPT, a stamp a command line: asked again with nothing moved it compares nothing; an edit asks anew
btree; mkdir -p "$L/rust/gate/crates/rustc/src" "$TMP/gits"; echo n > "$L/rust/gate/crates/core/new.rs"; lgate rust recount > /dev/null
printf '#!/usr/bin/env bash\necho "$*" >> "%s/asked"\nexec %s "$@"\n' "$TMP/gits" "$(command -v git)" > "$TMP/gits/git"; chmod +x "$TMP/gits/git"
is "the same command again: the kept build, no compare" "develop v31 karo-rust recount 0" "$(PATH="$TMP/gits:$PATH" lgate rust recount) $(grep -cE ' (diff|grep|rev-list) ' "$TMP/gits/asked")"
# (two: whether the tool can answer it, and whether the task changed the tool)
is "a flag more is another question" 2 "$(PATH="$TMP/gits:$PATH" lgate rust recount --fast > /dev/null; grep -c ' rev-list ' "$TMP/gits/asked")"
echo '"recount"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "the command then added by the tree's own code: built" "cheap recount" "$(lgate rust recount)"
# WHY NO KEPT BUILD RAN (499 T84): the build's Phase line names the ask that failed, as `--kept-why`, for `make tool-builds`
printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$@" > "%s/phase-args"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
why() { rm -f "$TMP/phase-args"; KARO_TOOL_PHASE_GATE="$TMP/phase-gate" lgate "$@" > /dev/null; sed -n '/^--kept-why$/{n;p}' "$TMP/phase-args" 2>/dev/null; }
btree; mkdir -p "$L/rust/gate/crates/rustc/src"; echo '"recount"' > "$L/rust/gate/crates/rustc/src/words.rs"
is "the Phase line: the kept build has not the command" 'the kept build has no "recount"' "$(why rust recount)"
roled check; echo n > "$L/rust/gate/crates/core/new.rs"
is "the check tree, its own paths edited: no build, so no Phase line" "" "$(why rust y)"
pooled; tree; hide; git -C "$C" rev-parse develop > "$TOOLS/failed"
is "none kept and none to come, the Phase line: a command with no kept-build rule, the tool unchanged" "no kept-build rule (tool unchanged)" "$(why x)"
unhide; rm "$TOOLS/failed"
btree; shared_edit
is "the Phase line: the tool unchanged, its build asked with a reason" "own build asked (tool unchanged, built for: a reason here)" "$(OWN_BUILD_OK="a reason here" KARO_GATE_OWN_BUILD=1 why rust y)"
btree; shared_edit
is "...a blank reason is none" "own build asked (tool unchanged)" "$(OWN_BUILD_OK=" " KARO_GATE_OWN_BUILD=1 why rust y)"
btree; mkdir -p "$L/rust/gate/crates/rustc"; echo n > "$L/rust/gate/crates/rustc/new.rs"
is "the Phase line: the tree's own build asked" "own build asked" "$(KARO_GATE_OWN_BUILD=1 why rust y)"
# 12. A COMMAND WHOSE CRATES THE BUILDER DID NOT EDIT (489 T64): a builder's tree that edited another crate runs a kept build that holds
# the command's own crates and all they build on - 23 rebuilds, 1,857 s, 2026-12-17 and 18 - silently, being the same code. The crates
# are those the gate's dispatch runs for it: a task command the lane's, every command the dispatch, the close check's cohort and claims
w="$M/.worktrees/dw"; git -C "$C" worktree add -q "$w" develop 2>/dev/null
for k in plan plan_procedure task cohort claims measure; do
  mkdir -p "$w/rust/gate/crates/$k"; echo a > "$w/rust/gate/crates/$k/lib.rs"
  printf '[package]\nname = "%s"\n\n[dependencies]\nkaro_gate_core = { path = "../core" }\n' "$k" > "$w/rust/gate/crates/$k/Cargo.toml"
done
printf '[package]\nname = "lane"\n\n[dependencies]\nkaro_gate_task = { path = "../task" }\n' > "$w/rust/gate/crates/lane/Cargo.toml"
printf '[package]\nname = "rustc"\n\n[dependencies]\nkaro_gate_core = { path = "../core" }\n' > "$w/rust/gate/crates/rustc/Cargo.toml"
mkdir -p "$w/rust/gate/src"; echo a > "$w/rust/gate/src/lib.rs"
{ printf '[package]\nname = "gate"\n\n[dependencies]\n'; for k in checks plan lane cohort claims measure; do printf '%s = { path = "crates/%s" }\n' "$k" "$k"; done; } > "$w/rust/gate/Cargo.toml"
git -C "$w" add -A && git -C "$w" commit -qm manifests; git -C "$C" worktree remove --force "$w"
develop v32; refresh; dev32=$(git -C "$C" rev-parse develop)
edit() { echo "${2:-e}" > "$L/rust/gate/$1"; }   # edit <path under rust/gate> [<text>]
# kept_said <version> <word>...: the kept karo-gate ran though it lacks an edit of the command's own code: none built, and the line says so
kept_said() {
  local v=$1; shift
  is "$label" "develop $v karo-gate $* 0 1" "$(lgate "$@") $(owns) $(said "$@" | grep -c 'karo-gate is a kept build, .* without what this tree or its base changes in that program')"
}
btree; edit crates/lane/lib.rs
is "a lane edit, make decide's command: the kept build" "develop v32 karo-gate plan decide" "$(lgate plan decide)"
is "a lane edit, a check: the kept build" "develop v32 karo-gate check x" "$(lgate check x)"
is "a lane edit, commands that run none of it: no build of its own" 0 "$(owns)"
is "a kept build of the same code: nothing said" "" "$(said plan decide)"
is "the tree and the build's id are handed on" "|$L|{\"commit\": \"$dev32\", \"dirty\": {}}" "$(lgate check handed)"
is "no fresh binary is handed on: a later command of the edited crate asks for itself" "fresh=" "$(lgate check fresh)"
is "its kept answer pins no build (tools_prune keeps .tools-same.* alone)" "" "$(ls -A "$TMP/b1-target/tool" | grep '^\.tools-same')"
is "print-fresh, after a kept answer: the tree's own build, which a suite tests" "$TMP/b1-target/cheap/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 lgate)"
btree; edit crates/lane/lib.rs
is "KARO_GATE_OWN_BUILD=1: the tree's own" "cheap plan decide" "$(KARO_GATE_OWN_BUILD=1 lgate plan decide)"
# why UNBUILT in the project's make file names no kept build beside the setting (S1921); a runner's calls stay develop's whatever is exported
is "...beside a runner's setting: develop's" "develop v32 karo-gate plan decide" "$(KARO_GATE_TOOLS=1 KARO_GATE_STALE_OK=1 KARO_GATE_OWN_BUILD=1 lgate plan decide)"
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
is "a pool tree on no branch, a lane edit, a check: the kept build" "develop v32 karo-gate check x 0" "$(lgate check x) $(owns)"
roled land; edit crates/lane/lib.rs
is "the lane's tree: develop's" "develop v32 karo-gate check x 0" "$(lgate check x) $(owns)"
pooled
btree; edit crates/lane/lib.rs; git -C "$L" commit -qam lane
is "the lane edit committed: a check runs the kept build still" "develop v32 karo-gate check x" "$(lgate check x)"
btree; echo b > "$L/rust/guard/lib.rs"
is "a guard edit outside what karo-rust builds on: the kept karo-rust, nothing said" "develop v32 karo-rust y|" "$(lgate rust y)|$(said rust y)"
btree; edit crates/lane/lib.rs
is "a hook's query: the kept build, not skipped" "develop v32 karo-gate check x" "$(KARO_GATE_HOOK=1 lgate check x)"

# 13. A PAPERWORK COMMAND BESIDE AN EDIT OF A CRATE IT ONLY BUILDS ON (489 T65): in a builder's tree at a develop commit, the commands
# `tools_paperwork` names run that commit's kept karo-gate - 33 rebuilds, 2,879 s, 2026-12-17 and 18 - and one line says so; over an
# edit of the crate the command lives in the nearest kept build runs, its line the other one's
line="karo-gate: this command runs develop's kept build, ${dev32:0:10}, without this tree's edits of the crates it builds on (489 T65)"
while IFS='|' read -r words homes; do
  btree; shared_edit
  is "a shared-crate edit, $words: the kept build" "develop v32 karo-gate $words" "$(lgate $words)"
  is "a shared-crate edit, $words: kept again, none its own, the one line" "develop v32 karo-gate $words 0 $line" "$(lgate $words) $(owns) $(said $words)"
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
  is "an edit of the $k crate, which make decide only builds on: the kept build" "develop v32 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
done
btree; shared_edit
is "the program is handed the line, the tree and the build's id" "$line|$L|{\"commit\": \"$dev32\", \"dirty\": {}}" "$(lgate plan decide handed)"
is "the setting over a shared-crate edit: the kept build" "develop v32 karo-gate plan decide 0" "$(KARO_GATE_OWN_BUILD=1 lgate plan decide) $(owns)"
is "print-fresh over a shared-crate edit: the kept karo-gate" "$TOOLS/good.$dev32/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 lgate plan decide)"
tree; shared_edit
is "a paperwork command in a pool tree on no branch: the kept build" "develop v32 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
roled check; shared_edit
is "a paperwork command in the check tree: the kept build, none its own" "develop v32 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
pooled
btree; echo c > "$L/docs/x.md"; git -C "$L" commit -qam docs; shared_edit
is "a paperwork command at a HEAD outside develop: the kept build" "develop v32 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
btree; shared_edit; lgate plan decide > /dev/null; git -C "$L" commit -qam shared
is "a paperwork command, the edit committed after a kept answer: the kept build" "develop v32 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
develop v33 rust/gate/crates/core/lib.rs v33; refresh; btree "$dev32"; shared_edit
is "a paperwork command behind develop: its own commit's kept build" "develop v32 karo-gate plan decide" "$(lgate plan decide)"
btree "$dev32"; shared_edit; rm -rf "$TOOLS/good.$dev32"
is "a paperwork command, its commit's build not kept: the nearest its HEAD holds, not a newer develop's" "develop v31 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"

# 14. AN OLDER DEVELOP BUILD OF THE SAME OWN CODE (499 T78): a builder's tree on a develop commit the shared build skipped runs the newest
# kept build of a commit it descends from whose own crates are HEAD's - 16 builds, 2,513 s, in the day to 2026-12-20T22:29Z - and the line
# says it is an older commit's; one whose own crates differ, and a newer develop's (13, above), build the tree's own
develop v34 rust/guard/shared/lib.rs v34; refresh; dev34=$(git -C "$C" rev-parse develop)
develop v35 rust/guard/shared/lib.rs v35; dev35=$(git -C "$C" rev-parse develop)
git -C "$C" rev-parse develop > "$TOOLS/failed"   # develop's tip never built: the build develop moved past
older="develop's kept build, ${dev34:0:10} (of an older commit than this tree's ${dev35:0:10}, its own crates the same), without this tree's edits of"
btree; shared_edit
is "a skipped commit, a shared-crate edit: the older kept karo-rust, none its own" "develop v34 karo-rust y 0" "$(lgate rust y) $(owns)"
is "its line names the older build and the tree's commit" "karo-gate: karo-rust is $older the crates it builds on (the checks it runs compile them) (489 T66)" "$(said rust y)"
is "kept again: the same build and line, none its own" "develop v34 karo-rust y 0 karo-gate: karo-rust is $older" "$(lgate rust y) $(owns) $(said rust y | sed 's/ the crates it builds on.*//')"
btree; shared_edit
is "a skipped commit, make decide: the older kept build, the line" "develop v34 karo-gate plan decide 0 karo-gate: this command runs $older the crates it builds on (489 T65)" "$(lgate plan decide) $(owns) $(said plan decide)"
develop v36 rust/gate/crates/core/lib.rs v36; git -C "$C" rev-parse develop > "$TOOLS/failed"; btree; shared_edit
is "a skipped commit whose own crates moved since the older build (core, karo-rust's own): that build, none its own" "develop v34 karo-rust y 0" "$(lgate rust y) $(owns)"
btree; shared_edit
is "the same commit, make decide, which only builds on core: the older build" "develop v34 karo-gate plan decide" "$(lgate plan decide)"

develop v36b rust/gate/crates/core/lib.rs v36b; git -C "$C" rev-parse develop > "$TOOLS/failed"; roled check; shared_edit
is "the check tree, no kept build holding HEAD's paths: no build still, so no Phase line" "" "$(why rust y)"
pooled

# a hand-in on staging that develop lacks: the lane's tree and the check tree both run what develop built
staging s5 rust/guard/shared/lib.rs s5; roled land staging
is "the hand-in on staging, the lane's tree: develop's of both, none its own" "develop v34 karo-rust y, develop v34 karo-gate plan decide 0" "$(lgate rust y), $(lgate plan decide) $(owns)"
roled check staging
is "the hand-in on staging, the check tree: the kept build, none its own" "develop v34 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
pooled

# a shared build made between the tree's look at the kept ones and its ask whether one is owed: run, not built beside (489 T66). The
# git shim holds the tree's compare until develop's refresh, started by the same call, has ended, 10 s at the most
develop v36c rust/gate/lib.rs v36c; roled check; mkdir -p "$TMP/shim"
printf '#!/usr/bin/env bash\ncase "$*" in "-C %s diff --quiet"*) for _ in $(seq 100); do [ "$(cat "%s/good/commit" 2>/dev/null)" = %s ] && break; sleep 0.1; done ;; esac\nexec %s "$@"\n' \
  "$L" "$TOOLS" "$(git -C "$C" rev-parse develop)" "$(command -v git)" > "$TMP/shim/git"; chmod +x "$TMP/shim/git"
is "develop's shared build made during the tree's look: run, none its own" "develop v36c karo-gate x 0" "$(PATH="$TMP/shim:$PATH" lgate x) $(owns)"
pooled

# 13. A BUILDER'S TREE AT STAGING, AND THE COMPARE'S PRICE (516 T26). Trees are handed out at staging's tip, which develop lacks: the kept
# build of a commit HEAD holds answers there too - `make decide` stood in line for a compiler in a tree with no edit.
develop v37 rust/gate/crates/core/lib.rs v37; refresh; staging s7 rust/guard/shared/lib.rs s7; st7=$(git -C "$C" rev-parse staging)
btree staging; shared_edit
is "a builder's tree at staging, a shared-crate edit, make decide: develop's kept build, none its own" "develop v37 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
btree staging; shared_edit; echo e > "$L/rust/gate/crates/plan/lib.rs"
is "the same tree, the plan crate edited: that build still" "develop v37 karo-gate plan decide 0" "$(lgate plan decide) $(owns)"
# a tree brought to a kept build's sources by an edit not committed is that build's: a file changed, and one removed
btree "$st7"; git -C "$L" show develop:rust/guard/shared/lib.rs > "$TMP/shared.rs"; cp "$TMP/shared.rs" "$L/rust/guard/shared/lib.rs"
is "an uncommitted edit back to develop's: develop's build, none its own" "develop v37 karo-gate x 0" "$(lgate x) $(owns)"
develop v38 rust/gate/crates/core/extra.rs x; btree; rm "$L/rust/gate/crates/core/extra.rs"
is "an uncommitted removal back to a kept build's: that build, none its own" "develop v37 karo-gate x 0" "$(lgate x) $(owns)"
# one git process reads every kept build's paths: a tree that matches none asks no `git diff` of any
cat > "$TMP/shim/git" <<EOF
#!/usr/bin/env bash
for w in "\$@"; do [ -e "$TOOLS/good.\$w" ] && [[ "\$*" == *"diff --quiet"* ]] && echo "\$w" >> "$TMP/diffs"; done
exec $(command -v git) "\$@"
EOF
refresh; btree; echo own > "$L/rust/gate/crates/plan/lib.rs"; rm -f "$TMP/diffs"
is "a tree no kept build matches: the nearest" "develop v38 karo-gate plan decide" "$(PATH="$TMP/shim:$PATH" lgate plan decide)"
# (but the one of the good build, or of HEAD's, for a tree that differs from it in comments alone, 516 T51: two builds, however many are kept)
is "a tree no kept build matches: no git diff but the good build's and HEAD's" "several yes" \
  "$([ "$(ls -d "$TOOLS"/good.*/ | wc -l)" -gt 2 ] && echo several) $([ "$(sort -u "$TMP/diffs" 2>/dev/null | wc -l)" -le 2 ] && echo yes || sort "$TMP/diffs" | uniq -c | tr '\n' ' ')"
btree; printf '%s\n// a word\n' "$(cat "$L/rust/gate/crates/plan/lib.rs")" > "$L/rust/gate/crates/plan/lib.rs"
is "a tree that edited comments alone: the kept build, none its own" "0" "$(lgate plan decide > /dev/null; owns)"
# a tree that edited a tracked file no tool is compiled from, by the kept build's own list (526 T12); one on the list, and it builds or says so
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.rebuilt_on_program_change.
develop v39 rust/gate/crates/plan/tests.rs v39; refresh; good39=$(readlink -f "$TOOLS/good")
quiet39() { bash -c '. "$1"; tools_quiet "$2" "$3/compiled" "$(cat "$3/commit")" "" "$2/rust/gate" && echo same || echo moved' _ "$C/scripts/hooks/lib/tool-source.sh" "$L" "$good39"; }
btree; echo edit > "$L/rust/gate/crates/plan/tests.rs"; rm -f "$good39/compiled"
is "a test file edited, no list kept: the sources moved" "moved" "$(quiet39)"
echo rust/gate/crates/plan/lib.rs > "$good39/compiled"
is "a test file edited, not on the list: the same program" "same" "$(quiet39)"
is "and the tree runs the kept build, none its own" "0" "$(lgate plan decide > /dev/null; owns)"
printf '%s\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\n' "$(cat "$L/rust/gate/crates/plan/lib.rs")" > "$L/rust/gate/crates/plan/lib.rs"
is "a closing test module added to a file on the list: the same program" "same" "$(quiet39)"
echo more >> "$L/rust/gate/crates/plan/lib.rs"
is "a file on the list edited beside it: moved" "moved" "$(quiet39)"

# TWO RUNS OF ONE TREE AT ONCE (S1319): a whole second run goes by just as the first moves its new file into place (`mv` stands in for that
# moment). With one name for both the first's mv found none and said so, or the build's stamp took the later run's start.
twice() { # <body>: run, its errors printed, the libs sourced, `mv` running the body's `run` once more before its first move
  rm -rf "$TMP/twice"
  bash -c 'for f in build-slot tool-source; do . "$1/scripts/hooks/lib/$f.sh"; done; L=$2 T=$3 TOOLS=$KARO_TOOLS_DIR; mkdir -p "$T"
    mv() { if [ -z "${IN:-}" ]; then ( IN=1; run ); IN=1; fi; command mv "$@"; }
    eval "$4"' _ "$C" "$L" "$TMP/twice" "$1" 2>&1
}
btree; good=$(cat "$TOOLS/good/commit")
is "two runs at once keep the tree's match: both pass, one commit in the stamp, no file left" "ran $good s" \
  "$(twice 'run() { tools_same "$L" karo-gate "$T/s" "$L/rust/gate"; }; run; echo ran $(cat "$T/s") $(ls -A "$T")')"
is "...a builder's tree's match beside its edit" "ran $good $good s" \
  "$(twice 'run() { tools_beside "$L" karo-gate "$T/s" "$L/rust/gate/crates/plan" -- "$L/rust/gate"; }; run; echo ran $(cat "$T/s") $(ls -A "$T")')"
is "...a source edited after the first build began, before the second: newer than the first's stamp" "newer" \
  "$(twice 'IN=1; build_slot_began "$T/b" "$L"; sleep 0.03; : > "$T/edit"; sleep 0.03; ( build_slot_began "$T/b" "$L" ); build_slot_ended "$T/b" 0
    if [ "$T/edit" -nt "$T/b" ]; then echo newer; else echo older; fi')"
btree; mkdir -p "$L/rust/gate/crates/checks/src"; echo '"new-check"' > "$L/rust/gate/crates/checks/src/words.rs"
MV="$TMP/mv-shim"; mkdir -p "$MV"; cat > "$MV/mv" <<EOF
#!/usr/bin/env bash
case "\$*" in *cheap/karo-gate.new*) [ -n "\${IN:-}" ] || IN=1 "$L/scripts/gates/karo-gate.sh" check new-check > "$TMP/second" 2> /dev/null ;; esac
exec $(command -v mv) "\$@"
EOF
chmod +x "$MV/mv"
is "...a builder's cheap build put in place: both run it" "cheap check new-check, cheap check new-check" "$(PATH="$MV:$PATH" lgate check new-check), $(cat "$TMP/second")"
# S1356: would catch a match stamped with the time it was written, not the time its compare began: an edit made between the two read as older
mkdir -p "$TMP/shim-edit"; cat > "$TMP/shim-edit/git" <<EOS
#!/usr/bin/env bash
$(command -v git) "\$@"; rc=\$?
case "\$*" in *"diff --quiet"*) echo "fn during() {}" >> "$L/rust/gate/crates/plan/lib.rs" ;; esac
exit \$rc
EOS
chmod +x "$TMP/shim-edit/git"; btree
during() { rm -f "$TMP"/during*; bash -c '. "$1"; tools_at ""; L=$2 T=$3 p=$PATH; PATH=$4:$PATH; '"$1"' && echo matched; PATH=$p; '"$2"' && echo missed || echo asked' \
  _ "$C/scripts/hooks/lib/tool-source.sh" "$L" "$TMP/during" "$TMP/shim-edit" | paste -sd' '; }
is "an edit made while the tree is compared: matched, then asked again" "matched asked" \
  "$(during 'tools_same "$L" karo-gate "$T" "$L/rust/gate"' 'tools_same_kept "$L" karo-gate "$T" "$L/rust/gate"')"
btree
is "...a builder's tree's match beside its edit the same" "matched asked" \
  "$(during 'tools_beside "$L" karo-gate "$T" "$L/rust/gate/crates/plan" -- "$L/rust/gate"' 'tools_beside_kept "$L" karo-gate "$T" "$L/rust/gate/crates/plan"')"

[ "$FAILED" -eq 0 ] && echo "test-karo-gate.6.sh: all passed"
exit "$FAILED"
