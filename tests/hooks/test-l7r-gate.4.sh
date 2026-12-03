#!/usr/bin/env bash
# test-l7r-gate.4.sh - the fourth shard of l7r-gate.sh's suite: THE TOOLS FROM DEVELOP (feature 464 T62; scripts/hooks/lib/tool-source.sh).
# A scratch clone (its main worktree, a pool-style linked tree, a `develop` branch and the tiers' record) beside two fake cargos - the
# tree's own build answers `own`, the tools' build answers `develop <the VERSION file it was built from>` - so the redirect, the record
# switching it on and off, the refresh never waited on but by the runners' query, and a develop that does not pass kept off with the
# last good build in use, are each decided in milliseconds.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

C="$TMP/clone"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate" "$C/dev"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$C/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/tool-source.sh" "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$C/scripts/hooks/lib/"
: > "$C/rust/Cargo.toml"; : > "$C/rust/Cargo.lock"; echo v1 > "$C/VERSION"; : > "$C/rust/gate/lib.rs"
record() { printf '{\n  "hand-in-base": {\n    "state": "%s",\n    "why": "t"\n  }\n}\n' "$1" > "$C/dev/switches.json"; }
record origin
git init -q -b main "$C" && git -C "$C" add -A && git -C "$C" commit -qm base && git -C "$C" branch develop
# develop <version> [file]: develop moved one commit, its VERSION <version>, with [file] (BREAK: does not compile; BADCHECK: fails the
# guard's self-check) and without the others
develop() {
  local w="$TMP/dw"; rm -rf "$w"; git -C "$C" worktree add -q "$w" develop 2>/dev/null
  echo "$1" > "$w/VERSION"; rm -f "$w/BREAK" "$w/BADCHECK"; [ -n "${2:-}" ] && : > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q --allow-empty -m "$1"; git -C "$C" worktree remove --force "$w"
}

# the tree's own cargo: `own`
cat > "$TMP/cargo-own" <<'EOF'
#!/usr/bin/env bash
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "own $*"\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOF
# the tools' cargo: a build of what its working directory (the tools' src) holds, each call counted
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
echo build >> "$CALLS"
[ -e BREAK ] && { echo "error[E0308]: mismatched types" >&2; exit 101; }
v=$(cat VERSION); check=0; [ -e BADCHECK ] && check=1
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit %s\necho "develop %s guard"\n' "$check" "$v" > "$CARGO_TARGET_DIR/tool/l7r-guard"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
unset L7R_GATE_FRESH  # make hooks-test names its own tree's build so; the cases below say when a call carries it
export L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_CARGO="$TMP/cargo-tools" CALLS="$TMP/calls" \
  L7R_GATE_TARGET="$TMP/own-target" L7R_GATE_CARGO="$TMP/cargo-own"
gate() { "$C/scripts/gates/l7r-gate.sh" "$@" 2>/dev/null; }
# settle [sha]: the detached refresh ended. Given the sha a refresh was started for, it first waits (30 s at most) for that refresh's
# own start - build.log's "building develop's <sha>" line - since the setsid'd refresh can reach the lock after this does, and a lock
# taken before it says nothing of it (464 T119: case 2 read `own x` once in 21 runs on 2026-11-30)
settle() {
  local i=0
  if [ -n "${1:-}" ]; then
    until grep -qs "building develop's ${1:0:10} " "$TOOLS/build.log" || [ "$i" -ge 300 ]; do sleep 0.1; i=$((i + 1)); done
  fi
  flock -w 30 "$TOOLS/lock" true 2>/dev/null
}
calls() { wc -l < "$CALLS" 2>/dev/null | tr -d ' ' || echo 0; }

# 1. under origin nothing moves: the tree's own build, no tools on
is "origin: the tree's own gate" "own x" "$(gate x)"
[ -e "$TOOLS/on" ]; is "origin: no tools on" 1 $?

# 2. staged: the first call starts the refresh and does not wait for it - its own build answers; the next, after it, develop's
record staged; develop v1
dev1=$(git -C "$C" rev-parse develop)
out=$(gate x); settle "$dev1"
is "staged, none built yet: the call runs its own build, never waiting" "own x" "$out"
is "staged: the refresh built develop's tip" "develop v1 l7r-gate x" "$(gate x)"
is "staged: the rust verb is develop's l7r-rust" "develop v1 l7r-rust y" "$(gate rust y)"
is "staged: built once" 1 "$(calls)"
is "staged: the good build's id names develop's tip" "{\"commit\": \"$dev1\", \"dirty\": {}}" "$(cat "$TOOLS/good/l7r-gate.build.json")"

