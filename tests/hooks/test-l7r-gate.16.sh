#!/usr/bin/env bash
# test-l7r-gate.16.sh - the sixteenth shard of l7r-gate.sh's suite: THE LANE NEVER WAITS BEHIND A BACKGROUND REFRESH (502 T38;
# scripts/hooks/lib/tool-refresh.sh's header). A repository with a `develop` branch and the tiers' record beside a fake cargo that builds
# five crates one after another through RUSTC_WRAPPER, as cargo does, and keeps each finished one in its target: a refresh in the way of a
# runner's query, and one develop has left, end at the next crate, and the build after goes on from the crates they finished. Promotion's own
# query waits for none of them.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^L7R_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
cd "$TMP" || exit 1

LIB="$ROOT/scripts/hooks/lib/tool-source.sh"
C="$TMP/clone"; mkdir -p "$C/rust/gate" "$C/docs/settings"
for i in 1 2 3 4 5; do echo v1 > "$C/rust/gate/c$i"; done
echo note > "$C/NOTE"
printf '{\n  "hand-in-base": {\n    "state": "staged",\n    "why": "t"\n  }\n}\n' > "$C/docs/settings/switches.json"
git init -q -b develop "$C" && git -C "$C" add -A && git -C "$C" commit -qm base
# moved <file> <text>: develop moved one commit, <file> changed; its tip
moved() { echo "$2" > "$C/$1"; git -C "$C" commit -qam "$2"; git -C "$C" rev-parse develop; }

# the fake cargo: `run <niceness>` a call, `<crate> <its text>` a crate compiled; a crate named in PAUSE.<crate> waits until that file goes
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
echo "run $(nice)" >> "$CALLS"
mkdir -p "$CARGO_TARGET_DIR/tool" "$CARGO_TARGET_DIR/done"
for i in 1 2 3 4 5; do
  v=$(cat "rust/gate/c$i"); d="$CARGO_TARGET_DIR/done/c$i.$v"
  [ -e "$d" ] && continue
  CARGO_CRATE_NAME=c$i ${RUSTC_WRAPPER:+"$RUSTC_WRAPPER"} true || exit 101
  echo "c$i $v" >> "$CALLS"
  while [ -e "$PAUSE.c$i" ]; do sleep 0.05; done
  : > "$d"
done
[ -z "${BREAK:-}" ] || exit 101
for b in l7r-guard l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho %s\n' "$b" > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOS
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" PAUSE="$TMP/pause" L7R_TOOLS_CARGO="$TMP/cargo" L7R_TOOLS_HOME="$TMP" HOME="$TMP" L7R_TOOL_PHASE_GATE=/bin/true \
  L7R_MEM_CGROUP="$TMP/no-cgroup" L7R_BUILD_SLOT_DIR="$TMP/slots" L7R_BUILD_SLOT_POLL=0.05 L7R_TOOLS_LOOK_SECS=0.1
# fresh: an empty tools directory; until_ <command>...: asked until it is true, 30 s at most
fresh() { T=$(mktemp -d "$TMP/tools.XXXX"); export L7R_TOOLS_DIR="$T"; echo "$C" > "$T/on"; : > "$CALLS"; }
until_() { local i; for ((i = 0; i < 600; i++)); do "$@" && return 0; sleep 0.05; done; return 1; }
called() { grep -qxF "$1" "$CALLS"; }
# background [command]...: a refresh of develop's tip as a gate call starts one, under <command> (`nice`)
background() { "$@" flock -n "$T/lock" bash "$LIB" refresh "$C" "$(git -C "$C" rev-parse develop)" >> "$T/build.log" 2>&1 & BG=$!; }
query() { ( . "$LIB"; TOOLS=$T; L7R_GATE_TOOLS=${1-1} tools_check "$C" wait ); }  # a runner's query; `query ""`: a light tree's
crates() { grep -v run "$CALLS" | tr '\n' ','; }
runs() { grep -c run "$CALLS"; }
good() { cat "$T/good/commit" 2>/dev/null; }
at=$(nice)

# 1. A RUNNER'S QUERY TAKES A NICER BACKGROUND BUILD OVER: it ends at its next crate, the query builds on from its two, at its own niceness
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; d1=$(git -C "$C" rev-parse develop); : > "$PAUSE.c2"
background nice -n 3; until_ called "c2 v1"
query & q=$!; until_ test -e "$T/give-way"; rm "$PAUSE.c2"
wait "$BG"; is "the background refresh gives way: exit 75" 75 $?
wait "$q"
is "each crate is compiled once, over both builds" "c1 v1,c2 v1,c3 v1,c4 v1,c5 v1," "$(crates)"
is "the second build at the query's own niceness" "run $at" "$(grep run "$CALLS" | tail -n 1)"
is "develop's tip is the tools' build" "$d1" "$(good)"
is "a build that gave way is no failed one" no "$([ -e "$T/failed" ] && echo yes || echo no)"
is "build.log says to what" 1 "$(grep -c "gave way at .* to a lane step that waits for the tools" "$T/build.log")"
is "the wait let go, its words cleared" "free 0" "$(flock -n "$T/lane-wait" echo free) $(stat -c %s "$T/lane-wait")"

