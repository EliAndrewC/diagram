#!/usr/bin/env bash
# test-l7r-gate.18.sh - the eighteenth shard of l7r-gate.sh's suite: THE SHELL'S BUILDS STAND IN LINE FOR A COMPILER TOKEN (511 T81;
# scripts/hooks/lib/build-slot.sh, `_build_slot_behind`), in the one line of rust/gate/crates/rustc/src/rustc/slot/ticket.rs: the longest
# waiter goes first, a call just come overtakes nobody, and no dead waiter, stopped one or one of another kind holds the line up.
set -o pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
until_() { local _; for _ in $(seq 600); do "$@" && return 0; sleep 0.05; done; return 1; }
for v in $(compgen -e | grep -E '^L7R_|^CARGO_|^MAKE|^MFLAGS$'); do unset "$v"; done
S="$TMP/slots"; mkdir -p "$S" "$TMP/cgroup"; echo $((10 << 30)) > "$TMP/cgroup/memory.max"
export L7R_MEM_CGROUP="$TMP/cgroup"
. "$ROOT/scripts/hooks/lib/build-slot.sh"
tickets() { ls "$S" | grep -c '^wait-'; }
stand() { [ "$(tickets)" -eq "$1" ]; }
# build <name> [critical [gate]]: joins the pool, says its name while it holds its token, and gives the token back
build() { _build_slot_join "$S" "${2:-}" "${3:-}" "$TMP" 2> /dev/null; echo "$1" >> "$TMP/order"; build_slot_drop; }
order() { [ ! -e "$TMP/order" ] || tr '\n' ' ' < "$TMP/order"; }

# 1. the names are pool.rs' own: `a_kind_is_named_as_the_shell_names_it` (tests/ticket.rs) holds the same words
is "a long build's kind" wait-0-4-2-8-111- "$(_build_slot_kind "$S" 8 2 2 '' '')"
is "a short build's" wait-1-4-2-8-111- "$(L7R_TOOL_BUILD_SLOT=small _build_slot_kind "$S" 8 2 2 '' '')"
is "a critical build's" wait-2-0-0-8-111- "$(L7R_TOOL_BUILD_SLOT=small _build_slot_kind "$S" 8 2 2 1 '')"
is "a count set by hand, a reserve past it, at places" wait-0-3-0-4-000- "$(L7R_BUILD_TOKENS=4 L7R_BUILD_POLICY=places _build_slot_kind "$S" 4 9 2 '' '')"
is "a builder's gate build has a line of its own" wait-gate-4-2-8-111- "$(_build_slot_kind "$S" 8 2 2 '' 1)"

export L7R_BUILD_TOKENS=1 L7R_BUILD_TOKENS_RESERVED=0 L7R_BUILD_TOKENS_EXPRESS=0
K=$(_build_slot_kind "$S" 1 0 0 '' '')

# 2. three waiters, the later come the oftener it looks: served as they came, and no ticket left
exec 8<> "$S/token-0"; flock 8
n=0; pids=()
for poll in 0.8 0.2 0.02; do
  n=$((n + 1)); L7R_BUILD_SLOT_POLL=$poll build "$n" 8>&- & pids+=($!)
  until_ stand "$n"
done
exec 8>&-; wait "${pids[@]}"
is "served in the order they came" "1 2 3 " "$(order)"
is "no ticket outlives its wait" 0 "$(tickets)"

# 3. a call just come overtakes no living ticket, the token free; it goes once that waiter has gone
rm -f "$TMP/order"; older="$S/${K}00000000000000000001-1-0"
exec 8<> "$older"; flock 8
L7R_BUILD_SLOT_POLL=0.02 build young 8>&- & pid=$!
until_ stand 2; sleep 0.3
is "a call just come waits behind it" "" "$(order)"
rm -f "$older"; exec 8>&-; wait "$pid"
is "and goes when it has gone" "young " "$(order)"

# 4. a dead waiter's ticket is removed; a stopped one's is passed over and left
rm -f "$TMP/order"; : > "$older"; build a
is "a dead waiter holds nobody up" "a 0" "$(order)$(tickets)"
exec 8<> "$older"; flock 8; touch -d '1 minute ago' "$older"; build b 8>&-
is "a stopped waiter is passed over, its place kept" "a b 1" "$(order)$(tickets)"
rm -f "$older"; exec 8>&-

# 5. a waiter touches its ticket at each look
exec 8<> "$S/token-0"; flock 8
L7R_BUILD_SLOT_POLL=0.02 build c 8>&- & pid=$!
until_ stand 1; own=$(ls "$S"/wait-*); touch -d '1 minute ago' "$own"
fresh() { [ $(($(date +%s) - $(stat -c %Y "$own"))) -lt 30 ]; }
until_ fresh; is "a waiter keeps its ticket fresh" 0 $?

# 6. a build that leaves the line takes its ticket with it
leave() { [ -e "$TMP/leave" ] && BUILD_SLOT_OUT=left; }
( BUILD_SLOT_LEAVE=leave L7R_BUILD_SLOT_POLL=0.02; _build_slot_join "$S" "" "" "$TMP" 2> /dev/null; echo "${BUILD_SLOT_OUT:-}" > "$TMP/left" ) 8>&- & left=$!
until_ stand 2; : > "$TMP/leave"; wait "$left"
is "left with no ticket behind" "left 1" "$(cat "$TMP/left") $(tickets)"
exec 8>&-; wait "$pid"

# 7. a long build's ticket holds back no critical build and no builder's gate build
unset L7R_BUILD_TOKENS L7R_BUILD_TOKENS_RESERVED L7R_BUILD_TOKENS_EXPRESS
rm -f "$TMP/order"; exec 8<> "$S/$(_build_slot_kind "$S" 8 2 2 '' '')00000000000000000001-1-0"; flock 8
build critical 1 8>&-; build gate "" 1 8>&-
is "another kind's waiter holds nobody back" "critical gate " "$(order)"
exec 8>&-

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.18.sh: all passed"
exit "$FAILED"
