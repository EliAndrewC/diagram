#!/usr/bin/env bash
# test-karo-gate.4.sh - the fourth shard of karo-gate.sh's suite: THE TOOLS FROM DEVELOP (feature 464 T62; scripts/hooks/lib/tool-source.sh).
# A scratch checkout in the new shape (476 T69: the coordinator's tree under its `.worktrees/`, the registry naming it, a builder's tree
# beside it, a `develop` branch) beside two fake cargos - the tree's own build answers
# `own`, the tools' build answers `develop <the VERSION file it was built from>` - so the redirect, on where `develop` stands and off where it does not,
# the refresh never waited on but by the runners' query, and a develop that does not pass kept off with the last good build in use,
# are each decided in milliseconds.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

# checkout <dir>: a checkout whose committed files are the gate's launcher and fake sources, its coordinator's tree <dir>/.worktrees/
# coordinator and a builder's <dir>/.worktrees/b1, the registry as the pool writes it (serde_json, pretty) naming both
checkout() {
  local m=$1
  mkdir -p "$m/scripts/gates" "$m/scripts/hooks/lib" "$m/rust/gate" "$m/.settings"
  cp "$ROOT/scripts/gates/karo-gate.sh" "$m/scripts/gates/"
  cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$m/scripts/hooks/lib/"
  : > "$m/rust/Cargo.toml"; : > "$m/rust/Cargo.lock"; echo v1 > "$m/VERSION"; : > "$m/rust/gate/lib.rs"
  git init -q -b main "$m" && git -C "$m" add -A && git -C "$m" commit -qm base && git -C "$m" branch develop
  echo .worktrees/ >> "$m/.git/info/exclude"
  git -C "$m" worktree add -q --detach "$m/.worktrees/coordinator" && git -C "$m" worktree add -q --detach "$m/.worktrees/b1" develop
  printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "476",\n      "tasks": [\n        "T69"\n      ],\n      "since": "t"\n    },\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$m/.worktrees/b1" "$m/.worktrees/coordinator" > "$m/.git/builder-pool.json"
}
M="$TMP/main"; checkout "$M"; C="$M/.worktrees/coordinator"
# tools off: the checkout has no develop; tools on: the develop it had is back
tools() {
  if [ "$1" = off ]; then git -C "$M" rev-parse develop > "$TMP/develop-was"; git -C "$M" update-ref -d refs/heads/develop
  else git -C "$M" update-ref refs/heads/develop "$(cat "$TMP/develop-was")"; fi
}
# develop <version> [file]: develop moved one commit, its VERSION <version>, with [file] (BREAK: does not compile; BADCHECK: fails the
# guard's self-check) and without the others
develop() {
  local w="$M/.worktrees/dw"; rm -rf "$w"; git -C "$C" worktree add -q "$w" develop 2>/dev/null
  echo "$1" > "$w/VERSION"; rm -f "$w/BREAK" "$w/BADCHECK"; [ -n "${2:-}" ] && : > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q --allow-empty -m "$1"; git -C "$C" worktree remove --force "$w"
}

# the tree's own cargo: `own`
cat > "$TMP/cargo-own" <<'EOF'
#!/usr/bin/env bash
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\necho "own $*"\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOF
# the tools' cargo: a build of what its working directory (the tools' src) holds, each call counted
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
echo build >> "$CALLS"
[ -e BREAK ] && { echo "error[E0308]: mismatched types" >&2; exit 101; }
v=$(cat VERSION); check=0; [ -e BADCHECK ] && check=1
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit %s\necho "develop %s guard"\n' "$check" "$v" > "$CARGO_TARGET_DIR/tool/karo-guard"
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
unset KARO_GATE_FRESH  # make hooks-test names its own tree's build so; the cases below say when a call carries it
# a caller's own: with STALE_OK inherited, a tree that edits a tool source ran develop's build where its own was wanted (511 T18, 2026-12-23)
unset KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_TOOLS KARO_GATE_TOOLS_AHEAD KARO_GATE_HOOK KARO_GATE_PRINT_FRESH KARO_GATE_OWN_BUILD
export KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo-tools" CALLS="$TMP/calls" \
  KARO_GATE_TARGET="$TMP/own-target" KARO_GATE_CARGO="$TMP/cargo-own"