# 2. one at the query's own niceness, building what it wants (the one promotion starts as it moves develop), goes on; the query takes its build
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; : > "$PAUSE.c2"; background; until_ called "c2 v1"
query & q=$!; until_ test -s "$T/lane-wait"; sleep 0.5; rm "$PAUSE.c2"
wait "$BG"; is "the wanted build, no nicer, goes on to its end" "0 1" "$? $(runs)"
wait "$q"; is "and the query takes it" "$d1 1" "$(good) $(runs)"

# 3. a query that is no runner's (a light tree's) takes nothing over
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; : > "$PAUSE.c2"; background nice -n 3; until_ called "c2 v1"
query "" & q=$!; sleep 0.5; rm "$PAUSE.c2"
wait "$BG"; is "another's wait: the build goes on" "0 1" "$? $(runs)"
wait "$q"; is "and is waited for" "$d1" "$(good)"

# 4. DEVELOP LEFT ITS COMMIT: the build ends at the next crate and takes the new tip, the crates both hold not built again; the next cut in a
# row is not made
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; : > "$PAUSE.c2"; : > "$PAUSE.c4"; background; until_ called "c2 v1"
d2=$(moved rust/gate/c5 v2); until_ test -e "$T/give-way"; rm "$PAUSE.c2"
until_ called "c4 v1"; d3=$(moved rust/gate/c5 v3); sleep 0.5; rm "$PAUSE.c4"
wait "$BG"; is "the refresh ends well" 0 $?
is "the left commit's last crate is never built; the second tip's is, then the third's" "c1 v1,c2 v1,c3 v1,c4 v1,c5 v2,c5 v3," "$(crates)"
is "the tools' build is the last tip's, the second's kept, the first's not" "$d3 kept none" \
  "$(good) $([ -d "$T/good.$d2" ] && echo kept || echo none) $([ -d "$T/good.$d1" ] && echo kept || echo none)"
is "build.log says what took its place" 1 "$(grep -c "develop's ${d1:0:10} gave way at .* to ${d2:0:10}, develop's tip since" "$T/build.log")"
is "a tree at the left commit waits for it no more" "left owed" \
  "$( . "$LIB"; TOOLS=$T; for TOOLS_WANT in "$d1" 1234; do tools_develop_owed && echo owed || echo left; done | tr '\n' ' ' | sed 's/ $//')"

# 5. a move that touched no tool source leaves the build to its end, then adopts nothing twice: one cargo run a commit
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; : > "$PAUSE.c2"; background; until_ called "c2 v1"
moved NOTE again > /dev/null; sleep 0.5; is "a move of no tool source cuts nothing" no "$([ -e "$T/give-way" ] && echo yes || echo no)"
rm "$PAUSE.c2"; wait "$BG"; is "both tips built, no crate twice" "0 c1 v1,c2 v1,c3 v1,c4 v1,c5 v3," "$? $(crates)"

# 6. a refresh that starts while a query holds `lane-wait` leaves at once, no cargo run; words cut short hold nobody
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; exec 7<> "$T/lane-wait"; flock 7; echo "$d1 0" >&7
background nice -n 3; wait "$BG"; is "a query waiting: a background refresh leaves at once" "75 0" "$? $(runs)"
: > "$T/lane-wait"; exec 7>&-; exec 7<> "$T/lane-wait"; flock 7; echo "$d1" >&7
background; wait "$BG"; is "a query that has not said its niceness stops none" "0 1" "$? $(runs)"
exec 7>&-

# 7. IN LINE FOR A COMPILER TOKEN, OR FOR ANOTHER TREE'S COMPILE, it gives way there too, with no cargo run
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way.
fresh; mkdir -p "$TMP/slots"
bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$TMP/slots/token-0" & held=$!
until_ bash -c '! flock -n "$1" true' _ "$TMP/slots/token-0"
mkdir -p "$TMP/.rustup"; : > "$TMP/.rustup/settings.toml"  # a toolchain to key by, so the store is on
mkdir -p "$C/rust/guard" "$C/rust/gate/crates/rustc"; for c in gate guard gate/crates/rustc; do echo x > "$C/rust/$c/main.rs"; : > "$C/rust/$c/Cargo.toml"; done
git -C "$C" add -A; git -C "$C" commit -qm crates; d4=$(git -C "$C" rev-parse develop)
export L7R_BUILD_TOKENS=1 L7R_BUILD_TOKENS_RESERVED=0 L7R_BUILD_TOKENS_EXPRESS=0
background nice -n 3; until_ test -e "$TMP/slots/token-want"
exec 7<> "$T/lane-wait"; flock 7; echo "$d4 0" >&7
wait "$BG"; is "in the token line: gives way" "75 0" "$? $(runs)"
exec 7>&-; kill "$held"; wait "$held" 2>/dev/null
unset L7R_BUILD_TOKENS L7R_BUILD_TOKENS_RESERVED L7R_BUILD_TOKENS_EXPRESS
fresh; mkdir -p "$T/store"
( . "$ROOT/scripts/hooks/lib/tool-store.sh"; STORE_PLAIN=1; for b in l7r-guard l7r-gate l7r-rust; do tool_store_hash "$C" "$b" && echo "$T/store/$b.$STORE_HASH.lock"; done ) > "$TMP/locks"
is "the three are keyed" 3 "$(wc -l < "$TMP/locks")"
bash -c 'while read -r f; do exec {fd}> "$f"; flock "$fd"; done < "$1"; : > "$2"; exec sleep 60' _ "$TMP/locks" "$TMP/locked" & held=$!
until_ test -e "$TMP/locked"
background nice -n 3; until_ grep -qs "which another tree is building" "$T/build.log"
exec 7<> "$T/lane-wait"; flock 7; echo "$d4 0" >&7
wait "$BG"; is "waiting for another tree's compile: gives way" "75 0" "$? $(runs)"
exec 7>&-; kill "$held"; wait "$held" 2>/dev/null