# 3. what asks for THIS tree's build is not redirected: a print-fresh (hooks-test), a fresh-binary call, a linked tree's own make
is "print-fresh: the tree's own binary" "$TMP/own-target/tool/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 gate)"
L=$TMP/linked; git -C "$C" worktree add -q --detach "$L" develop 2>/dev/null
mkdir -p "$L/scripts/gates" "$L/scripts/hooks/lib"; cp "$C/scripts/gates/l7r-gate.sh" "$L/scripts/gates/"; cp "$C/scripts/hooks/lib/"*.sh "$L/scripts/hooks/lib/"
echo edit >> "$L/rust/gate/lib.rs"  # a tree whose tool sources match a good build shares it (461 T213, test-l7r-gate.6.sh)
is "a linked tree that edits a tool source: its own build" "own x" "$(L7R_GATE_TARGET="$TMP/linked-target" "$L/scripts/gates/l7r-gate.sh" x 2>/dev/null)"
is "fresh-binary call naming this tree's build (hooks-test): its own" "own x" "$(L7R_GATE_FRESH="$TMP/own-target/tool/l7r-gate" gate x)"
is "fresh-binary call naming the tools' build (a gate process's later call): develop's" "develop v1 l7r-gate x" "$(L7R_GATE_FRESH="$TOOLS/good/l7r-gate" gate x)"
# a second staged clone does not take the tools while the first stands
C2="$TMP/clone2"; git clone -q "$C" "$C2" 2>/dev/null; git -C "$C2" branch -q develop origin/develop
mkdir -p "$C2/dev"; cp "$C/dev/switches.json" "$C2/dev/"
L7R_GATE_TARGET="$TMP/c2-target" "$C2/scripts/gates/l7r-gate.sh" x > /dev/null 2>&1; settle
is "a second clone: the tools stay the first's" "$C" "$(cat "$TOOLS/on")"
# 4. the runners' query and run (L7R_GATE_TOOLS=1) are the tools', from any tree of the clone
is "a runner's query from a linked tree: the tools' binary" "$TOOLS/good/l7r-gate" "$(L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 "$L/scripts/gates/l7r-gate.sh" 2>/dev/null)"
is "a runner's run from a linked tree: develop's" "develop v1 l7r-gate lane" "$(L7R_GATE_TOOLS=1 "$L/scripts/gates/l7r-gate.sh" lane 2>/dev/null)"

# 5. develop that does not compile: the runners' query waits for it, it is kept off, the last good build stays in use, one line says
# so once, and it is not built again until develop moves
develop v2 BREAK; dev2=$(git -C "$C" rev-parse develop)
is "broken develop: the query waits and names the last good build" "$TOOLS/good/l7r-gate" "$(L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 gate)"
is "broken develop: still v1's" "develop v1 l7r-gate x" "$(gate x)"
is "broken develop: stamped failed" "$dev2" "$(cat "$TOOLS/failed")"
err=$(L7R_GATE_TOOLS=1 "$C/scripts/gates/l7r-gate.sh" x 2>&1 >/dev/null)
is "broken develop: one line says so (said already by the call before)" "" "$err"
develop v2b BREAK
err=$(L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 "$C/scripts/gates/l7r-gate.sh" 2>/dev/null >/dev/null; "$C/scripts/gates/l7r-gate.sh" x 2>&1 >/dev/null)
case $err in *"did not build"*"kept off: the tools stay on develop's ${dev1:0:10}"*) is "broken develop: the notice" ok ok ;; *) is "broken develop: the notice" "...kept off..." "$err" ;; esac
is "broken develop: the notice said once" "" "$("$C/scripts/gates/l7r-gate.sh" x 2>&1 >/dev/null)"
n=$(calls); gate x >/dev/null; gate x >/dev/null; settle
is "broken develop: not built again until develop moves" "$n" "$(calls)"

# 6. a build that fails the guard's self-check is kept off the same way
develop v3 BADCHECK
L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 gate >/dev/null
is "self-check failed: v1's still" "develop v1 l7r-gate x" "$(gate x)"
case $(cat "$TOOLS/build.log") in *"failed l7r-guard --self-check"*) is "self-check failed: said" ok ok ;; *) is "self-check failed: said" said "$(tail -2 "$TOOLS/build.log")" ;; esac

