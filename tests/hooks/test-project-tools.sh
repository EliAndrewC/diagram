#!/usr/bin/env bash
# test-project-tools.sh - ANOTHER PROJECT'S OWN PROGRAMS, BUILT AND KEPT (S2833; `tools_project_use` in scripts/hooks/lib/tool-source.sh and the place
# of its own that `tools_side_of` in tool-refresh.sh gives it): a project with none of our scripts, whose lists start the running build's
# launcher, is served programs built from its own develop on that build's source, and no other's; a builder's tree there that changed one is
# served its own (S2842). A fake cargo logs each build and names in
# each program the crate of the tools it was built on.
# Its two drawing engines are built and run in its own trees, as ours are (S2843).
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named: red where a project's program is built by nobody, on another build than the one that runs, or
# taken from another project; where a builder's edit of one is answered by develop's code; or where an engine is refused it, drawn by another
# tree's code, or left as it was once its sources moved
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap ': > "$TMP/go"; rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
has() { case "$3" in *"$2"*) printf 'ok    %s\n' "$1" ;; *) printf 'FAIL  %s\n      wanted a part [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1 ;; esac; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
M="$TMP/main" P="$TMP/shop" TOOLS="$TMP/tools" H="$TMP/home"
mkdir -p "$H/.rustup/update-hashes"; echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"
crate() { mkdir -p "$1/src"; echo "fn $2() {}" > "$1/src/main.rs"; printf '[package]\nname = "%s"\n[dependencies]\n%s' "$3" "${4:-}" > "$1/Cargo.toml"; }

# the tools' own repository, with two commits and a kept build of each; the project, which names the tools' crate in its workspace's table
crate "$M/rust/guard/base" one karo_base; mkdir -p "$M/scripts"
cp -r "$ROOT/scripts/hooks" "$ROOT/scripts/gates" "$M/scripts/"; : > "$M/rust/Cargo.toml"
git init -q -b develop "$M"; git -C "$M" add -A; git -C "$M" commit -qm one; S1=$(git -C "$M" rev-parse HEAD)
echo 'fn two() {}' >> "$M/rust/guard/base/src/main.rs"; git -C "$M" commit -qam two; S2=$(git -C "$M" rev-parse HEAD)
for s in "$S1" "$S2"; do
  G="$TOOLS/good.$s"; mkdir -p "$G"; cp -r "$M/scripts" "$G/"
  for b in karo-guard karo-gate karo-rust; do printf '#!/bin/sh\nexit 0\n' > "$G/$b"; chmod +x "$G/$b"; done
  echo "$s" > "$G/commit"; echo "$M" | tee "$G/clone" > "$G/main-checkout"