gate() { "$C/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }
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

# 1. with no develop nothing moves: the tree's own build, no tools on
tools off
is "no develop: the tree's own gate" "own x" "$(gate x)"
[ -e "$TOOLS/on" ]; is "no develop: no tools on" 1 $?

# 2. develop there, with no setting that says so (S2147): the first call, with nothing kept yet, waits for develop's refresh and builds none; every later one runs what is kept
tools on; develop v1
dev1=$(git -C "$C" rev-parse develop)
out=$(gate x); settle "$dev1"
is "staged, none kept yet: the call waits for develop's and builds none of its own" "develop v1 karo-gate x" "$out"
is "staged: the refresh built develop's tip" "develop v1 karo-gate x" "$(gate x)"
is "staged: the rust verb is develop's karo-rust" "develop v1 karo-rust y" "$(gate rust y)"
is "staged: built once" 1 "$(calls)"
is "staged: the good build's id names develop's tip" "{\"commit\": \"$dev1\", \"dirty\": {}}" "$(cat "$TOOLS/good/karo-gate.build.json")"

# 3. every call of a tree that is no builder's runs develop's: a print-fresh (hooks-test) names it by its commit's folder, a fresh-binary
# call runs it, and so does a lane's tree with an edit; a builder's runs a kept one (test-karo-gate.6.sh)
is "print-fresh: develop's, by its commit" "$TOOLS/good.$dev1/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 gate)"
L="$M/.worktrees/b1"
echo edit >> "$L/rust/gate/lib.rs"  # a tree whose tool sources match a good build shares it (461 T213, test-karo-gate.6.sh)
is "a builder's tree that edits a tool source: a kept build" "develop v1 karo-gate x" "$(KARO_GATE_TARGET="$TMP/linked-target" "$L/scripts/gates/karo-gate.sh" x 2>/dev/null)"
git -C "$M" worktree add -q --detach "$M/.worktrees/land" "$(git -C "$L" rev-parse HEAD)" 2>/dev/null; echo edit >> "$M/.worktrees/land/rust/gate/lib.rs"
is "a lane's tree that edits a tool source: develop's" "develop v1 karo-gate x" "$(KARO_GATE_TARGET="$TMP/land-target" "$M/.worktrees/land/scripts/gates/karo-gate.sh" x 2>/dev/null)"
is "fresh-binary call naming this tree's build: develop's still" "develop v1 karo-gate x" "$(KARO_GATE_FRESH="$TMP/own-target/tool/karo-gate" gate x)"
is "fresh-binary call naming the tools' build (a gate process's later call): develop's" "develop v1 karo-gate x" "$(KARO_GATE_FRESH="$TOOLS/good/karo-gate" gate x)"
# a second checkout's coordinator does not take the tools while the first's stands
M2="$TMP/main2"; checkout "$M2"; C2="$M2/.worktrees/coordinator"
KARO_GATE_TARGET="$TMP/c2-target" "$C2/scripts/gates/karo-gate.sh" x > /dev/null 2>&1; settle
is "a second checkout: the tools stay the first's coordinator's" "$C" "$(cat "$TOOLS/on")"
# 4. the runners' query and run (KARO_GATE_TOOLS=1) are the tools', from any tree of the checkout
is "a runner's query from a builder's tree: the tools' binary" "$TOOLS/good/karo-gate" "$(KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 "$L/scripts/gates/karo-gate.sh" 2>/dev/null)"
is "a runner's run from a builder's tree: develop's" "develop v1 karo-gate lane" "$(KARO_GATE_TOOLS=1 "$L/scripts/gates/karo-gate.sh" lane 2>/dev/null)"

# 5. develop that does not compile: the runners' query waits for it, it is kept off, the last good build stays in use, one line says
# so once, and it is not built again until develop moves
develop v2 BREAK; dev2=$(git -C "$C" rev-parse develop)
is "broken develop: the query waits and names the last good build" "$TOOLS/good/karo-gate" "$(KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 gate)"
is "broken develop: still v1's" "develop v1 karo-gate x" "$(gate x)"
is "broken develop: stamped failed" "$dev2" "$(cat "$TOOLS/failed")"
err=$(KARO_GATE_TOOLS=1 "$C/scripts/gates/karo-gate.sh" x 2>&1 >/dev/null)
is "broken develop: one line says so (said already by the call before)" "" "$err"
develop v2b BREAK
err=$(KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 "$C/scripts/gates/karo-gate.sh" 2>/dev/null >/dev/null; "$C/scripts/gates/karo-gate.sh" x 2>&1 >/dev/null)
case $err in *"did not build"*"kept off: the tools stay on develop's ${dev1:0:10}"*) is "broken develop: the notice" ok ok ;; *) is "broken develop: the notice" "...kept off..." "$err" ;; esac
is "broken develop: the notice said once" "" "$("$C/scripts/gates/karo-gate.sh" x 2>&1 >/dev/null)"
n=$(calls); gate x >/dev/null; gate x >/dev/null; settle
is "broken develop: not built again until develop moves" "$n" "$(calls)"