# 7. a good develop again: the tools move, and a file develop did not change keeps its time (no full rebuild)
was=$(stat -c %Y.%y "$TOOLS/src/rust/Cargo.toml")
develop v4
L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 gate >/dev/null
is "good develop: the tools move" "develop v4 l7r-gate x" "$(gate x)"
is "good develop: an unchanged file is not rewritten" "$was" "$(stat -c %Y.%y "$TOOLS/src/rust/Cargo.toml")"
[ -e "$TOOLS/src/BADCHECK" ]; is "good develop: a file develop removed is removed" 1 $?

# 8. back to origin: the tools go off and every call is its tree's own again
record origin
is "origin again: the tree's own gate" "own x" "$(gate x)"
[ -e "$TOOLS/on" ]; is "origin again: the tools are off" 1 $?

# 9. THE LAYOUT IS THE RESOLVER'S, IN BOTH SHAPES (feature 463 T071): tool-source.sh is `l7r-gate.sh layout`'s own launcher, so it reads
# the files the resolver reads itself - and its every answer is pinned here to the real gate's `layout switch-home` and `layout common`,
# asked in the tree (the tree's own build, the fixture's seams off). Today's shape is the clone above; the new one a checkout whose
# trees stand under `.worktrees/`, the registry naming the coordinator's tree.
lay() { (cd "$1" && env -u L7R_GATE_TARGET -u L7R_GATE_CARGO -u L7R_TOOLS_DIR -u L7R_TOOLS_CARGO "$ROOT/scripts/gates/l7r-gate.sh" layout "$2" </dev/null); }
ts() { (. "$C/scripts/hooks/lib/tool-source.sh"; tools_clone_of "$1"; printf '%s %s' "$TOOLS_CLONE" "$TOOLS_COMMON"); }
want() { printf '%s %s' "$(lay "$1" switch-home)" "$(lay "$1" common)"; }
CR=$(cd "$C" && pwd -P); LT="$TMP/clone-b1"; git -C "$C" worktree add -q --detach "$LT" 2>/dev/null
is "clone shape: the clone's switch home and common directory are the resolver's" "$CR $CR/.git" "$(ts "$CR")"
is "...and the resolver agrees" "$(want "$CR")" "$(ts "$CR")"
is "clone shape: a linked tree's are the clone's, as the resolver's" "$(want "$LT")" "$(ts "$(cd "$LT" && pwd -P)")"
N="$TMP/n"; git init -q -b main "$N" && git -C "$N" commit -q --allow-empty -m base && git -C "$N" branch develop
NR=$(cd "$N" && pwd -P); CO="$NR/.worktrees/coordinator"; B1="$NR/.worktrees/b1"
git -C "$N" worktree add -q --detach "$CO" && git -C "$N" worktree add -q --detach "$B1"
is "new layout, the registry silent: today's answer, the checkout, as the resolver's" "$(want "$CO")" "$(ts "$CO")"
is "...that answer is the checkout and its .git" "$NR $NR/.git" "$(ts "$CO")"
# the registry as the pool writes it (serde_json, pretty): a builder's tree, then the coordinator's
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "463",\n      "tasks": [\n        "T071"\n      ],\n      "since": "t"\n    },\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$B1" "$CO" > "$NR/.git/builder-pool.json"
for t in "$CO" "$B1" "$NR"; do
  is "new layout: ${t#"$TMP"/}'s switch home is the coordinator's tree and its common directory the checkout's, as the resolver's" "$(want "$t")" "$(ts "$t")"
done
is "...that switch home is the coordinator's tree" "$CO $NR/.git" "$(ts "$B1")"
# a coordinator held beside another task is no coordinator (the resolver's `Tree::coordinator`: held by that word alone)
sed -i 's/"coordinator"/"coordinator",\n        "T9"/' "$NR/.git/builder-pool.json"
is "a tree held by coordinator and a task is not the coordinator's, as the resolver says" "$(want "$B1")" "$(ts "$B1")"
# develop's tip is read from the common directory: the coordinator's `.git` is a worktree's file
mkdir -p "$CO/dev"; printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > "$CO/dev/switches.json"
is "new layout: develop's tip read through the coordinator's tree, from the common directory" "$(git -C "$N" rev-parse develop)" \
  "$(. "$C/scripts/hooks/lib/tool-source.sh"; tools_develop "$CO"; printf %s "$TOOLS_WANT")"
git -C "$N" pack-refs --all
is "...and from its packed refs" "$(git -C "$N" rev-parse develop)" \
  "$(. "$C/scripts/hooks/lib/tool-source.sh"; tools_develop "$CO"; printf %s "$TOOLS_WANT")"