done
ln -s "good.$S2" "$TOOLS/good"; echo "$M" > "$TOOLS/on"
crate "$P/rust/shop/shared" a karo_shop_shared 'karo_base.workspace = true
serde = { workspace = true }
'
crate "$P/rust/shop/till" a karo_shop_till 'karo_shop_shared = { path = "../shared" }
'
crate "$P/rust/engine" a engine
# the two engines the launcher has an arm for, by its own lines: each one's word, its crate's folder and its program. The first is built on the tools' crates
L="$ROOT/scripts/gates/karo-gate.sh"
mapfile -t E < <(grep -oP 'karo-gate:\K[a-z-]+(?=[|)])' "$L")
arm() { sed -n "/^if.* = $1 \]/,/^fi/p" "$L" | grep -oP -m 1 "$2"; }
for i in 0 1; do DIR[i]=$(arm "${E[i]}" 'SOURCES=\("\$TREE"/\K[a-z_/]+'); N[i]=$(arm "${E[i]}" '\-\-bin \K[a-z0-9-]+'); done
crate "$P/${DIR[0]}" a karo_engine_one 'karo_base.workspace = true
'
crate "$P/${DIR[1]}" a karo_engine_two
printf '[workspace]\nmembers = ["shop/till"]\n[workspace.dependencies]\nkaro_base = { path = "%s/running/source/rust/guard/base" }\nserde = "1"\n[profile.tool]\n' "$TOOLS" > "$P/rust/Cargo.toml"
printf '[[package]]\nname = "karo_shop_till"\nversion = "0.1.0"\n' > "$P/rust/Cargo.lock"
mkdir -p "$P/.settings/project"; echo 'owed = "scripts/gates/karo-gate.sh project rust/shop/till reviews owed"' > "$P/.settings/project/reviews.toml"
git init -q -b develop "$P"; git -C "$P" add -A; git -C "$P" commit -qm base; git -C "$P" worktree add -q --detach "$P/.worktrees/b1"
PLACE=${P#/}; PLACE=$TOOLS/projects/${PLACE//\//+}

cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}
echo "till" >> "$CALLS"; b="$*"; b=${b##*--bin }; b=${b%% *} out=tool
case " $* " in *" --profile dev "*) out=debug ;; esac
base=$KARO_TOOLS_DIR/running/source/rust/guard/base/src/main.rs; on=$(grep -c fn "$base")
[ ! -e "$BREAKS" ] || { echo "error: x" >&2; exit 101; }
while [ -e "$HOLDS" ] && [ ! -e "$GO" ]; do sleep 0.05; done
mkdir -p "$CARGO_TARGET_DIR/$out/.fingerprint/karo_base-0"; cd "$CARGO_TARGET_DIR/$out" || exit 1
printf '#!/usr/bin/env bash\n[ $# -gt 0 ] || { echo "usage: %s <cmd>" >&2; exit 2; }\necho "%s%s on tools%s for ${KARO_GATE_TREE##*/}: $*"\n' "$b" "${b##*-}" "$(grep -c fn "$tree/rust/shop/${b##*-}/src/main.rs")" "$on" > "$b"
chmod +x "$b"; echo "$PWD/$b: $base $tree/rust/shop/${b##*-}/src/main.rs $(cat "$ALSO" 2>/dev/null)" > "$b.d"
EOS
chmod +x "$TMP/cargo"
export HOME="$H" CALLS="$TMP/calls" HOLDS="$TMP/holds" GO="$TMP/go" BREAKS="$TMP/breaks" ALSO="$TMP/also" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo" KARO_GATE_CARGO="$TMP/cargo" \
  KARO_TOOL_PHASE_GATE=/bin/true KARO_TOOLS_WAIT_SECS=40 KARO_BUILD_SLOT_DIR="$TMP/slots"
LIB="$ROOT/scripts/hooks/lib"
till() { local t=$1; shift; KARO_GATE_TARGET="$TMP/target/${t##*/}" KARO_PROJECT_TREE="$t" "$TOOLS/good/scripts/gates/karo-gate.sh" project "rust/shop/${CRATE:-till}" "$@" 2> "$TMP/err" < /dev/null; }
built() { grep -c . "$CALLS" 2>/dev/null; : > "$CALLS"; }
settle() { for _ in $(seq 400); do flock -n "$PLACE/lock" true 2>/dev/null && return 0; sleep 0.05; done; return 1; }
running() { "$LIB/tool-running.sh" "$@" > "$TMP/run" 2>&1; sleep 0.3; settle; }
move() { echo "${2:-fn b() {\}}" >> "$P/$1"; git -C "$P" commit -qam "$1"; }
check() { bash "$LIB/tool-source.sh" check "$P"; sleep 0.3; settle; }
last() { tail -n 1 "$TOOLS/store/asks.log" | cut -f 5,8; }
: > "$CALLS"

echo "1. with no build named as running there is nothing to build on; with one, a call waits for the program and a hook's never does"
till "$P" x; is "none named: refused" 1 "$?"; has "...saying what names one" "make running-build TO=newest" "$(cat "$TMP/err")"
running "$S1"
KARO_GATE_HOOK=1 till "$P" x; is "a hook's query is skipped, as any tool's not built" 75 "$?"
sleep 0.3; settle; is "...and starts its build" 1 "$(built)"
is "...which the next one runs, for the tree it was asked of" "till1 on tools1 for b1: x" "$(KARO_GATE_HOOK=1 till "$P/.worktrees/b1" x)"
is "it is kept in the project's place, not among the tools' own" "karo-shop-till no" "$(ls "$PLACE" | grep -m 1 '^karo-shop-till$') $([ -e "$TOOLS/side" ] && echo yes || echo no)"
is "...and in the store, by what it is built from" "built	-" "$(last)"
rm -rf "$PLACE" "$TOOLS/store"; is "a typed call waits for the first build" "till1 on tools1 for shop: x" "$(till "$P" x)"; settle; built > /dev/null

echo "2. it is built anew where its develop or the running build moved, and only by what it reads"
move rust/engine/src/main.rs; check; is "an engine moved: nothing compiled" 0 "$(built)"
is "...and it is this commit's" "$(git -C "$P" rev-parse develop)" "$(cat "$PLACE/karo-shop-till/commit")"
move rust/shop/till/src/main.rs; check
is "its own sources moved: built as develop moves" "1 till2 on tools1 for shop: x" "$(built) $(till "$P" x)"
is "...the tools stay those of their own project" "$M" "$(cat "$TOOLS/on")"
running newest; is "the running build moved: built on that one" "1 till2 on tools2 for shop: x" "$(built) $(till "$P" x)"
is "...what was compiled of the other's crates put away first" "$S2" "$(cat "$PLACE/target/base")"
touch "$TMP/before"; sleep 0.05; running back; is "...and back, by the store" "0 till2 on tools1 for shop: x" "$(built) $(till "$P" x)"
is "a source named again reads as new to cargo" yes "$([ "$TOOLS/running/source/rust/guard/base/src/main.rs" -nt "$TMP/before" ] && echo yes || echo no)"
move rust/shop/till/src/main.rs 'fn v() { "boxes" }'
is "a command the kept one lacks: the build that has it is waited for" "till3 on tools1 for shop: reviews boxes" "$(till "$P" reviews boxes)"
settle; built > /dev/null

echo "3. a build that fails or is overtaken takes nothing away"
move rust/shop/till/src/main.rs; : > "$BREAKS"; check
is "it fails: the last kept one goes on" "till3 on tools1 for shop: x" "$(till "$P" x)"
has "...said" "karo-shop-till of $P's $(git -C "$P" rev-parse --short=10 develop) did not build" "$(cat "$TOOLS/notice")"
settle; built > /dev/null; till "$P" x > /dev/null; sleep 0.3; settle; is "...and is not tried at each call" 0 "$(built)"
touch -d "2 hours ago" "$PLACE/failed.karo-shop-till"; till "$P" x > /dev/null; sleep 0.3; settle; is "...but an hour on" 1 "$(built)"
rm "$BREAKS"; running newest; is "another running build: tried again" "till4 on tools2 for shop: x" "$(till "$P" x)"
built > /dev/null; move rust/shop/till/src/main.rs; : > "$HOLDS"; bash "$LIB/tool-source.sh" check "$P"
for _ in $(seq 200); do [ -s "$CALLS" ] && break; sleep 0.05; done; "$LIB/tool-running.sh" back > /dev/null 2>&1; : > "$GO"; sleep 0.3; settle; rm -f "$HOLDS" "$GO"
is "the running build moved as it compiled: none of a mixture is kept, and it is built on the new one" "2 till5 on tools1 for shop: x" "$(built) $(till "$P" x)"
echo "$TOOLS/running/source/rust/other/lib.rs" > "$ALSO"; move rust/shop/till/src/main.rs; check
is "a source of the running build that the key lacks: run, never stored" "unkept	unkeyed $(cat "$ALSO")" "$(last)"; rm "$ALSO"
: > "$HOLDS"; move rust/shop/till/src/main.rs; timeout 2 flock "$PLACE/lock" bash "$LIB/tool-source.sh" side "$P" > /dev/null 2>&1
is "a build cut off leaves the last kept one" "till6 on tools1 for shop: x" "$(till "$P" x)"; : > "$GO"; settle; rm -f "$HOLDS" "$GO"
move rust/shop/till/src/main.rs; check; is "...and the next one brings what both commits since hold" "till8 on tools1 for shop: x" "$(till "$P" x)"

echo "4. a builder's tree that changed a program runs its own code of it (S2842)"
running newest; built > /dev/null; B=$P/.worktrees/b1 D=$TMP/target/b1/cheap; git -C "$B" checkout -q develop~0
echo 'fn s() {}' >> "$B/rust/shop/shared/src/main.rs"; mkdir "$B/rust/shop/till/tests"; echo 'fn t() {}' > "$B/rust/shop/till/tests/a.rs"
is "it changed a crate that one builds on, and a test: develop's kept one" "till8 on tools2 for b1: x" "$(till "$B" x)"
KARO_GATE_OWN_BUILD=1 till "$B" x > /dev/null; has "...its own asked for: passed over" "KARO_GATE_OWN_BUILD is passed over" "$(cat "$TMP/err")"; is "...and nothing compiled" 0 "$(built)"
is "...but for a reason given" "till8 on tools2 for b1: x 1" "$(KARO_GATE_OWN_BUILD=1 OWN_BUILD_OK="a trial" till "$B" x) $(built)"
echo 'fn e() {}' >> "$B/rust/shop/till/src/main.rs"
is "it edited the program: its own, built once" "till9 on tools2 for b1: x 1" "$(till "$B" x) $(built)"
is "...and not again while nothing moves" "till9 on tools2 for b1: x 0" "$(till "$B" x) $(built)"
is "...its record names the edit" 1 "$(grep -c '"rust/shop/till/src/main.rs": ' "$D/karo-shop-till.build.json")"
is "...named for a call that asks which runs" "$D/karo-shop-till" "$(KARO_GATE_PRINT_FRESH=1 till "$B")"
is "...the project's own stays develop's" "till8 on tools2 for shop: x" "$(till "$P" x)"
is "a hook's query and a runner's are develop's" "till8 on tools2 for b1: x till8 on tools2 for b1: x" "$(KARO_GATE_HOOK=1 till "$B" x) $(KARO_GATE_TOOLS=1 till "$B" x)"
git -C "$B" add -A; git -C "$B" commit -qm edit; is "committed: still its own" "till9 on tools2 for b1: x" "$(till "$B" x)"
settle; built > /dev/null; running back; built > /dev/null; is "the running build moved: built on that one" "till9 on tools1 for b1: x 1" "$(till "$B" x) $(built)"
: > "$BREAKS"; echo 'fn f() {}' >> "$B/rust/shop/till/src/main.rs"; is "an edit that does not compile is no other's answer" " 1" "$(till "$B" x; echo " $?")"; rm "$BREAKS"
crate "$B/rust/shop/stall" a karo_shop_stall 'karo_base.workspace = true
'
is "a program that develop does not hold yet is built there" "stall1 on tools1 for b1: x" "$(CRATE=stall till "$B" x)"
mv "$TOOLS/running" "$TOOLS/away"; CRATE=stall till "$B" x > /dev/null; is "with no build named as running: refused" 1 "$?"; has "...saying what names one" "make running-build TO=newest" "$(cat "$TMP/err")"; mv "$TOOLS/away" "$TOOLS/running"

echo "5. its drawing engines are built by the kept launcher in the tree that asks, on that tree's own code"
cat > "$TMP/engine-cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bin=${*: -1}; echo "$bin" >> "$CALLS"
main=$tree/$TWO/src/main.rs; [ "$bin" = "$TWO_BIN" ] || main=$tree/$ONE/src/main.rs
base=$KARO_TOOLS_DIR/running/source/rust/guard/base/src/main.rs; mkdir -p "$CARGO_TARGET_DIR/tool"; cd "$CARGO_TARGET_DIR/tool" || exit 1
printf '#!/usr/bin/env bash\necho "%s%s on tools%s, built in %s for ${KARO_GATE_TREE##*/}: $* $KARO_GATE_BUILD"\n' "$bin" "$(grep -c fn "$main")" "$(grep -c fn "$base")" "${tree##*/}" > "$bin"
chmod +x "$bin"; echo "$PWD/$bin: $main $base" > "$bin.d"
EOS
chmod +x "$TMP/engine-cargo"; export ONE="${DIR[0]}" TWO="${DIR[1]}" TWO_BIN="${N[1]}"
draw() { local t=$1; shift; KARO_PROJECT_TREE="$t" KARO_GATE_CARGO="$TMP/engine-cargo" KARO_GATE_TARGET="$TMP/target.${t##*/}" "$TOOLS/running/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err" < /dev/null; }
is "the launcher's two engines are read" "2 2 2" "${#E[@]} $(printf '%s\n' "${DIR[@]}" | grep -c ^rust/) $(printf '%s\n' "${N[@]}" | grep -c .)"
B="$P/.worktrees/b2"; git -C "$P" worktree add -q --detach "$B" develop; head=$(git -C "$P" rev-parse develop); running "$S1"; : > "$CALLS"
id="{\"commit\": \"$head\", \"dirty\": {}}"
is "the one" "${N[0]}1 on tools1, built in shop for shop: x y $id" "$(draw "$P" "${E[0]}" x y)"
is "the other" "${N[1]}1 on tools1, built in shop for shop: x $id" "$(draw "$P" "${E[1]}" x)"
is "each compiled once" 2 "$(built)"
is "asked for its path, as the program that keeps their drawings asks" "$TMP/target.shop/tool/${N[1]}" "$(KARO_GATE_PRINT_FRESH=1 draw "$P" "${E[1]}")"
is "...it stands: nothing compiled" "0" "$(draw "$P" "${E[0]}" x > /dev/null; built)"
is "a work tree of the same code is served that build" "${N[0]}1 on tools1, built in shop for b2: x $id 0" "$(draw "$B" "${E[0]}" x) $(built)"
echo 'fn mine() {}' >> "$B/${DIR[0]}/src/main.rs"
has "a tree's own edit is drawn by" "${N[0]}2 on tools1, built in b2 for b2: x" "$(draw "$B" "${E[0]}" x)"
has "...and its build's id names the edited file" "\"${DIR[0]}/src/main.rs\": " "$(draw "$B" "${E[0]}" x)"
has "...and by no other tree" "${N[0]}1 on tools1, built in shop for shop: x" "$(draw "$P" "${E[0]}" x)"
built > /dev/null; running newest; : > "$CALLS"
has "the running build moved: the engine built on its crates is built anew" "${N[0]}1 on tools2" "$(draw "$P" "${E[0]}" x)"
has "...and the one built on none of them is not" "${N[1]}1 on tools1" "$(draw "$P" "${E[1]}" x)"; is "...one build" 1 "$(built)"
echo 'fn more() {}' >> "$B/${DIR[1]}/src/main.rs"; KARO_GATE_NO_BUILD=1 KARO_GATE_STALE_OK=1 KARO_GATE_PRINT_FRESH=1 draw "$B" "${E[1]}" > "$TMP/out"
is "a check that may not build is named none, and builds none" "1  0" "$? $(cat "$TMP/out") $(built)"
KARO_GATE_HOOK=1 draw "$B" "${E[1]}" x; is "a hook's query is skipped" 75 "$?"
for _ in $(seq 200); do [ -s "$TMP/target.b2/tool/${N[1]}.build.json" ] && break; sleep 0.05; done
is "...and starts that engine's build" "${N[1]}" "$(sort -u "$CALLS")"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