# 6. a build that fails the guard's self-check is kept off the same way
develop v3 BADCHECK
KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 gate >/dev/null
is "self-check failed: v1's still" "develop v1 karo-gate x" "$(gate x)"
case $(cat "$TOOLS/build.log") in *"failed karo-guard --self-check"*) is "self-check failed: said" ok ok ;; *) is "self-check failed: said" said "$(tail -2 "$TOOLS/build.log")" ;; esac

# 7. a good develop again: the tools move, and a file develop did not change keeps its time (no full rebuild)
was=$(stat -c %Y.%y "$TOOLS/src/rust/Cargo.toml")
develop v4
KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 gate >/dev/null
is "good develop: the tools move" "develop v4 karo-gate x" "$(gate x)"
is "good develop: an unchanged file is not rewritten" "$was" "$(stat -c %Y.%y "$TOOLS/src/rust/Cargo.toml")"
[ -e "$TOOLS/src/BADCHECK" ]; is "good develop: a file develop removed is removed" 1 $?

# 7b. promotion's query (`KARO_GATE_TOOLS_AHEAD=1`) names the kept build at once, `owed` on a second line, and develop's own once it is there;
# validation's, without that word, waits (above)
dev4=$(git -C "$C" rev-parse develop); develop v5; dev5=$(git -C "$C" rev-parse develop)
ahead() { KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 KARO_GATE_TOOLS_AHEAD=1 gate | tr '\n' ' '; }
exec 7> "$TOOLS/lock"; flock 7  # the refresh held at its start
is "promotion's query: the kept build, develop's owed" "$TOOLS/good.$dev4/karo-gate owed " "$(ahead 7>&-)"
exec 7>&-; settle "$dev5"
is "promotion's query, once it is built: develop's, nothing owed" "$TOOLS/good.$dev5/karo-gate " "$(ahead)"

# 8. develop gone: the tools go off and every call is its tree's own again
tools off
is "develop gone: the tree's own gate" "own x" "$(gate x)"
[ -e "$TOOLS/on" ]; is "develop gone: the tools are off" 1 $?
tools on

# 9. THE LAYOUT IS THE RESOLVER'S (feature 463 T071): tool-source.sh is `karo-gate.sh layout`'s own launcher, so it reads the files the
# resolver reads itself - and its every answer is pinned here to the real gate's `layout switch-home` and `layout common`, asked in the
# tree (the tree's own build, the fixture's seams off), in a checkout whose trees stand under `.worktrees/`, the registry naming the
# coordinator's tree. (The clone shape's and the silent registry's cases went with 476 T69: no tree stands in that shape.)
lay() { (cd "$1" && env -u KARO_GATE_TARGET -u KARO_GATE_CARGO -u KARO_TOOLS_DIR -u KARO_TOOLS_CARGO "$ROOT/scripts/gates/karo-gate.sh" layout "$2" </dev/null); }
ts() { (. "$C/scripts/hooks/lib/tool-source.sh"; tools_clone_of "$1"; printf '%s %s' "$TOOLS_CLONE" "$TOOLS_COMMON"); }
want() { printf '%s %s' "$(lay "$1" switch-home)" "$(lay "$1" common)"; }
N="$TMP/n"; git init -q -b main "$N" && git -C "$N" commit -q --allow-empty -m base && git -C "$N" branch develop
NR=$(cd "$N" && pwd -P); CO="$NR/.worktrees/coordinator"; B1="$NR/.worktrees/b1"
git -C "$N" worktree add -q --detach "$CO" && git -C "$N" worktree add -q --detach "$B1"
# the registry as the pool writes it (serde_json, pretty): a builder's tree, then the coordinator's
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "463",\n      "tasks": [\n        "T071"\n      ],\n      "since": "t"\n    },\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$B1" "$CO" > "$NR/.git/builder-pool.json"
for t in "$CO" "$B1" "$NR"; do
  is "${t#"$TMP"/}'s switch home is the coordinator's tree and its common directory the checkout's, as the resolver's" "$(want "$t")" "$(ts "$t")"