# another clone's `on` is kept while its tree stands: the coordinator's tree, whose `.git` is a file, stands
T9="$TMP/t9"; mkdir -p "$T9"; printf '%s\n' "$CO" > "$T9/on"
record staged  # (under origin tools_check returns before it reads `on` at all)
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T9; tools_check "$CR" )
record origin
is "an 'on' naming a standing coordinator's tree (a .git file) is not taken" "$CO" "$(cat "$T9/on")"

# 10. A CLONE THAT IS NOT THE SWITCH HOME DOES NOT HOLD `on` (463 T147): after step 8's cutover `on` kept naming the PARKED clone - it
# stood, so tools_check would not take it - and develop's shared build froze for ~11 h (2026-12-02 19:50Z to 2026-12-03 06:38Z) while
# every tree built its own. A clone whose common directory holds the cutover's parked-pending marker holds nothing; against a
# registry's switch home (the coordinator's tree), a clone whose registry names no coordinator holds nothing either.
sed -i '/"T9"/d; s/"coordinator",$/"coordinator"/' "$NR/.git/builder-pool.json"
is "(the registry's coordinator again, as the cutover reserves it)" "$CO $NR/.git" "$(ts "$B1")"
record staged
T10="$TMP/t10"; mkdir -p "$T10"; printf '%s\n' "$CR" > "$T10/on"; git -C "$N" rev-parse develop > "$T10/failed"
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO" )
is "the switch home takes 'on' from a standing clone whose registry names no coordinator" "$CO" "$(cat "$T10/on")"
P="$TMP/parked"; git clone -q "$C" "$P" 2>/dev/null; PR=$(cd "$P" && pwd -P)
printf '{"since":"t","coordinator":"%s"}' "$CO" > "$PR/.git/layout-parked-pending"
printf '%s\n' "$PR" > "$T10/on"; git -C "$C" rev-parse develop > "$T10/failed"
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CR" )
is "a clone takes 'on' from a parked clone (the cutover's marker in its .git)" "$CR" "$(cat "$T10/on")"
# ...while a standing registry's switch home still holds it against another
printf '%s\n' "$CO" > "$T10/on"
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CR" )
is "a standing coordinator's tree still holds 'on' against an old-shape clone" "$CO" "$(cat "$T10/on")"
# THE NEW CLONE IS NOT SERVED ANOTHER CLONE'S GOOD BUILD (463 T147's hazard): 'on' taken while 'good' was built before the cutover put
# every session on a tool that did not know the new layout. Until a build of the new clone's develop passes, each tree runs its own.
dn=$(git -C "$N" rev-parse develop); old=0000000000000000000000000000000000000001
mkdir -p "$T10/good.$old"; printf '%s\n' "$old" > "$T10/good.$old/commit"; printf '%s\n' "$PR" > "$T10/good.$old/clone"
printf '#!/usr/bin/env bash\n' > "$T10/good.$old/l7r-gate"; chmod +x "$T10/good.$old/l7r-gate"; ln -sfn "good.$old" "$T10/good"
printf '%s\n' "$PR" > "$T10/on"; printf '%s\n' "$dn" > "$T10/failed"  # (no refresh started: develop's tip stamped failed)
got=$(. "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO"; tools_use "$CO" l7r-gate; printf %s "$TOOLS_BIN")
is "'on' taken from another clone: the old clone's good build is not served" "" "$got"
is "...'on' is the new clone's" "$CO" "$(cat "$T10/on")"
# a good build of the very commit the new clone's develop holds is the same program: it is served, and stamped the new clone's
mkdir -p "$T10/good.$dn"; printf '%s\n' "$dn" > "$T10/good.$dn/commit"; printf '%s\n' "$PR" > "$T10/good.$dn/clone"
printf '#!/usr/bin/env bash\n' > "$T10/good.$dn/l7r-gate"; chmod +x "$T10/good.$dn/l7r-gate"; ln -sfn "good.$dn" "$T10/good"
got=$(. "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO"; tools_use "$CO" l7r-gate; printf %s "$TOOLS_BIN")
is "a good build of the new clone's develop tip: served" "$T10/good/l7r-gate" "$got"
is "...and stamped the new clone's" "$CO" "$(cat "$T10/good/clone" 2>/dev/null)"
# the refresh stamps the clone it built from (case 2's build, in the clone above)
is "the refresh stamps its build with the clone it came from" "$(cat "$TOOLS/on" 2>/dev/null || echo "$C")" "$(cat "$TOOLS/good/clone" 2>/dev/null)"
record origin

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.4.sh: all passed"
exit "$FAILED"
