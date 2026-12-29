#!/usr/bin/env bash
# test-karo-gate.18.sh - the eighteenth shard of karo-gate.sh's suite: THE SHELL'S BUILDS STAND IN LINE FOR A COMPILER TOKEN (511 T81;
# scripts/hooks/lib/build-slot-pool.sh, `_build_slot_behind`), in the one line of rust/gate/crates/rustc/src/rustc/slot/ticket.rs: the longest
# waiter goes first, a call just come overtakes nobody, and no dead waiter, stopped one or one of another kind holds the line up.
set -o pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
until_() { local _; for _ in $(seq 600); do "$@" && return 0; sleep 0.05; done; return 1; }
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^MAKE|^MFLAGS$'); do unset "$v"; done
S="$TMP/slots"; mkdir -p "$S" "$TMP/cgroup"; echo $((10 << 30)) > "$TMP/cgroup/memory.max"
export KARO_MEM_CGROUP="$TMP/cgroup"
. "$ROOT/scripts/hooks/lib/build-slot.sh"
tickets() { ls "$S" | grep -c '^wait-'; }
stand() { [ "$(tickets)" -eq "$1" ]; }
# build <name> [critical [gate]]: joins the pool, says its name while it holds its token, and gives the token back
build() { BUILD_SLOT_LINE= BUILD_SLOT_T0=; _build_slot_join "$S" "${2:-}" "${3:-}" "$TMP" 2> /dev/null; echo "$1" >> "$TMP/order"; echo "$BUILD_SLOT_LINE" > "$TMP/line-$1"; build_slot_drop; }
order() { [ ! -e "$TMP/order" ] || tr '\n' ' ' < "$TMP/order"; }

# 1. the names are pool.rs' own: `a_kind_is_named_as_the_shell_names_it` (tests/ticket.rs) holds the same words
is "a long build's kind" wait-0-4-2-8-111- "$(_build_slot_kind "$S" 8 2 2 '' '')"
is "a short build's" wait-1-4-2-8-111- "$(KARO_TOOL_BUILD_SLOT=small _build_slot_kind "$S" 8 2 2 '' '')"
is "a critical build's" wait-2-0-0-8-111- "$(KARO_TOOL_BUILD_SLOT=small _build_slot_kind "$S" 8 2 2 1 '')"
is "a count set by hand, a reserve past it, at places" wait-0-3-0-4-000- "$(KARO_BUILD_TOKENS=4 KARO_BUILD_POLICY=places _build_slot_kind "$S" 4 9 2 '' '')"
is "a builder's gate build has a line of its own" wait-gate-4-2-8-111- "$(_build_slot_kind "$S" 8 2 2 '' 1)"

# 1b. the machine's compiler places, `make tiers SET=compiler-places=<n>`: read as `karo_lane::compiler_places` reads them (its test holds the
# same words); a build may start on every place added, the memory limit lowers them, and the run's own variable stands over them. In a
# directory of its own: a build killed here leaves its ticket
P="$TMP/places"; mkdir -p "$P"
places() { printf "$1" > "$P/compiler-places"; _build_slot_laid "$P" compiler-places 8; echo "$_BUILD_SLOT_LAID"; }
laid() { printf "$2" > "$P/laid"; _build_slot_laid "$P" laid 2 $1; echo "$_BUILD_SLOT_LAID"; rm "$P/laid"; }  # <none or ""> <text>
is "a share laid as 0 is none, 00 and a word are no count" "0 2 2 5" "$(laid none 0) $(laid none 00) $(laid none x) $(laid none 5)"
is "...and 0 is no count where one at least is asked" 2 "$(laid "" 0)"
is "the places: the words that are a count and those that are none" "10 9 99 8 8 8 8 8 8 8" \
  "$(echo $(for w in '10\n' ' 9 \n12\n' 99 100 0 010 +9 ten '\n' ''; do places "$w"; done))"