done
is "...that switch home is the coordinator's tree" "$CO $NR/.git" "$(ts "$B1")"
# a coordinator held beside another task is no coordinator (the resolver's `Tree::coordinator`: held by that word alone)
sed -i 's/"coordinator"/"coordinator",\n        "T9"/' "$NR/.git/builder-pool.json"
is "a tree held by coordinator and a task is not the coordinator's, as the resolver says" "$(want "$B1")" "$(ts "$B1")"
# develop's tip is read from the common directory: the coordinator's `.git` is a worktree's file
is "develop's tip read through the coordinator's tree, from the common directory" "$(git -C "$N" rev-parse develop)" \
  "$(. "$C/scripts/hooks/lib/tool-source.sh"; tools_develop "$CO"; printf %s "$TOOLS_WANT")"
git -C "$N" pack-refs --all
is "...and from its packed refs" "$(git -C "$N" rev-parse develop)" \
  "$(. "$C/scripts/hooks/lib/tool-source.sh"; tools_develop "$CO"; printf %s "$TOOLS_WANT")"
sed -i '/"T9"/d; s/"coordinator",$/"coordinator"/' "$NR/.git/builder-pool.json"
is "(the registry's coordinator again)" "$CO $NR/.git" "$(ts "$B1")"
# another checkout's `on` is kept while its coordinator's tree stands, its registry's coordinator: the tree's `.git` is a file
T9="$TMP/t9"; mkdir -p "$T9"; printf '%s\n' "$CO" > "$T9/on"
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T9; tools_check "$C" )
is "an 'on' naming another checkout's standing coordinator's tree (a .git file) is not taken" "$CO" "$(cat "$T9/on")"