# 8. the wrapper refuses cargo's own compile of a crate alone: what asks the compiler a question is answered while the build gives way
got=$( . "$LIB"; dir=$T; tools_yielding; : > "$T/give-way"; export L7R_TOOLS_GIVE_WAY="$T/give-way"
  printf '%s ' "$("$T/rustc-yield" echo yes)"; CARGO_CRATE_NAME=c1 "$T/rustc-yield" echo yes 2>/dev/null || printf no)
is "the wrapper: a question answered, a crate refused" "yes no" "$got"

# 9. a build that fails with nothing asking it to give way is a failed one still
fresh; BREAK=1 background; wait "$BG"; is "a failed build: stamped, exit 1" "1 $d4" "$? $(cat "$T/failed")"

# 10. PROMOTION'S QUERY WAITS FOR NO BUILD (`tools_ahead`): the kept build that stands is named at once and the refresh runs apart from it, in a
# runner's place
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.promotion_waits_for_no_build.
ahead() { ( . "$LIB"; TOOLS=$T; L7R_GATE_TOOLS=1 tools_ahead "$C" l7r-gate; [ -z "$TOOLS_OWED" ] || TOOLS_OWED=owed; echo "${TOOLS_BIN#"$T"/} ${TOOLS_OWED:-settled}" ); }
in_place() { ! flock -n -s "$T/lane-wait" true && [ "$(cat "$T/lane-wait")" = "$1 $at" ]; }  # a runner's wait stands, for <sha>
free() { flock -n "$T/lane-wait" true; }
fresh; is "no kept build to go on with: it waits" "good.$d4/l7r-gate settled 1" "$(ahead) $(runs)"
d5=$(moved rust/gate/c5 v5); : > "$PAUSE.c5"; : > "$CALLS"
is "develop's build to come: the one that stands, and owed" "good.$d4/l7r-gate owed" "$(ahead)"
until_ called "c5 v5"; until_ in_place "$d5"; is "the refresh has a runner's place" 0 $?
is "at the runner's own niceness" "run $at" "$(grep run "$CALLS")"
is "asked again as it runs: owed still, no second build" "good.$d4/l7r-gate owed 1" "$(ahead) $(runs)"
rm "$PAUSE.c5"; until_ free; is "once it ends: the new build, nothing owed" "good.$d5/l7r-gate settled" "$(ahead)"
# a builder's refresh in the way, at a worse niceness, gives way to it as to a query that waits
moved rust/gate/c4 v6 > /dev/null; d6=$(moved rust/gate/c5 v6); : > "$CALLS"; : > "$PAUSE.c4"; background nice -n 3; until_ called "c4 v6"
is "a builder's refresh runs: owed" "good.$d5/l7r-gate owed" "$(ahead)"
until_ test -e "$T/give-way"; rm "$PAUSE.c4"; wait "$BG"; is "it gives way" 75 $?
until_ free; is "and promotion's builds on, at its own niceness" "good.$d6/l7r-gate settled run $at" "$(ahead) $(grep run "$CALLS" | tail -n 1)"
# one cut short left no build and no stamp: asked for again. One that failed is stamped, its line said, and stands until develop moves
d7=$(moved rust/gate/c5 v7); : > "$CALLS"
exec 7<> "$T/lane-wait"; flock 7; is "another query's refresh is on its way: owed, none started" "good.$d6/l7r-gate owed 0" "$(ahead) $(runs)"
exec 7>&-; export BREAK=1; is "that one gone with no build: asked for again" "good.$d6/l7r-gate owed" "$(ahead)"
until_ test -e "$T/failed"; until_ free; unset BREAK
is "it failed: the kept build stays, nothing owed" "good.$d6/l7r-gate settled 1" "$(ahead) $(runs)"
is "its one line is kept for the next call" 1 "$(grep -c "develop's ${d7:0:10} did not build" "$T/notice")"
d8=$(moved rust/gate/c5 v8); is "develop moved: asked for again" "good.$d6/l7r-gate owed" "$(ahead)"
until_ test -e "$T/good.$d8/clone"; until_ free; is "and built" "good.$d8/l7r-gate settled" "$(ahead)"

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.16.sh: all passed"
exit "$FAILED"