# starts [critical]: how many builds hold a first token at once, each its own process, until one more would wait
starts() {
  local n=0 pid pids=()
  while [ "$n" -lt 20 ]; do
    rm -f "$TMP/up"
    ( KARO_BUILD_SLOT_POLL=0.05; _build_slot_join "$P" "${1:-}" '' "$TMP" 2> /dev/null; : > "$TMP/up"; exec sleep 60 ) & pid=$!; pids+=("$pid")
    for _ in $(seq 60); do [ -e "$TMP/up" ] && break; sleep 0.05; done
    [ -e "$TMP/up" ] || break
    n=$((n + 1))
  done
  kill "${pids[@]}" 2>/dev/null; wait "${pids[@]}" 2>/dev/null; echo "$n"
}
echo 10 > "$P/compiler-places"
is "at ten: six ordinary builds start, and ten critical ones" "6 10" "$(starts) $(starts 1)"
echo $((8 << 30)) > "$TMP/cgroup/memory.max"
is "at ten under an 8 GiB limit: four places, one of them ordinary" 1 "$(starts)"
echo $((10 << 30)) > "$TMP/cgroup/memory.max"
is "at ten with KARO_BUILD_TOKENS=5 in the run's own environment: five places" 1 "$(KARO_BUILD_TOKENS=5 starts)"
rm "$P/compiler-places"
is "set back: four ordinary builds, as before" 4 "$(starts)"

export KARO_BUILD_TOKENS=1 KARO_BUILD_TOKENS_RESERVED=0 KARO_BUILD_TOKENS_EXPRESS=0
K=$(_build_slot_kind "$S" 1 0 0 '' '')

# 2. three waiters, the later come the oftener it looks: served as they came, and no ticket left
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
exec 8<> "$S/token-0"; flock 8
n=0; pids=()
for poll in 0.8 0.2 0.02; do
  n=$((n + 1)); KARO_BUILD_SLOT_POLL=$poll build "$n" 8>&- & pids+=($!)
  until_ stand "$n"
done
exec 8>&-; wait "${pids[@]}"
is "served in the order they came" "1 2 3 " "$(order)"
is "no ticket outlives its wait" 0 "$(tickets)"

# 3. a call just come overtakes no living ticket, the token free; it goes once that waiter has gone
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
rm -f "$TMP/order"; older="$S/${K}00000000000000000001-1-0"
exec 8<> "$older"; flock 8
KARO_BUILD_SLOT_POLL=0.02 build young 8>&- & pid=$!
until_ stand 2; sleep 0.3
is "a call just come waits behind it" "" "$(order)"
rm -f "$older"; exec 8>&-; wait "$pid"
is "and goes when it has gone" "young " "$(order)"

# 4. a dead waiter's ticket is removed; a stopped one's is passed over and left
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
rm -f "$TMP/order"; : > "$older"; build a
is "a dead waiter holds nobody up" "a 0" "$(order)$(tickets)"
exec 8<> "$older"; flock 8; touch -d '1 minute ago' "$older"; build b 8>&-
is "a stopped waiter is passed over, its place kept" "a b 1" "$(order)$(tickets)"
rm -f "$older"; exec 8>&-

# 5. a waiter touches its ticket at each look
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
exec 8<> "$S/token-0"; flock 8
KARO_BUILD_SLOT_POLL=0.02 build c 8>&- & pid=$!
until_ stand 1; own=$(ls "$S"/wait-*); touch -d '1 minute ago' "$own"
fresh() { [ $(($(date +%s) - $(stat -c %Y "$own"))) -lt 30 ]; }
until_ fresh; is "a waiter keeps its ticket fresh" 0 $?

# 6. a build that leaves the line takes its ticket with it
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
tool_store_settled() { [ -e "$TMP/leave" ]; }
( BUILD_SLOT_STORE=1 KARO_BUILD_SLOT_POLL=0.02; _build_slot_join "$S" "" "" "$TMP" 2> /dev/null; echo "${BUILD_SLOT_OUT:-}" > "$TMP/left" ) 8>&- & left=$!
until_ stand 2; : > "$TMP/leave"; wait "$left"
is "left with no ticket behind" "1 1" "$(cat "$TMP/left") $(tickets)"
exec 8>&-; wait "$pid"