# 10. A TREE THAT IS NOT ITS OWN REGISTRY'S SWITCH HOME DOES NOT HOLD `on` (463 T147): after step 8's cutover `on` kept naming a tree
# that stood but was no switch home, so tools_check would not take it, and develop's shared build froze for ~11 h (2026-12-02 19:50Z
# to 2026-12-03 06:38Z) while every tree built its own. Against a registry's switch home, a tree its own registry no longer names
# coordinator holds nothing: here the second checkout's, its coordinator held beside a task.
sed -i 's/"coordinator"/"coordinator",\n        "T9"/' "$M2/.git/builder-pool.json"
# (the switch home holds the launcher, as every tree of the tools' own project does: one without it is another project's, S2833)
mkdir -p "$CO/scripts/gates"; : > "$CO/scripts/gates/karo-gate.sh"
T10="$TMP/t10"; mkdir -p "$T10"; printf '%s\n' "$C2" > "$T10/on"; git -C "$N" rev-parse develop > "$T10/failed"
( . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO" )
is "the switch home takes 'on' from a standing tree its registry no longer names coordinator" "$CO" "$(cat "$T10/on")"
# THE SWITCH HOME IS NOT SERVED ANOTHER TREE'S GOOD BUILD (463 T147's hazard): 'on' taken while 'good' was built for another tree put
# every session on a tool that did not know the new layout. Until a build of the switch home's develop passes, each tree runs its own.
dn=$(git -C "$N" rev-parse develop); old=0000000000000000000000000000000000000001
mkdir -p "$T10/good.$old"; printf '%s\n' "$old" > "$T10/good.$old/commit"; printf '%s\n' "$C2" > "$T10/good.$old/clone"
printf '#!/usr/bin/env bash\n' > "$T10/good.$old/karo-gate"; chmod +x "$T10/good.$old/karo-gate"; ln -sfn "good.$old" "$T10/good"
printf '%s\n' "$C2" > "$T10/on"; printf '%s\n' "$dn" > "$T10/failed"  # (no refresh started: develop's tip stamped failed)
got=$(. "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO"; tools_use "$CO" karo-gate; printf %s "$TOOLS_BIN")
is "'on' taken from another tree: that tree's good build is not served" "" "$got"
is "...'on' is the switch home's" "$CO" "$(cat "$T10/on")"
# a good build of the very commit the switch home's develop holds is the same program: it is served, and stamped the switch home's
mkdir -p "$T10/good.$dn"; printf '%s\n' "$dn" > "$T10/good.$dn/commit"; printf '%s\n' "$C2" > "$T10/good.$dn/clone"
printf '#!/usr/bin/env bash\n' > "$T10/good.$dn/karo-gate"; chmod +x "$T10/good.$dn/karo-gate"; ln -sfn "good.$dn" "$T10/good"
got=$(. "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$T10; tools_check "$CO"; tools_use "$CO" karo-gate; printf %s "$TOOLS_BIN")
is "a good build of the switch home's develop tip: served" "$T10/good/karo-gate" "$got"
is "...and stamped the switch home's" "$CO" "$(cat "$T10/good/clone" 2>/dev/null)"
# the refresh stamps the switch home it built from (case 2's build, the coordinator's tree above)
is "the refresh stamps its build with the switch home it came from" "$C" "$(cat "$TOOLS/good/clone" 2>/dev/null)"

# 11. THE REFRESH TAKES THE RESERVED TOKENS (477 T689; 477 T707): develop's tool refresh is on the critical path - at ~03:31Z
# 2026-12-17 the lane's runner waited 6+ minutes on the tools lock while it compiled at a wide slot's -j 3 - so it joins the token
# pool (`slot/pool.rs`) as a critical run does, on the reserved token-0, with no fixed -j; `KARO_BUILD_TOKENS=0` is cargo's own
# Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
cat > "$TMP/cargo-jobs" <<'EOS'
#!/usr/bin/env bash
t=held; flock -n "$KARO_BUILD_SLOT_DIR/token-0" true 2>/dev/null && t=free
echo "jobs=${CARGO_BUILD_JOBS:-unset} token-0=$t flags=${CARGO_MAKEFLAGS:+set}" >> "$JOBS_LOG"
exec "$CARGO_TOOLS" "$@"
EOS
chmod +x "$TMP/cargo-jobs"
export KARO_MEM_CGROUP="$TMP/no-cgroup"  # the machine's own limit, lowered or not, is no part of these cases (489 T76)
develop v11; d11=$(git -C "$C" rev-parse develop)
refresh_jobs() { # [VAR=value ...]: one refresh of develop's tip in a fresh tools directory under a scratch slot directory; its cargo's -j
  local t="$TMP/t11"; rm -rf "$t" "$TMP/jobs.log"; mkdir -p "$t"
  ( unset KARO_BUILD_TOKENS KARO_BUILD_TOKENS_RESERVED KARO_BUILD_CRITICAL KARO_BUILD_SLOT_HELD CARGO_MAKEFLAGS; . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$t; export "$@" KARO_BUILD_SLOT_DIR="$TMP/slots11" JOBS_LOG="$TMP/jobs.log" \
    CARGO_TOOLS="$TMP/cargo-tools" KARO_TOOLS_CARGO="$TMP/cargo-jobs"; tools_refresh "$C" "$d11" > /dev/null 2>&1 )
  tail -n 1 "$TMP/jobs.log" 2>/dev/null
}
is "the refresh: on the reserved token, no fixed -j" "jobs=unset token-0=held flags=set" "$(refresh_jobs KARO_BUILD_JOBS=3)"
is "the refresh: the old critical knob is read no more" "jobs=unset token-0=held flags=set" "$(refresh_jobs KARO_BUILD_JOBS_CRITICAL=5)"
is "the refresh: no pool is cargo's own" "jobs=unset token-0=free flags=" "$(refresh_jobs KARO_BUILD_TOKENS=0)"
is "the refresh: still built and made the good build" "develop v11 karo-gate x" "$("$TMP/t11/good/karo-gate" x 2>/dev/null)"

# 12. DEVELOP'S REFRESH TAKES THE CRITICAL SLOT (497 T11): promotion and validation both stand until it ends, and on 2026-12-19 it
# waited 780 s, then 1200 s, for one of the four wide and room slots behind builders' builds, `critical-0` free beside them. Every
# wide and room slot held, it starts at once in `critical-0`. Four
# places are all there are at the policy `places` alone (494 T22), so the held cases name it; at `tokens`, the default, no place is waited for.
# Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
S12="$TMP/slots12"; HELD12=()
hold12() { # <file>...: each held by a process of its own until release12; back once every one is
  local f; mkdir -p "$S12"
  for f in "$@"; do
    bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$S12/$f" & HELD12+=($!)
    until [ -e "$S12/$f" ] && ! flock -n "$S12/$f" true; do sleep 0.02; done
  done
}
release12() { kill "${HELD12[@]}" 2>/dev/null; wait "${HELD12[@]}" 2>/dev/null; HELD12=(); }
# built12 <function> <sha> [policy]: that build in a fresh tools directory, a wait given up at once (ceiling 0): the slot it signed, its start
# mark's `slot`, whether it waited and whether cargo ran
built12() {
  local t="$TMP/t12" out; rm -rf "$t" "$TMP/jobs.log" "$S12/holds.jsonl"; mkdir -p "$t"; : > "$S12/critical-0"
  out=$( unset KARO_BUILD_TOKENS KARO_BUILD_TOKENS_RESERVED KARO_BUILD_CRITICAL KARO_BUILD_SLOT_HELD KARO_BUILD_SLOTS KARO_BUILD_SLOTS_ROOM KARO_BUILD_SLOTS_CRITICAL CARGO_MAKEFLAGS KARO_BUILD_POLICY
    . "$C/scripts/hooks/lib/tool-source.sh"; TOOLS=$t; export KARO_BUILD_POLICY="${3:-}" KARO_BUILD_SLOT_CEILING=0 KARO_BUILD_SLOT_DIR="$S12" JOBS_LOG="$TMP/jobs.log" \
    CARGO_TOOLS="$TMP/cargo-tools" KARO_TOOLS_CARGO="$TMP/cargo-jobs"; "$1" "$C" "$2" 2>&1 )
  printf 'critical-0=%s mark=%s waited=%s cargo=%s' "$([ -s "$S12/critical-0" ] && echo signed || echo empty)" \
    "$(sed -n 's/.*"slot":"\([^"]*\)".*/\1/p' "$S12/holds.jsonl" 2>/dev/null | tail -n 1)" \
    "$(case $out in *"on a build slot"*) echo yes ;; *) echo no ;; esac)" "$(grep -c . "$TMP/jobs.log" 2>/dev/null)"
}
hold12 slot-0 slot-1 slot-2 slot-3
is "develop's refresh, every wide and room slot held: it starts at once in critical-0" "critical-0=signed mark=critical waited=no cargo=1" "$(built12 tools_refresh "$d11" places)"
release12; hold12 critical-0
is "develop's refresh, the critical slot held: a wide slot, with no wait" "critical-0=empty mark=wide waited=no cargo=1" "$(built12 tools_refresh "$d11")"
release12
# at the default only a token is waited for: every one past the reserve held, the refresh builds on the reserved token-0
hold12 token-2 token-3 token-4 token-5 token-6 token-7
is "develop's refresh, every token past the reserve held: on the reserved token-0, with no wait" "critical-0=signed mark=critical waited=no cargo=1 token-0=held" \
  "$(built12 tools_refresh "$d11") $(grep -o 'token-0=[a-z]*' "$TMP/jobs.log")"
release12

[ "$FAILED" -eq 0 ] && echo "test-karo-gate.4.sh: all passed"
exit "$FAILED"