# 7. a long build's ticket holds back no critical build and no builder's gate build
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
unset KARO_BUILD_TOKENS KARO_BUILD_TOKENS_RESERVED KARO_BUILD_TOKENS_EXPRESS
rm -f "$TMP/order"; exec 8<> "$S/$(_build_slot_kind "$S" 8 2 2 '' '')00000000000000000001-1-0"; flock 8
build critical 1 8>&-; build gate "" 1 8>&-
is "another kind's waiter holds nobody back" "critical gate " "$(order)"
exec 8>&-

# 7b. a waiter reads the count again at each look (S1862): begun at five places and raised to nine, it stands in the new count's line from its
# first start on and takes a place past the five, ahead of a later build that looks oftener; cut to one, it takes none past the one
# Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
S0=$S S="$TMP/moves"; mkdir "$S"; rm -f "$TMP/order"
line() { [ "$(ls "$S" | grep -c "^wait-0-4-2-$1-")" -eq "$2" ]; }
joined() { local n=${1#wait-0-4-2-?-111-}; echo $((10#${n%%-*} / 1000)); }  # when the ticket's build joined its line, in microseconds
at_one() { ls "$S" | grep -q '^wait-2-0-0-1-'; }
tokens=(); for i in 0 1 2 3 4 5 6 7; do exec {fd}<> "$S/token-$i"; flock "$fd"; tokens+=("$fd"); done
exec 8<> "$S/token-8"; flock 8; echo 5 > "$S/compiler-places"
KARO_BUILD_SLOT_POLL=0.4 build older 8>&- & pids=($!); until_ line 5 1; began=$(ls "$S" | grep '^wait-')
echo 9 > "$S/compiler-places"
KARO_BUILD_SLOT_POLL=0.02 build younger 8>&- & pids+=($!); until_ line 9 2
is "the count raised, both stand in one line, the older's start as it was" "${began/-5-/-9-}" "$(ls "$S" | grep '^wait-' | head -1)"
exec 8>&-; wait "${pids[@]}"
is "a place past the count it began with goes to the longest waiter" "older younger " "$(order)"
is "its wait names the line it began in and the one it ended in" "wait-0-4-2-5-111-,wait-0-4-2-9-111-,$(joined "$began")," "$(cat "$TMP/line-older")"
is "...and one the settings never moved names one line" wait-0-4-2-9-111-,wait-0-4-2-9-111-, "$(sed 's/[0-9]*,$//' "$TMP/line-younger")"
# the words the launchers give the gate for the wait's own `Phase` line, none where the build never waited
printf '#!/bin/sh\necho "$@"' > "$TMP/gate"; sed -i "s|echo .*|& > $TMP/told|" "$TMP/gate"; chmod +x "$TMP/gate"
BUILD_SLOT_T0=1 BUILD_SLOT_T1=2 BUILD_SLOT_KIND=none BUILD_SLOT_LINE=$(cat "$TMP/line-older") build_slot_phase "$TMP/gate" "$TMP" 2 0 x
is "the wait's line is told them" "--line $(cat "$TMP/line-older")" "$(grep -o -- '--line .*' "$TMP/told")"
BUILD_SLOT_T0= BUILD_SLOT_KIND=none BUILD_SLOT_LINE=x,x, build_slot_phase "$TMP/gate" "$TMP" 2 0 x
is "...and no build that did not wait" "" "$(grep -o -- '--line .*' "$TMP/told")"
rm -f "$TMP/order"; exec 8<> "$S/token-8"; flock 8
KARO_BUILD_SLOT_POLL=0.02 build cut 8>&- & pids=($!); until_ line 9 1
echo 1 > "$S/compiler-places"; until_ at_one
exec 8>&-; sleep 0.3
is "the count cut, a free place past it is not taken" "" "$(order)"
echo 9 > "$S/compiler-places"; wait "${pids[@]}"
is "and it is once the count is set back" "cut 0" "$(order)$(tickets)"
for fd in "${tokens[@]}"; do exec {fd}>&-; done
S=$S0

# 8. a build waits for its target directory before a token (519 T13): held by cargo's lock, it takes no token, stands in no line, and leaves
# both to another directory's build; it says what it waits on, and starts once the lock is let go
# Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
export KARO_BUILD_TOKENS=1 KARO_BUILD_TOKENS_RESERVED=0 KARO_BUILD_TOKENS_EXPRESS=0 KARO_BUILD_SLOT_POLL=0.02
T="$TMP/target"; mkdir -p "$T/a" "$T/b"; rm -f "$TMP/order" "$S"/wait-*
exec 8<> "$T/a/.cargo-lock"; flock 8
( who="the waiter"; KARO_BUILD_SLOT_NOTICE=50000 BUILD_SLOT_TARGET="$T/a"; _build_slot_join "$S" "" "" "$TMP" 2> "$TMP/said"
  echo waiter >> "$TMP/order"; build_slot_drop ) 8>&- & pid=$!
until_ grep -q 'waiting on another build in' "$TMP/said"
is "it says what it waits on, with no token held" "l7r-tools: waiting on another build in $T/a, 0 s so far; no compiler token is held meanwhile (519 T13): the waiter" "$(head -1 "$TMP/said")"
_build_slot_wanted "$S" && marked=1 || marked=
is "its target held, it has no ticket and no mark" "0 " "$(tickets) $marked"
BUILD_SLOT_TARGET="$T/b" build other 8>&-
is "another directory's build takes the token" "other " "$(order)"
exec 8>&-; wait "$pid"
is "it starts once the lock is let go" "other waiter 0" "$(order)$(tickets)"

# 9. it leaves the line for a target taken while it stood in it, and comes back in its old place, ahead of a later waiter
# Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
rm -f "$TMP/order"; exec 7<> "$S/token-0"; flock 7
BUILD_SLOT_TARGET="$T/a" build first 7>&- & pids=($!); until_ stand 1; ticket=$(ls "$S"/wait-*)
build second 7>&- & pids+=($!); until_ stand 2
exec 8<> "$T/a/.cargo-lock"; flock 8; until_ stand 1
is "the target taken, its ticket is gone" "" "$(ls "$ticket" 2>/dev/null)"
exec 8>&-; until_ stand 2
is "the target free, its ticket is the one it had" "$ticket" "$(ls "$S"/wait-* | head -1)"
exec 7>&-; wait "${pids[@]}"
is "and it goes first" "first second " "$(order)"
is "its wait says that it left the line, the other's does not" "left:" "$(sed 's/.*,//' "$TMP/line-first"):$(sed 's/.*,//' "$TMP/line-second")"

# 10. the turn: two builds of one directory with a token free for each, and cargo's lock taken by neither yet - one holds a token, the other
# gives its own back and waits; the turn goes with the slot's drop
# Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
export KARO_BUILD_TOKENS=2
rm -f "$TMP/order" "$TMP/go"
held() { local i n=0; for i in 0 1; do flock -n "$S/token-$i" true 2>/dev/null || n=$((n + 1)); done; echo "$n"; }
turner() { BUILD_SLOT_TARGET="$T/new"; _build_slot_join "$S" "" "" "$TMP" 2> /dev/null; echo up >> "$TMP/order"; until_ [ -e "$TMP/go" ]; build_slot_drop; }
# (no growth: the broker's own tokens would be counted)
_build_slot_grown() { return 1; }
turner & pids=($!); turner & pids+=($!)
until_ [ -e "$TMP/order" ]; sleep 0.5
is "one of the two has started, on the one token held" "up 1" "$(order)$(held)"
: > "$TMP/go"; wait "${pids[@]}"
is "the other starts once it has ended" "up up 0" "$(order)$(held)"

# the library is two files, the second sourced last by the first: a copy without it must fail the launcher that sources it
mkdir "$TMP/half"; cp "$ROOT/scripts/hooks/lib/build-slot.sh" "$TMP/half/"
is "a copy with the first file alone fails its launcher" failed "$(bash -c '. "$1" 2> /dev/null && echo sourced || echo failed' _ "$TMP/half/build-slot.sh")"
cp "$ROOT/scripts/hooks/lib/build-slot-pool.sh" "$TMP/half/"
is "...and with both is sourced" sourced "$(bash -c '. "$1" 2> /dev/null && echo sourced || echo failed' _ "$TMP/half/build-slot.sh")"

[ "$FAILED" -eq 0 ] && echo "test-karo-gate.18.sh: all passed"
exit "$FAILED"
