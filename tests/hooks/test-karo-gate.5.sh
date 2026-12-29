#!/usr/bin/env bash
# test-karo-gate.5.sh - the fifth shard of karo-gate.sh's suite: THE TOOL BUILDS TAKE A BUILD SLOT AND WRITE A PHASE LINE (feature 461
# T207; scripts/hooks/lib/build-slot.sh). The three launchers of `cargo build --profile tool` - karo-gate.sh, karo-guard.sh's detached
# build and tool-source.sh's refresh - each run beside a fake cargo that says whether it ran under the mark and which slot file is
# held, on a scratch slot directory (`KARO_BUILD_SLOT_DIR`, which opts a seamed call in), with a fake gate as the Phase writer.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(mktemp -d); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
has() { # label needle haystack
  case $3 in *"$2"*) printf 'ok    %s\n' "$1" ;; *) printf 'FAIL  %s\n      wanted it to hold [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1 ;; esac
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset CARGO_BUILD_JOBS CARGO_MAKEFLAGS MAKEFLAGS KARO_BUILD_TOKENS KARO_BUILD_TOKENS_RESERVED KARO_BUILD_CRITICAL KARO_BUILD_JOBS KARO_BUILD_JOBS_SMALL KARO_BUILD_SLOT_HELD KARO_GATE_STALE_OK KARO_GATE_FRESH KARO_GUARD_FRESH KARO_TOOLS_DIR KARO_BUILD_SLOTS KARO_BUILD_SLOTS_SMALL KARO_BUILD_SLOT_CEILING

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate" "$C/rust/guard"
cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT/scripts/hooks/karo-guard.sh" "$C/scripts/hooks/"
cp "$ROOT/scripts/hooks/lib/"*.sh "$C/scripts/hooks/lib/"
: > "$C/rust/Cargo.toml"; : > "$C/rust/Cargo.lock"; : > "$C/rust/gate/lib.rs"; : > "$C/rust/guard/lib.rs"
SLOTS="$TMP/slots"; mkdir -p "$SLOTS"
# the fake cargo: the mark it ran under and each slot file's state (`held` where a look cannot lock it), then the binaries
cat > "$TMP/cargo" <<'EOF'
#!/usr/bin/env bash
s=; for f in small-0 slot-0 slot-1; do flock -n "$SLOTS/$f" true 2>/dev/null && s+=" $f:free" || s+=" $f:held"; done
echo "mark=${KARO_BUILD_SLOT_HELD:-}$s" >> "$CALLS"
echo "cargo-jobs=${CARGO_BUILD_JOBS-unset}" >> "$JOBSLOG"
# each build directory whose turn is held as this cargo runs (519 T13)
for t in "$CARGO_TARGET_DIR"/*/.karo-turn; do [ -e "$t" ] && ! flock -n "$t" true && echo "$t" >> "$TURNS"; done
echo "cargo-flags=${CARGO_MAKEFLAGS-unset}" >> "$JOBSLOG"
# (none looked at under PROBE_GROW: a look holds the token while it lasts, so the broker, choosing at that instant, passed it over for the
# next and the case read `grown=token-0:free`, 499 T87)
[ -n "${PROBE_GROW:-}" ] || for i in 0 2; do flock -n "$SLOTS/token-$i" true 2>/dev/null && echo "token-$i=free" >> "$JOBSLOG" || echo "token-$i=held" >> "$JOBSLOG"; done
# PROBE_GROW: one more token read from the jobserver (the broker offers it), token-3 (PROBE_TOKEN) then held, and the byte given back
if [ -n "${PROBE_GROW:-}" ] && [[ ${CARGO_MAKEFLAGS:-} == *fifo:* ]] && exec 7<> "${CARGO_MAKEFLAGS##*fifo:}" && read -r -N 1 -t "${PROBE_WAIT:-5}" -u 7 b; then
  p=token-${PROBE_TOKEN:-3}; flock -n "$SLOTS/$p" true 2>/dev/null && echo "grown=$p:free" >> "$JOBSLOG" || echo "grown=$p:held" >> "$JOBSLOG"; printf %s "$b" >&7
fi
# PROBE_JSON: one artifact compiled, in cargo's JSON on stdout (499 T55)
[ -n "${PROBE_JSON:-}" ] && printf '%s\n' '{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"karo_probe"},"fresh":false}'
# PROBE_LOG: cargo's log of why it compiles a crate among its own words on stderr, only where it is asked (S1750)
[ -n "${PROBE_LOG:-}" ] && [ -n "${CARGO_LOG:-}" ] && { at="  0.1s  INFO x{target=\"p\"}: $CARGO_LOG"; at="${at%=info}: "
  printf '%s\n' 'warning: before' "${at}fingerprint error for p" "$at    err: no \`x\`" '' 'Caused by:' '    No such file' 'warning: after' '    kept' >&2; }
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in karo-gate karo-rust karo-guard; do
  printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "tool-jobs=${CARGO_BUILD_JOBS-unset}" >> "$JOBSLOG"\necho "tool-flags=${CARGO_MAKEFLAGS-unset}" >> "$JOBSLOG"\ns=; for f in small-0 slot-0 slot-1; do flock -n "$SLOTS/$f" true 2>/dev/null && s+=" $f:free" || s+=" $f:held"; done\necho "ran$s"\n' > "$CARGO_TARGET_DIR/tool/$b"
done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
# the fake Phase writer: its arguments, a line a call, and the cargo JSON it was named copied to $PHASES.json; OLD_GATE set, it refuses
# `--cargo-json` as a gate binary built before it does
printf '#!/usr/bin/env bash\na=("$@"); for i in "${!a[@]}"; do [ "${a[$i]}" = --cargo-json ] || continue; [ -n "${OLD_GATE:-}" ] && exit 2; cat "${a[$((i + 1))]}" > "$PHASES.json"; done\necho "$*" >> "$PHASES"\n' > "$TMP/phase-gate"
chmod +x "$TMP/cargo" "$TMP/phase-gate"
export SLOTS TURNS="$TMP/turns" JOBSLOG="$TMP/jobs" CALLS="$TMP/calls" PHASES="$TMP/phases" KARO_BUILD_SLOT_DIR="$SLOTS" KARO_TOOL_PHASE_GATE="$TMP/phase-gate" \
  KARO_MEM_CGROUP="$TMP/cgroup" KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo" KARO_BUILD_SLOT_POLL=0.05
# every section but 18, 20 and 22 holds the two counted slots alone: no room slot past them
export KARO_BUILD_SLOTS_ROOM=0
# and every section but 21 the lane's own token off, so an ordinary build's first is token-2
export KARO_BUILD_TOKENS_EXPRESS=0
mkdir -p "$TMP/cgroup"; limit() { echo "$(($1 << 30))" > "$TMP/cgroup/memory.max"; }; limit 10
gate() { "$C/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err"; }
last() { tail -n 1 "$1" 2>/dev/null; }
# the last start mark of a holds.jsonl, its `Token` lines passed over (499 T30)
lasthold() { grep '"ev":"Hold"' "$1" 2>/dev/null | tail -n 1; }
fresh() { rm -rf "$TMP/target" "$CALLS" "$PHASES"; }
# hold <file>...: each slot file locked by a holder in the background until `release`
# (each holder execs into its sleep, so the pid killed is the one holding the lock; HELD_<file> names it)
hold() { local f; for f in "$@"; do bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$SLOTS/$f" & printf -v "HELD_${f//-/_}" %s $!; done
  for f in "$@"; do for _ in $(seq 100); do flock -n "$SLOTS/$f" true 2>/dev/null || break; sleep 0.05; done; done; }
release() { kill $(jobs -p) 2>/dev/null; wait 2>/dev/null; }

# 1. a gate build takes a wide slot (the census put it past the lane's class): its cargo under the mark, the slot held; the tool it then runs holds none
fresh
out=$(gate x)
is "gate build: under the mark, in a wide slot" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
is "gate build: the tool it runs holds no slot" "ran small-0:free slot-0:free slot-1:free" "$out"
has "gate build: its Phase line, src rust, step tool-build, named karo-gate" "measure event-log phase --root $C --src rust tool-build:" "$(last "$PHASES")"
has "gate build: the line's code and name" ":0:karo-gate" "$(last "$PHASES")"
case $(last "$PHASES") in *--feature*) is "gate build: a tree's own build names no owner (470 T74)" none named ;; *) is "gate build: a tree's own build names no owner (470 T74)" 1 1 ;; esac
case $(last "$PHASES") in *slot-wait*) is "gate build: no wait, no slot-wait line" none waited ;; *) is "gate build: no wait, no slot-wait line" 1 1 ;; esac
# its hold's start mark beside the slots, written at the take (470 T49): a killed build writes no Phase line, the mark stays
m=$(lasthold "$SLOTS/holds.jsonl")
has "gate build: its start mark, a Hold of step tool-build" '"ev":"Hold","src":"rust","t0":"' "$m"
has "gate build: the mark's tree" "\"clone\":\"$C\",\"make\":\"" "$m"
has "gate build: the mark's step and name" '"step":"tool-build","name":"karo-gate","pid":' "$m"
has "gate build: the mark's slot" '"slot":"wide","who":"tree (pid ' "$m"

is "gate build: it holds its own directory's turn (519 T13)" "$TMP/target/tool/.karo-turn" "$(last "$TURNS")"
flock -n "$TMP/target/tool/.karo-turn" true; is "gate build: the turn let go at its end" 0 $?

# 2. the rust verb builds karo-rust the same way
rm -f "$TMP/target/tool/karo-rust"
gate rust y > /dev/null
has "karo-rust build: its Phase line names it" ":0:karo-rust" "$(last "$PHASES")"

# 3. a wide slot held: the next one taken; with the knob at `small`, the lane first, and where it is held a wide slot free then
fresh; hold slot-0
gate x > /dev/null
is "one wide slot held: the other taken" "mark=1 small-0:free slot-0:held slot-1:held" "$(last "$CALLS")"
release; fresh
KARO_TOOL_BUILD_SLOT=small gate x > /dev/null
is "knob small: the lane taken" "mark=1 small-0:held slot-0:free slot-1:free" "$(last "$CALLS")"
fresh; hold small-0
KARO_TOOL_BUILD_SLOT=small gate x > /dev/null
is "knob small, one lane place held: the second taken, no wide slot (489 T57)" "mark=1 small-0:held slot-0:free slot-1:free" "$(last "$CALLS")"
has "knob small, one lane place held: small-1 signed" "tree (pid " "$(cat "$SLOTS/small-1" 2>/dev/null)"
fresh
KARO_BUILD_SLOTS_SMALL=many KARO_TOOL_BUILD_SLOT=small gate x > /dev/null
is "knob small, the lane's width no number: its default, two" "mark=1 small-0:held slot-0:free slot-1:free" "$(last "$CALLS")"
release; fresh; hold small-0 small-1
KARO_TOOL_BUILD_SLOT=small gate x > /dev/null
is "knob small, lane held: a free wide slot taken" "mark=1 small-0:held slot-0:held slot-1:free" "$(last "$CALLS")"
release

# 4. every slot held: it waits, and takes the first freed; its wait is a slot-wait line, code 0
fresh; hold slot-0 slot-1
( sleep 3; kill "$HELD_slot_1" ) &
gate x > /dev/null
is "all held: the freed slot taken (the lane never)" "mark=1 small-0:free slot-0:held slot-1:held" "$(last "$CALLS")"
has "all held: the wait written as slot-wait, code 0" "slot-wait:" "$(last "$PHASES")"
w=$(last "$PHASES"); w=${w#*slot-wait:}; w=${w%% *}
is "all held: the slot-wait span's code" 0 "${w##*:}"
release

# 5. past the ceiling it runs without one, said, its slot-wait code 1, and writes no start mark
fresh; rm -f "$SLOTS/holds.jsonl"; hold small-0 slot-0 slot-1
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is "ceiling: built without the mark" "mark= small-0:held slot-0:held slot-1:held" "$(last "$CALLS")"
is "ceiling: no hold, no start mark" 0 "$(cat "$SLOTS/holds.jsonl" 2>/dev/null | grep -c '"ev":"Hold"')"
has "ceiling: said on stderr" "runs without one" "$(cat "$TMP/err")"
w=$(last "$PHASES"); w=${w#*slot-wait:}; w=${w%% *}
is "ceiling: the slot-wait span's code" 1 "${w##*:}"
release

# 6. under a holder's mark (a check's cargo running the launcher): no slot taken; its tool-build line written, marked nested, no
#    slot-wait line - so a rebuild a test causes shows as tool-build in `make task-time`, which books it inside the holder's step (461 T219)
fresh
KARO_BUILD_SLOT_HELD=1 gate x > /dev/null
is "under the mark: no slot taken (the holder's)" "mark=1 small-0:free slot-0:free slot-1:free" "$(last "$CALLS")"
has "under the mark: its tool-build line, marked nested" "--src rust --nested tool-build:" "$(last "$PHASES")"
has "under the mark: the line's code and name" ":0:karo-gate" "$(last "$PHASES")"
case $(last "$PHASES") in *slot-wait*) is "under the mark: no slot-wait line" none waited ;; *) is "under the mark: no slot-wait line" 1 1 ;; esac

# 7. a test seam with no slot directory of its own takes none and writes no line (a suite's fake build never queues on the machine's)
fresh
( unset KARO_BUILD_SLOT_DIR KARO_TOOL_PHASE_GATE; gate x > /dev/null )
is "seam without a slot dir: no slot" "mark= small-0:free slot-0:free slot-1:free" "$(last "$CALLS")"
is "seam without a phase gate: no line" "" "$(cat "$PHASES" 2>/dev/null)"

# 7b. who writes a real cargo's line: the kept gate, whatever old one the target directory holds, which would name no task or the wrong one
W="$TMP/writer"; mkdir -p "$W/target/tool" "$W/tools/good"
for f in "$W/target/tool/karo-gate" "$W/tools/good/karo-gate"; do printf '#!/bin/sh\n' > "$f"; chmod +x "$f"; done
writer() { (unset KARO_TOOL_PHASE_GATE; . "$C/scripts/hooks/lib/build-slot.sh"; BUILD_SLOT_REAL=$1; build_slot_writer "$W/target" "$W/tools"); }
is "the line's writer: the kept gate before the tree's old one" "$W/tools/good/karo-gate" "$(writer 1)"
is "the line's writer: a test's stand-in cargo has none" "" "$(writer "")"
rm "$W/tools/good/karo-gate"
is "the line's writer: none kept, the tree's own" "$W/target/tool/karo-gate" "$(writer 1)"

# 8. KARO_BUILD_SLOTS=0: no slot and no lane, but the line still written
fresh
KARO_BUILD_SLOTS=0 gate x > /dev/null
is "no slots: built without the mark" "mark= small-0:free slot-0:free slot-1:free" "$(last "$CALLS")"
has "no slots: the build still booked" "tool-build:" "$(last "$PHASES")"

# cargo's log of why it compiled each crate is on the file its Phase writer is named, and cargo's own words alone where they are read (S1750)
# Asserts GATE_TIME_ATTRIBUTED.units_named. Catches a launcher that never asks, or that leaves the log among the words of a red build
said_why() { grep -c 'fingerprint: \(fingerprint error for p\|    err: no\)' "$PHASES.json" 2>/dev/null; }
words() { grep -A3 '^warning: before$' "$1" | paste -sd'|' -; }
fresh; rm -f "$PHASES.json"
PROBE_LOG=1 PROBE_JSON=1 gate x > /dev/null
is "gate build: cargo's reasons named to the Phase writer" 2 "$(said_why)"
is "gate build: cargo's own words alone printed" "warning: before|warning: after|    kept" "$(words "$TMP/err" | cut -d'|' -f1-3)"

# 9. the guard's detached build: under a slot, its line named karo-guard; the call's limit is its own whatever the slots
G="$TMP/gtarget"
guard() { KARO_GUARD_TARGET="$G" KARO_GUARD_CARGO="$TMP/cargo" "$C/scripts/hooks/karo-guard.sh" "$@"; }
fresh; rm -rf "$G"
echo '{}' | KARO_GUARD_BUILD_SECS=20 guard Stop > /dev/null 2>&1
is "guard build: under the mark, in a wide slot" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
is "guard build: it holds its own directory's turn" "$G/tool/.karo-turn" "$(last "$TURNS")"
has "guard build: its Phase line names karo-guard" ":0:karo-guard" "$(last "$PHASES")"
has "guard build: its line says it is never told" "--wide the guard's build is never told" "$(last "$PHASES")"
# what cargo compiled, named as a gate build names it (section 23), by the guard's build and the refresh (499 T62)
fresh; rm -rf "$G"; rm -f "$PHASES.json"
echo '{}' | PROBE_LOG=1 PROBE_JSON=1 KARO_GUARD_BUILD_SECS=20 guard Stop > /dev/null 2>&1
has "guard build: cargo's JSON named to the Phase writer" '"name":"karo_probe"},"fresh":false}' "$(cat "$PHASES.json" 2>/dev/null)"
is "guard build: the file gone after" "" "$(ls "$G" | grep 'cargo\.\(json\|err\)')"
is "guard build: cargo's reasons named to the Phase writer" 2 "$(said_why)"
is "guard build: cargo's own words alone in its log" "warning: before|warning: after|    kept" "$(words "$G/build.log" | cut -d'|' -f1-3)"
has "guard build: its start mark, rooted at the tree and named karo-guard" '"step":"tool-build","name":"karo-guard"' "$(lasthold "$SLOTS/holds.jsonl")"
# every slot held: a call with a good binary waits its own limit (1 s), not the slot's, and the build carries on detached
touch "$C/rust/guard/lib.rs"; sleep 1.1; touch "$C/rust/guard/lib.rs"
hold small-0 slot-0 slot-1
t0=$SECONDS
echo '{}' | KARO_GUARD_BUILD_SECS=1 guard Stop > /dev/null 2>&1
is "guard call beside held slots: back within its own limit" 1 "$(( SECONDS - t0 <= 3 ))"
release
flock -w 20 "$G/guard.lock" true
is "guard build: once a slot freed, the detached build ran under it" "mark=1" "$(last "$CALLS" | cut -d' ' -f1)"

# 10. the develop tools' refresh (464 T62's shared build) takes a slot too, and books its line
# its world in the new shape (476 T88): a checkout M, the coordinator's tree R under its .worktrees/, the registry as the pool writes
# it (serde_json, pretty) naming R under `coordinator` - so R's develop is the common directory's and R is its own switch home
M="$TMP/karo"; R="$M/.worktrees/coordinator"; git init -q -b main "$M"; echo v > "$M/VERSION"; git -C "$M" add -A; git -C "$M" commit -qm v
echo .worktrees/ >> "$M/.git/info/exclude"; git -C "$M" worktree add -q -b coordinator "$R"
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$R" > "$M/.git/builder-pool.json"
fresh
out10=$(KARO_TOOLS_DIR="$TMP/tools" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" 2>&1)
# develop's refresh takes the critical slot, every counted one left to the builders (497 T11)
place10() { grep '"name":"l7r-tools"' "$SLOTS/holds.jsonl" | tail -n 1 | sed 's/.*"slot":"\([^"]*\)".*/\1/'; }
is "tools refresh: under the mark, in the critical slot" "mark=1 small-0:free slot-0:free slot-1:free critical" "$(last "$CALLS") $(place10)"
has "tools refresh: its Phase line, rooted at the coordinator's tree" "--root $R --src rust " "$(last "$PHASES")"
has "tools refresh: named for the tools" ":0:l7r-tools" "$(last "$PHASES")"
# its one owner (470 T74): filed in 464's log as T62's, never by the mirror clone's fallback (feature.json, 9 logs on 2026-12-02)
has "tools refresh: filed under its owner, 464 T62" "--feature 464 --task T62 " "$(last "$PHASES")"
has "tools refresh: the owner a knob" "--feature 999 --task T9 " "$(rm -rf "$TMP/tools/failed" "$TMP"/tools/good*; KARO_TOOLS_OWNER="999 T9" KARO_TOOLS_DIR="$TMP/tools" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" > /dev/null 2>&1; last "$PHASES")"
has "tools refresh: its start mark, rooted at the coordinator's tree and named for the tools" "\"clone\":\"$R\"" "$(grep '"name":"l7r-tools"' "$SLOTS/holds.jsonl" | tail -n 1)"
rm -rf "$TMP/tools/failed" "$TMP"/tools/good*; rm -f "$PHASES.json"
PROBE_LOG=1 PROBE_JSON=1 KARO_TOOLS_DIR="$TMP/tools" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" > "$TMP/refresh.log" 2>&1
has "tools refresh: cargo's JSON named to the Phase writer" '"name":"karo_probe"},"fresh":false}' "$(cat "$PHASES.json" 2>/dev/null)"
is "tools refresh: the file gone after" "" "$(ls "$TMP/tools/target" | grep 'cargo\.\(json\|err\)')"
is "tools refresh: cargo's reasons named to the Phase writer" 2 "$(said_why)"
is "tools refresh: cargo's own words alone in its log" "warning: before|warning: after|    kept" "$(words "$TMP/refresh.log" | cut -d'|' -f1-3)"
has "tools refresh: build.log names the cargo that ran" "with cargo $TMP/cargo" "$out10"
# told by the three binaries' lists (489 T47): none of their sources moved since the last green refresh, so no slot; one that did, the critical one
again10() { rm -f "$SLOTS/holds.jsonl"; rm -rf "$TMP/tools/failed" "$TMP/tools/good" "$TMP/tools/good."*; : > "$CALLS"; KARO_TOOLS_DIR="$TMP/tools" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" > /dev/null 2>&1; }
for b in karo-guard karo-gate karo-rust; do printf '%s: %s\n' "$b" "$TMP/tools/src/VERSION" > "$TMP/tools/target/tool/$b.d"; done
again10
is "tools refresh: nothing of the three moved: no slot" "mark= small-0:free slot-0:free slot-1:free" "$(last "$CALLS")"
is "tools refresh: nothing of the three moved: -j 1, no token" "cargo-jobs=1 token-2=free" "$(grep cargo-jobs "$JOBSLOG" | tail -n 1) $(grep token-2 "$JOBSLOG" | tail -n 1)"
rm -f "$TMP/tools/target/tool/karo-rust.d"; again10
is "tools refresh: one binary with no list: a slot, the critical one" "mark=1 small-0:free slot-0:free slot-1:free critical" "$(last "$CALLS") $(place10)"

# 10b. A DEVELOP THAT MOVED ONLY COMMENTS BUILDS NO TOOL (516 T51; the GM, 2026-12-23): the good build is kept under the new commit too; one
# changed line of code beside the comment, and it is built
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.rebuilt_on_program_change.
refresh10() { KARO_TOOLS_DIR="$TMP/tools" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" 2>&1; }
moved10() { mkdir -p "$R/rust/gate/src"; printf '%b' "$1" > "$R/rust/gate/src/q.rs"; git -C "$R" add -A; git -C "$R" commit -qm q; }
moved10 '// one\nfn q() {}\n'; refresh10 > /dev/null; : > "$CALLS"
moved10 '// two\n\n// words\nfn q() {}\n'; log=$(refresh10)
is "tools refresh: comments alone moved: no cargo ran" "" "$(cat "$CALLS")"
has "tools refresh: comments alone moved: said so" "changes no line a tool is built from" "$log"
is "tools refresh: comments alone moved: the good build is the new commit's" "$(git -C "$R" rev-parse HEAD)" "$(cat "$TMP/tools/good/commit")"
moved10 '// two\nfn q() {}\n'; refresh10 > /dev/null; : > "$CALLS"  # one line of code for another, no comment or blank line moved
moved10 '// two\nfn q() { r() }\n'; refresh10 > /dev/null
is "tools refresh: code moved: cargo ran" "yes" "$([ -s "$CALLS" ] && echo yes)"

# 10c. A DEVELOP THAT MOVED ONLY FILES NO TOOL IS COMPILED FROM BUILDS NONE (526 T12): cargo's own lists are kept with the build, and a test
# file, a test-only crate and a comment beside them are no change of it; a file on the list is, whatever its name, and so is a manifest
ran10() { : > "$CALLS"; refresh10 > "$TMP/log10"; [ -s "$CALLS" ] && echo built || echo "none $([ "$(cat "$TMP/tools/good/commit")" = "$(git -C "$R" rev-parse HEAD)" ] && echo taken)"; }
put10() { mkdir -p "$R/${1%/*}"; printf '%b' "$2" > "$R/$1"; git -C "$R" add -A; git -C "$R" commit -qm "$1"; }
lists10() { for b in karo-guard karo-gate karo-rust; do printf '%s: %s\n' "$b" "$TMP/tools/src/rust/gate/src/q.rs $TMP/tools/src/rust/gate/x/../src/tests.rs" > "$TMP/tools/target/tool/$b.d"; done; }
lists10; put10 rust/gate/src/q.rs 'fn q() { s() }\n'; refresh10 > /dev/null
is "tools refresh: the build keeps cargo's lists as one" "rust/gate/src/q.rs rust/gate/src/tests.rs" "$(paste -sd' ' "$TMP/tools/good/compiled")"
is "tools refresh: no part of the lists is left" "" "$(ls "$TMP/tools/good/" | grep -E 'listed|compiled.all')"
put10 rust/gate/src/q/tests.rs 'fn t() {}\n'
is "tools refresh: a new test file: none built" "none taken" "$(ran10)"
is "tools refresh: the list goes with the build taken" "rust/gate/src/q.rs rust/gate/src/tests.rs" "$(paste -sd' ' "$TMP/tools/good/compiled")"
put10 rust/guard/shared/held_git/src/lib.rs 'fn h() {}\n'; put10 rust/gate/src/q.rs '// why\nfn q() { s() }\n'
is "tools refresh: a test-only crate and a comment: none built" "none taken" "$(ran10)"
put10 rust/gate/src/tests.rs 'fn compiled() {}\n'
is "tools refresh: a file named as a test's that cargo compiled: built" "built" "$(ran10)"
put10 rust/gate/src/q.rs 'mod more;\nfn q() { s() }\n'
is "tools refresh: the line that brings a file in: built" "built" "$(ran10)"
for f in rust/gate/Cargo.toml rust/gate/build.rs rust/Cargo.lock .cargo/config.toml; do
  put10 "$f" 'x = 1\n'
  is "tools refresh: $f, on no list: built" "built" "$(ran10)"
done
# the test module that closes a compiled file is in no program; the same words in a string, one with code after it, and code beside it are
closed10() { put10 rust/gate/src/q.rs "$1#[cfg(test)]\\nmod tests {\\n    fn $2() {}\\n}\\n${3:-}"; }
closed10 'fn q() {}\n' a; refresh10 > /dev/null
closed10 '// why\nfn q() {}\n' b
is "tools refresh: a closing test module and a comment: none built" "none taken" "$(ran10)"
closed10 'fn q() { r() }\n' b
is "tools refresh: code above a closing test module: built" "built" "$(ran10)"
closed10 'const Q: &str = "\n' a '";\n'; refresh10 > /dev/null; closed10 'const Q: &str = "\n' b '";\n'
is "tools refresh: a test module's words in a string: built" "built" "$(ran10)"
closed10 'fn q() {}\n' a 'fn z() {\n}\n'; refresh10 > /dev/null; closed10 'fn q() {}\n' b 'fn z() {\n}\n'
is "tools refresh: a test module with code after it: built" "built" "$(ran10)"
git -C "$R" rm -q rust/gate/src/q.rs; git -C "$R" commit -qm gone
is "tools refresh: a compiled file removed: built" "built" "$(ran10)"
# a program whose list cannot be read leaves the build without one, and then every file counts
rm -f "$TMP/tools/target/tool/karo-rust.d"; put10 rust/gate/src/q.rs 'fn q() {}\n'; refresh10 > /dev/null
is "tools refresh: one list unread: none kept" "none" "$([ -e "$TMP/tools/good/compiled" ] || echo none)"
put10 rust/gate/src/q/tests.rs 'fn t2() {}\n'
is "tools refresh: no list: a test file counts" "built" "$(ran10)"

# 11. a refresh started from a process whose HOME is not the account's and whose PATH has no cargo (464 T105: 'env: cargo: No such
# file or directory', exit 127, build.log 2026-11-30T04:27:02Z) runs the account's ~/.cargo/bin/cargo, as karo-gate.sh resolves it;
# KARO_TOOLS_HOME stands in for the passwd home here, so no real cargo runs
H="$TMP/realhome"; mkdir -p "$H/.cargo/bin" "$TMP/nohome"; cp "$TMP/cargo" "$H/.cargo/bin/cargo"
fresh; rm -rf "$TMP/tools2"
log=$(HOME="$TMP/nohome" PATH=/usr/bin:/bin KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TMP/tools2" \
  bash "$C/scripts/hooks/lib/tool-source.sh" refresh "$R" "$(git -C "$R" rev-parse HEAD)" 2>&1)
has "a foreign HOME, no cargo on PATH: the account's cargo built it" "is the tools' build" "$log"
has "a foreign HOME: build.log names that cargo" "with cargo $H/.cargo/bin/cargo" "$log"
# the account's home is read from the passwd entry, never from HOME
# shellcheck source=/dev/null
got=$(unset KARO_TOOLS_HOME KARO_TOOLS_CARGO; HOME="$TMP/nohome" bash -c '. "$1"; tools_cargo; printf %s "$TOOLS_CARGO"' _ "$C/scripts/hooks/lib/tool-source.sh")
want=$(getent passwd "$UID" | cut -d: -f6)/.cargo/bin/cargo; [ -x "$want" ] || want=cargo
is "tools_cargo: the passwd home's cargo, else PATH's" "$want" "$got"
# a stand-in home and cargo never build the account's own tools (526 T40); a scratch tools directory takes both
seams() { KARO_TOOLS_HOME="$H" KARO_TOOLS_CARGO="$1" KARO_TOOLS_DIR="$2" bash -c '. "$1"; tools_cargo; printf "%s %s" "$TOOLS_REAL" "$TOOLS_CARGO"' _ "$C/scripts/hooks/lib/tool-source.sh"; }
own=$(getent passwd "$UID" | cut -d: -f6)
is "tools_cargo: the account's own tools take no test's home" "$own $want" "$(seams "" "$own/.cache/l7r-tools")"
is "tools_cargo: the account's own tools take no test's cargo" "$own $want" "$(seams "$TMP/cargo" "$own/.cache/l7r-tools")"
is "tools_cargo: a scratch tools directory takes both" "$H $TMP/cargo" "$(seams "$TMP/cargo" "$TMP/tools2")"


# 12. THE CORRECTNESS TIER STARTS THE REFRESH WHEN IT MOVES DEVELOP (464 T71): `tool-source.sh check <tree>` is tools_check from
# outside a gate call - with no develop nothing, with one the refresh of develop's tip started detached, the call back at once
T12="$TMP/tools12"; rm -rf "$T12"
KARO_TOOLS_DIR="$T12" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" check "$R"
is "check, no develop: no tools turned on" "no" "$([ -e "$T12/on" ] && echo yes || echo no)"
git -C "$R" update-ref refs/heads/develop HEAD
fresh
t0=$SECONDS
KARO_TOOLS_DIR="$T12" KARO_TOOLS_CARGO="$TMP/cargo" bash "$C/scripts/hooks/lib/tool-source.sh" check "$R"
is "check, develop there: back at once, the refresh detached" 1 "$(( SECONDS - t0 <= 3 ))"
for _ in $(seq 200); do [ -e "$T12/good/commit" ] && break; sleep 0.1; done
is "check, develop there: develop's tip is the tools' build" "$(git -C "$R" rev-parse refs/heads/develop)" "$(cat "$T12/good/commit" 2>/dev/null)"
is "check, staged: the tools are on for the coordinator's tree" "$R" "$(cat "$T12/on" 2>/dev/null)"
# the refresh names good/commit before it reads develop again and frees the lock: section 13's first check must find it free, or
# under load it leaves at the held lock and the first tip is never built (hooks-test red at lane-125's gate, 2026-12-03)
flock -w 30 "$T12/lock" true

# 13. A MOVE WHILE A REFRESH BUILDS IS NOT LOST (464 T71, lane-40 f70): the tier's `check` after a second move finds the lock held by
# the first tip's refresh (`flock -n`) and exits; the running refresh reads develop again when its build ends and builds the newer tip
printf '#!/usr/bin/env bash\nwhile [ ! -e "%s" ]; do sleep 0.05; done\nexec "%s" "$@"\n' "$TMP/go13" "$TMP/cargo" > "$TMP/cargo13"
chmod +x "$TMP/cargo13"; rm -f "$TMP/go13"
mkdir -p "$R/rust/gate/src"; echo 'fn f13() {}' > "$R/rust/gate/src/f13.rs"; git -C "$R" add -A; git -C "$R" commit -qm first13; git -C "$R" update-ref refs/heads/develop HEAD
first13=$(git -C "$R" rev-parse HEAD)
KARO_TOOLS_DIR="$T12" KARO_TOOLS_CARGO="$TMP/cargo13" bash "$C/scripts/hooks/lib/tool-source.sh" check "$R"
# wait for the first tip's refresh to be BUILDING, not for the lock alone: its "building" line is written under the lock before its
# cargo waits on go13, so the lock is held from that line to go13. A 5 s poll of the lock gave up under load (check-1040, 2026-12-05:
# the detached refresh had not taken the lock in 5 s, the second check's refresh took it first, and the first tip was never built)
for _ in $(seq 600); do grep -qF "building develop's ${first13:0:10}" "$T12/build.log" 2>/dev/null && break; sleep 0.1; done
git -C "$R" commit -q --allow-empty -m second13; git -C "$R" update-ref refs/heads/develop HEAD
second13=$(git -C "$R" rev-parse HEAD)
KARO_TOOLS_DIR="$T12" KARO_TOOLS_CARGO="$TMP/cargo13" bash "$C/scripts/hooks/lib/tool-source.sh" check "$R"
touch "$TMP/go13"
flock -w 30 "$T12/lock" true
has "a move during a refresh: the first tip's build held the lock" "building develop's ${first13:0:10}" "$(cat "$T12/build.log")"
is "a move during a refresh: the newer tip is the tools' build" "$second13" "$(cat "$T12/good/commit" 2>/dev/null)"

# 14. THE GUARD CRATE'S CASE SUITES TAKE A SLOT (470 T44): tests/hooks/guard-cases.sh (the house-style, source-block, repo-safety and
# shell-check suites) ran a bare `cargo test -p karo_guard --lib`, no slot taken - 12-15 runs of 30 s or more from 2026-12-01T12Z to
# 12-02T10Z, up to 175 s, 73.5 min together (470 T42). Now its cargo runs under the mark in a wide slot, and waits while every one is held
mkdir -p "$C/tests/hooks"; cp "$ROOT/tests/hooks/guard-cases.sh" "$C/tests/hooks/"
cases() { KARO_GUARD_TARGET="$TMP/ctarget" KARO_GUARD_CARGO="$TMP/cargo" "$C/tests/hooks/guard-cases.sh" some_cases 2> "$TMP/err"; }
fresh
cases
is "guard cases: their cargo under the mark, in a wide slot" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
is "guard cases: they hold the checks' directory's turn" "$TMP/ctarget/debug/.karo-turn" "$(last "$TURNS")"
has "guard cases: their start mark names its own step" '"step":"guard-cases","name":"karo_guard"' "$(lasthold "$SLOTS/holds.jsonl")"
fresh; hold small-0 slot-0 slot-1
( sleep 3; kill "$HELD_slot_0" ) &
cases
is "guard cases, every slot held: waited, the freed one taken" "mark=1 small-0:held slot-0:held slot-1:held" "$(last "$CALLS")"
release
fresh
KARO_BUILD_SLOT_HELD=1 cases
is "guard cases under a holder's mark: no slot of their own" "mark=1 small-0:free slot-0:free slot-1:free" "$(last "$CALLS")"
has "guard cases under a holder's mark: their line marked nested" "--src rust --nested guard-cases:" "$(last "$PHASES")"

# 14b. A SUITE'S WAIT IS TOLD (527 T07): a real cargo's wait, for a slot or for a token, is written with its end where hookrun.sh asks
# (KARO_SUITE_WAITS), so its watchdog leaves it out of the suite's bound; a stand-in's never is, nor a call that waited for nothing. The
# real one is the fake cargo standing at an account home's own `.cargo/bin/cargo`
W14="$TMP/waits14"; H14="$TMP/home14"; mkdir -p "$W14" "$H14/.cargo/bin" "$H14/.cache/karo-build-slots"; ln -s "$TMP/cargo" "$H14/.cargo/bin/cargo"
told() { cat "$W14"/* 2>/dev/null | sed -E 's/^[0-9]{16}/T/; s/\(pid [0-9]+\)/(pid N)/'; rm -f "$W14"/*; }
told14="T tree (pid N): cargo test -p karo_guard --lib some_cases
T"
fresh; KARO_SUITE_WAITS="$W14" KARO_TOOLS_HOME="$H14" cases
is "a suite's wait: none told where the build waited for nothing" "" "$(told)"
fresh; hold small-0 slot-0 slot-1; ( sleep 2; kill "$HELD_slot_0" ) &
KARO_SUITE_WAITS="$W14" cases
is "a suite's wait: a stand-in cargo's is not told" "" "$(told)"
release
fresh; hold small-0 slot-0 slot-1; ( sleep 2; kill "$HELD_slot_0" ) &
KARO_SUITE_WAITS="$W14" KARO_TOOLS_HOME="$H14" cases
is "a suite's wait: a real cargo's for a slot, its start, its build and its end" "$told14" "$(told)"
release
fresh; flock "$H14/.cache/karo-build-slots/token-0" sleep 2 & sleep 0.5
KARO_BUILD_TOKENS=1 KARO_SUITE_WAITS="$W14" KARO_TOOLS_HOME="$H14" cases
is "a suite's wait: a real cargo's for a compiler token" "$told14" "$(told)"

# 15. THE GUARD CASES' MARK IS CLOSED BY A PHASE LINE (470 T78): their start mark named step `guard-cases`, but the script exec'd
# cargo and no Phase line ever closed it - 24 of 1,271 marks 2026-12-02 19:00Z-23:15Z (470 T75's tally) - so `make holder-peaks`
# read no span for them, and no kill. Now cargo runs as a child; at its end the slot is let go and the line written, step
# `guard-cases`, name `karo_guard` (the mark's join key), its code cargo's, which the script exits with
fresh
cases; rc=$?
is "guard cases: exit 0 with their cargo's" 0 "$rc"
has "guard cases: their Phase line, src rust, step guard-cases" "measure event-log phase --root $C --src rust guard-cases:" "$(last "$PHASES")"
has "guard cases: the line's code and name, the mark's join key" ":0:karo_guard" "$(last "$PHASES")"
case $(last "$PHASES") in *--nested*) is "guard cases in their own slot: not nested" no yes ;; *) is "guard cases in their own slot: not nested" 1 1 ;; esac
printf '#!/usr/bin/env bash\n"%s" "$@"; exit 3\n' "$TMP/cargo" > "$TMP/cargo15"; chmod +x "$TMP/cargo15"
fresh
KARO_GUARD_TARGET="$TMP/ctarget" KARO_GUARD_CARGO="$TMP/cargo15" "$C/tests/hooks/guard-cases.sh" some_cases 2> "$TMP/err"; rc=$?
is "guard cases, a red cargo: its code the script's" 3 "$rc"
has "guard cases, a red cargo: its code on the line" ":3:karo_guard" "$(last "$PHASES")"

# 16. THE COORDINATOR'S OWN TOOL BUILD WAITS AHEAD (477 T358): a build in the registry's coordinator tree that finds every wide slot
# held holds the slot directory's `ahead` file while it waits, so no other taker (a check, another tree's tool build)
# takes the next wide slot freed - its 2026-12-10 13:22:35Z builder-brief waited 131 s while pre-warms took slot after slot. Every
# other tree's build, finding `ahead` held, waits until it has gone even with a wide slot free; the coordinator's lets it go once it
# holds a slot. Its world: a checkout M16, its coordinator tree R16 under .worktrees/, the registry naming R16 under `coordinator`
# Asserts COMPILER_PLACES_SHARED.coordinator_waits_ahead.
M16="$TMP/karo16"; R16="$M16/.worktrees/coordinator"; git init -q -b main "$M16"; echo v > "$M16/VERSION"; git -C "$M16" add -A
git -C "$M16" commit -qm v; echo .worktrees/ >> "$M16/.git/info/exclude"; git -C "$M16" worktree add -q -b coordinator "$R16"
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$R16" > "$M16/.git/builder-pool.json"
mkdir -p "$R16/scripts/gates" "$R16/scripts/hooks/lib" "$R16/rust/gate" "$R16/rust/guard"
cp "$ROOT/scripts/gates/karo-gate.sh" "$R16/scripts/gates/"; cp "$ROOT/scripts/hooks/karo-guard.sh" "$R16/scripts/hooks/"
cp "$ROOT/scripts/hooks/lib/"*.sh "$R16/scripts/hooks/lib/"
: > "$R16/rust/Cargo.toml"; : > "$R16/rust/Cargo.lock"; : > "$R16/rust/gate/lib.rs"; : > "$R16/rust/guard/lib.rs"
ahead_free() { flock -n "$SLOTS/ahead" true 2>/dev/null && echo free || echo held; }
# (a) slots free: the coordinator's build takes one at once, and holds no `ahead` after
fresh
KARO_GATE_TARGET="$TMP/target16" "$R16/scripts/gates/karo-gate.sh" x > /dev/null 2> "$TMP/err"
is "coordinator build, slots free: a wide slot taken" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
is "coordinator build, slots free: nothing left ahead" free "$(ahead_free)"
# (b) every wide slot held: it waits holding `ahead`, takes the first freed, then lets `ahead` go
fresh; rm -rf "$TMP/target16"; hold slot-0 slot-1
KARO_GATE_TARGET="$TMP/target16" "$R16/scripts/gates/karo-gate.sh" x > /dev/null 2> "$TMP/err" &
coord=$!
for _ in $(seq 100); do [ "$(ahead_free)" = held ] && break; sleep 0.05; done
is "coordinator build, every wide slot held: it waits ahead" held "$(ahead_free)"
kill "$HELD_slot_1"; wait "$coord"
is "coordinator build: the freed slot is its" "mark=1 small-0:free slot-0:held slot-1:held" "$(last "$CALLS")"
is "coordinator build: ahead let go once it held a slot" free "$(ahead_free)"
release
# (c) another tree's build finds `ahead` held: it takes no free wide slot until `ahead` has gone, and its wait is booked
fresh; hold ahead
( sleep 3; kill "$HELD_ahead" ) &
gate x > /dev/null
is "another tree's build behind a waiter ahead: built once it had gone" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
has "another tree's build behind a waiter ahead: its wait a slot-wait line" "slot-wait:" "$(last "$PHASES")"
release
# (d) the coordinator's guard build waits ahead too (its detached build, 136 s with a 79 s slot wait at 2026-12-10 13:29Z)
fresh; hold slot-0 slot-1
touch "$R16/rust/guard/lib.rs"
echo '{}' | KARO_GUARD_BUILD_SECS=1 KARO_GUARD_TARGET="$TMP/g16" KARO_GUARD_CARGO="$TMP/cargo" "$R16/scripts/hooks/karo-guard.sh" Stop > /dev/null 2>&1
for _ in $(seq 100); do [ "$(ahead_free)" = held ] && break; sleep 0.05; done
is "coordinator guard build, every wide slot held: it waits ahead" held "$(ahead_free)"
release
flock -w 20 "$TMP/g16/guard.lock" true
is "coordinator guard build: ahead let go once it held a slot" free "$(ahead_free)"
# (e) A LOOK IS NO WAITER (483 T26): a look at `ahead` locks it for an instant, a lock a child forked in that instant keeps until its
# exec; the look's lock is shared, which another look passes, so a build that finds only a look's lock on `ahead` takes a free wide
# slot at once (an exclusive look so kept read as a waiter: 2 of 20 red under load in rustc's slot test, lane-412)
fresh; rm -f "$TMP/looked"
bash -c 'exec 9<> "$1" && flock -s 9 && : > "$2" && exec sleep 60' _ "$SLOTS/ahead" "$TMP/looked" &
look=$!
for _ in $(seq 100); do [ -e "$TMP/looked" ] && break; sleep 0.05; done
( sleep 3; kill "$look" ) &
gate x > /dev/null
is "another tree's build beside a look at ahead: a wide slot taken" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
is "another tree's build beside a look at ahead: no wait" none "$(case $(last "$PHASES") in *slot-wait:*) echo waited ;; *) echo none ;; esac)"
release

# 18. THE ROOM SLOTS TAKE A TOOL BUILD (489 T74): a tool build took the counted wide slots alone, so it waited with the room slot free.
#     The room slots past the count (`slot-2` on; `KARO_BUILD_SLOTS_ROOM`, 14, or 2 at `places`) are its own too, after the counted ones, its
#     start mark naming the place (`room`, `room-2`) as slot.rs's does; none at `0`; and a build behind one waiting ahead takes one
# Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
marked() { lasthold "$SLOTS/holds.jsonl" | sed 's/.*"slot":"\([^"]*\)".*/\1/'; }
roomy() { KARO_BUILD_SLOTS_ROOM=${1-} KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null; }
fresh; roomy
is "room: a counted slot free is taken first" "mark=1 wide" "$(last "$CALLS" | cut -d' ' -f1) $(marked)"
fresh; hold slot-0 slot-1; roomy
is "room: both counted slots held, the room slot taken" "mark=1 room" "$(last "$CALLS" | cut -d' ' -f1) $(marked)"
release; fresh; hold slot-0 slot-1 slot-2; roomy many
is "room: the fourth place taken, a setting no number its default" "mark=1 room-2" "$(last "$CALLS" | cut -d' ' -f1) $(marked)"
has "room: the fourth place signed" "tree (pid " "$(cat "$SLOTS/slot-3" 2>/dev/null)"
fresh; roomy 1
is "room: at 1 there is no fourth place" "mark=" "$(last "$CALLS" | cut -d' ' -f1)"
release; fresh; hold ahead; roomy
is "room: behind a build waiting ahead, a room slot and no counted one" "mark=1 room" "$(last "$CALLS" | cut -d' ' -f1) $(marked)"
release

# 17. THE TOOL BUILDS JOIN THE TOKEN POOL (477 T707; `slot/pool.rs`, 477 T700): no slot has a fixed -j since the pool, so the tool
#     build - which builds the karo-rust that holds the pool's broker - joins it through a jobserver kept in the shell: its first token
#     (token-2, past the 2 reserved) held, a fifo named by CARGO_MAKEFLAGS, a broker that offers a further token while cargo reads and
#     frees it when cargo gives it back; every token freed and the fifo gone at the drop, the tool it then runs given the caller's own
#     variables back; past the ceiling with no slot it joins still; under a holder's mark the holder's own; `KARO_BUILD_TOKENS=0` is
#     cargo's own -j; and where every token it may take is held it waits for one, booked as a slot-wait
# Asserts COMPILER_PLACES_SHARED.one_pool.
jobs_of() { grep "^$1=" "$JOBSLOG" | tail -n 1; }
fresh; rm -f "$JOBSLOG"
gate x > /dev/null
is "tokens: no fixed -j on the build" "cargo-jobs=unset" "$(jobs_of cargo-jobs)"
has "tokens: the build joins a jobserver fifo beside the slots" "cargo-flags=-j --jobserver-auth=fifo:$SLOTS/jobserver-" "$(jobs_of cargo-flags)"
is "tokens: its first token past the reserve, the reserve left" "token-0=free token-2=held" "$(jobs_of token-0) $(jobs_of token-2)"
is "tokens: the tool it runs gets no -j and no jobserver" "tool-jobs=unset tool-flags=unset" "$(jobs_of tool-jobs) $(jobs_of tool-flags)"
is "tokens: no fifo left behind" "" "$(ls "$SLOTS" | grep jobserver)"
held_tokens() { local i s=; for i in 0 1 2 3 4 5 6 7; do flock -n "$SLOTS/token-$i" true 2>/dev/null || s+=" token-$i"; done; printf %s "${s# }"; }
is "tokens: every token freed once it ended" "" "$(held_tokens)"
fresh
PROBE_GROW=1 gate x > /dev/null
is "tokens: the broker offers a further token while cargo reads" "grown=token-3:held" "$(jobs_of grown)"
is "tokens: and frees it when cargo gives it back" "" "$(held_tokens)"
fresh
CARGO_BUILD_JOBS=7 MAKEFLAGS=-k gate x > /dev/null
is "tokens: the caller's own -j is not the build's" "cargo-jobs=unset" "$(jobs_of cargo-jobs)"
is "tokens: the caller's own -j given back to the tool" "tool-jobs=7" "$(jobs_of tool-jobs)"
fresh
# (at `places`, where nothing is lent: else a broker offers token-0 too, section 22)
KARO_BUILD_POLICY=places KARO_BUILD_TOKENS=4 KARO_BUILD_TOKENS_RESERVED=9 gate x > /dev/null
is "tokens: a reserve past the count leaves one token" "token-0=free token-2=free" "$(jobs_of token-0) $(jobs_of token-2)"
fresh; hold small-0 slot-0 slot-1
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
has "tokens: past the ceiling, no slot, still joined" "cargo-flags=-j --jobserver-auth=fifo:" "$(jobs_of cargo-flags)"
release
fresh
KARO_BUILD_SLOT_HELD=1 CARGO_BUILD_JOBS=5 CARGO_MAKEFLAGS=theirs gate x > /dev/null
is "tokens: under a holder's mark, the holder's own" "cargo-jobs=5 cargo-flags=theirs" "$(jobs_of cargo-jobs) $(jobs_of cargo-flags)"
fresh
KARO_BUILD_TOKENS=0 gate x > /dev/null
is "tokens: 0 is cargo's own" "cargo-jobs=unset cargo-flags=unset" "$(jobs_of cargo-jobs) $(jobs_of cargo-flags)"
fresh; hold token-2 token-3 token-4 token-5 token-6 token-7
( gate x > /dev/null; echo done > "$TMP/tok-ended" ) & tokw=$!
# until it says it waits: a second was not enough on a loaded machine, and a token freed before its first look books no wait
for _ in $(seq 400); do [ -e "$SLOTS/token-want" ] && ! flock -n "$SLOTS/token-want" true 2>/dev/null && break; sleep 0.05; done
is "tokens: every token it may take held, it waits" "" "$(cat "$TMP/tok-ended" 2>/dev/null)"
kill "$HELD_token_5"; wait "$tokw"
is "tokens: built once a token freed" done "$(cat "$TMP/tok-ended" 2>/dev/null)"
has "tokens: the wait booked as a slot-wait" "slot-wait:" "$(last "$PHASES")"
release
# 20. THE MEMORY LIMIT LOWERED (489 T76; `mem_limit.rs`): at 8 GiB one wide slot and 4 tokens, the container's own limit or the
#     sampler's fresh `mem-limit` (the shared slice's); a stale one, the full limit and a count set by hand leave two and eight
# Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
is_ceiling() { is "$1" "$2" "$(last "$CALLS" | cut -d' ' -f1)"; }
fresh; hold slot-0; limit 8
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "limit 8: one wide slot, held: none taken" "mark="
fresh
KARO_BUILD_SLOTS_ROOM=2 KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "limit 8: the room slots are shut with the second (489 T74's)" "mark="
limit 10; fresh; hold slot-1
KARO_BUILD_SLOTS_ROOM=2 KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "limit 10: both wide slots held: a room slot taken" "mark=1"
# (slot-1 let go: with both held it waited out a holder's 60 s and took slot-0, which the lowered count leaves open too, S1975)
limit 8; release; fresh; hold slot-0
KARO_BUILD_SLOTS=2 KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "limit 8: a count set by hand stands" "mark=1"
release; hold token-2 token-3
# the token is freed once the build is seen waiting for one (`token-want` held), or after 10 s of no wait
fresh; ( for _ in $(seq 200); do flock -n "$SLOTS/token-want" true 2>/dev/null || break; sleep 0.05; done; kill "$HELD_token_3" ) &
gate x > /dev/null
is "limit 8: four tokens, its own two held: it waited" 1 "$(last "$PHASES" | grep -c slot-wait:)"
release; limit 10
echo $((8 << 30)) > "$SLOTS/mem-limit"
fresh; hold slot-0
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "the sampler's limit 8, the container's own 10: none taken" "mark="
touch -d '-5 minutes' "$SLOTS/mem-limit"; fresh
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "a stale sampler's limit: the second slot taken" "mark=1"
release; rm -f "$SLOTS/mem-limit" "$TMP/cgroup/memory.max"; fresh; hold slot-0
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is_ceiling "no limit read: the second slot taken" "mark=1"
release; limit 10
# a launcher killed mid-build leaves no broker holding tokens: the broker ends once its launcher is gone
rm -f "$TMP/broker"
bash -c '. "$1/scripts/hooks/lib/build-slot.sh"; build_slot_take "killed launcher" 900 x x measure; echo "$BUILD_SLOT_BROKER" > "$2"; exec sleep 60' _ "$C" "$TMP/broker" &
launcher=$!
for _ in $(seq 100); do [ -s "$TMP/broker" ] && break; sleep 0.05; done
broker=$(cat "$TMP/broker")
is "tokens: the launcher's broker runs" yes "$([ -n "$broker" ] && [ -d "/proc/$broker" ] && echo yes)"
[ "$launcher" -gt 1 ] && kill -9 "$launcher"; wait "$launcher" 2>/dev/null
for _ in $(seq 100); do [ -d "/proc/$broker" ] || break; sleep 0.05; done
is "tokens: the launcher killed, its broker ends" gone "$([ -d "/proc/$broker" ] && echo alive || echo gone)"
is "tokens: and no token stays held" "" "$(held_tokens)"
has "tokens: a killed launcher's fifo is left" "jobserver-$launcher-" "$(ls "$SLOTS")"
fresh; gate x > /dev/null
is "tokens: the next build sweeps a gone maker's fifos" "" "$(ls "$SLOTS" | grep jobserver)"
# THE BROKER NEVER BLOCKS (497 T12): cargo takes the byte between the broker's look at the fifo and its read of it, then is killed, the
# byte lost. The `read` here stands for bash's own at that instant: the look passed, the byte is taken, and the read that follows waits
# for another, whatever its timeout (bash 5.3, shown by a preloaded pselect). Red before: the launcher never came back from its drop.
cat > "$TMP/stolen.sh" <<'EOF'
read() {
  local a fd= look=; for a in "$@"; do [ -n "$look" ] && fd=$a look=; [ "$a" = -u ] && look=1; done
  if [ -n "${BUILD_SLOT_T:-}" ] && [ "$fd" = "${efd:-none}" ] && builtin read -r -t 0 -u "$fd" _; then
    builtin read -r -N 1 -u "$fd" _; echo stolen >> "$BUILD_SLOT_T"
    case " $* " in *" -t 0 "*) return 0 ;; *) builtin read -r -N 1 -u "$fd" _; return ;; esac
  fi
  builtin read "$@"
}
. "$1/scripts/hooks/lib/build-slot.sh"
build_slot_take "its cargo killed" 900 x x measure
for _ in $(seq 100); do [ -s "$BUILD_SLOT_T" ] && break; sleep 0.05; done
build_slot_drop; echo dropped
EOF
rm -f "$TMP/stolen"
is "tokens: a byte lost to a killed cargo leaves no launcher waiting" dropped "$(BUILD_SLOT_T="$TMP/stolen" timeout 10 bash "$TMP/stolen.sh" "$C" 2>/dev/null)"
is "tokens: the byte was taken under the broker" stolen "$(head -n 1 "$TMP/stolen" 2>/dev/null)"
for _ in $(seq 100); do [ -z "$(held_tokens)" ] && break; sleep 0.05; done
is "tokens: and every token freed" "" "$(held_tokens)"
# A TOKEN NOBODY BUILDS ON IS TAKEN BACK (497 T12, `_build_slot_orphans`): its holder's directory deleted and no compiler under it, the
# build waiting for it ends the holder at its second look; a holder whose directory stands is left to hold it
orphan() { mkdir -p "$TMP/gone"; ( cd "$TMP/gone" && exec bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$SLOTS/token-2" ) & orphan=$!
  for _ in $(seq 100); do flock -n "$SLOTS/token-2" true 2>/dev/null || break; sleep 0.05; done; }
fresh; orphan; rmdir "$TMP/gone"; hold token-3
out=$(KARO_BUILD_TOKENS=4 KARO_BUILD_SLOT_NOTICE=200000 timeout 50 "$C/scripts/gates/karo-gate.sh" x 2>&1 > /dev/null; echo "exit $?")
has "orphans: the waiter took the token and built" "exit 0" "$out"
has "orphans: and said whose it was" "a compiler token taken back: pid $orphan ended" "$out"
is "orphans: the holder whose directory stands is left" alive "$(kill -0 "$HELD_token_3" 2>/dev/null && echo alive)"
release; kill "$orphan" 2>/dev/null
# a compile in a deleted directory is left whole: the launcher, its cargo, and the linker two below it that inherited the token with no
# compiler under itself
mkdir -p "$TMP/gone"
mkdir -p "$TMP/comp"; cp "$(command -v bash)" "$TMP/comp/cargo"; rm -f "$TMP/linker"
( cd "$TMP/gone" && exec bash -c 'exec 9> "$1" && flock 9 && "$2" -c "bash -c \"echo \\\$\\\$ > $3; sleep 60; :\"; :"; :' _ "$SLOTS/token-2" "$TMP/comp/cargo" "$TMP/linker" ) & orphan=$!
for _ in $(seq 100); do [ -s "$TMP/linker" ] && break; sleep 0.05; done; rmdir "$TMP/gone"
linker=$(cat "$TMP/linker" 2>/dev/null)
looked=$(. "$C/scripts/hooks/lib/build-slot.sh"; _build_slot_orphans "$SLOTS"; echo "${_BUILD_SLOT_ORPHANS[*]}")
is "orphans: a linker under a live compile runs" yes "$([ -n "$linker" ] && [ -d "/proc/$linker" ] && echo yes)"
is "orphans: a compile whose directory is gone is none, nor its linker" "" "$looked"
pkill -P "${linker:-0}" 2>/dev/null; [ "${linker:-0}" -gt 1 ] && kill "$linker" 2>/dev/null; kill "$orphan" 2>/dev/null; wait "$orphan" 2>/dev/null

# 22. NO PLACES, AND IDLE TOKENS LENT (494 T22; `slot/pool.rs`, `slot/policy.rs`): a tool build waits for no place, only for its first token;
#     it grows by the lane's and the critical path's tokens while nobody entitled to them waits; a short build's first goes before a
#     long one's; and `policy` beside the slots, holding `places`, brings back the four places
# Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
NONE=1.5  # PROCESS: GUESS - what a case that wants no token waits: three of the broker's looks; one offered came within 0.7 s (S1975)
lent() { env -u KARO_BUILD_SLOTS_ROOM -u KARO_BUILD_TOKENS_EXPRESS "$@"; }
fresh; hold slot-0 slot-1 slot-2 slot-3
KARO_BUILD_SLOT_CEILING=0 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "no places: a fifth wide build waits for none" "mark=1" "$(last "$CALLS" | cut -d' ' -f1)"
release; fresh; : > "$JOBSLOG"; hold token-5 token-6 token-7
PROBE_GROW=1 PROBE_TOKEN=2 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "lent: with the common tokens held a build grows by the lane's" "grown=token-2:held" "$(jobs_of grown)"
# 499 T87: catches the fake cargo looking at a token by its lock while the broker chooses one, the flake of the case above
is "lent: a build that grows has looked at no token before" "" "$(jobs_of token-0)$(jobs_of token-2)"
release; fresh; : > "$JOBSLOG"; hold token-2 token-3 token-5 token-6 token-7
PROBE_GROW=1 PROBE_WAIT=$NONE PROBE_TOKEN=1 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
# 511 T14: catches an ordinary build borrowing a token of the critical path's, a critical one kept off them, and a back-out's word unread
is "kept back: an ordinary build never grows by the critical path's" "" "$(jobs_of grown)"
fresh; : > "$JOBSLOG"
KARO_BUILD_POLICY=one PROBE_GROW=1 PROBE_TOKEN=1 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "kept back: at the word one it grows by the second" "grown=token-1:held" "$(jobs_of grown)"
fresh; : > "$JOBSLOG"
KARO_BUILD_POLICY=all PROBE_GROW=1 PROBE_TOKEN=0 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "kept back: at the word all by the first" "grown=token-0:held" "$(jobs_of grown)"
release; fresh; : > "$JOBSLOG"; hold token-2 token-3 token-4 token-5 token-6 token-7
KARO_BUILD_CRITICAL=1 PROBE_GROW=1 PROBE_WAIT=$NONE PROBE_TOKEN=1 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
# S1716: catches a critical build that grows onto the place the next one starts on
is "kept back: a critical build grows by neither, every other held" "" "$(jobs_of grown)"
release; fresh; hold token-2 token-3 token-5 token-6 token-7
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-critical" & wanting=$!
for _ in $(seq 100); do flock -n "$SLOTS/token-want-critical" true 2>/dev/null || break; sleep 0.05; done
fresh; : > "$JOBSLOG"
KARO_BUILD_POLICY=all PROBE_GROW=1 PROBE_WAIT=$NONE PROBE_TOKEN=0 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "lent: none while a critical build waits for its first" "" "$(jobs_of grown)"
release
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-lane" & wanting=$!
for _ in $(seq 100); do flock -n "$SLOTS/token-want-lane" true 2>/dev/null || break; sleep 0.05; done
fresh; rm -f "$TMP/short-ended"
( lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1; echo done > "$TMP/short-ended" ) & longw=$!
sleep 1
is "short first: a long build takes no first token while a short one waits" "" "$(cat "$TMP/short-ended" 2>/dev/null)"
kill "$wanting"; wait "$longw"
is "short first: and goes on once none does" done "$(cat "$TMP/short-ended" 2>/dev/null)"
release
# A CRITICAL BUILD'S FIRST BEFORE A SHORT ONE'S (501 T37): catches a short build's first token taken while a critical build waits for its
# own, the common and the lane's tokens free (no memory figure, so no ninth)
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-critical" & wanting=$!
for _ in $(seq 100); do flock -n "$SLOTS/token-want-critical" true 2>/dev/null || break; sleep 0.05; done
fresh; rm -f "$TMP/short-ended" "$SLOTS/mem-used"
( KARO_TOOL_BUILD_SLOT=small lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1; echo done > "$TMP/short-ended" ) & longw=$!
sleep 1
is "critical first: a short build takes no first token while a critical one waits" "" "$(cat "$TMP/short-ended" 2>/dev/null)"
kill "$wanting"; wait "$longw"
is "critical first: and goes on once none does" done "$(cat "$TMP/short-ended" 2>/dev/null)"
release
# A CRITICAL BUILD GROWS FIRST (497 T91): short of a token it holds `token-want-more`, no other build growing meanwhile; the first one
# freed is its own. Catches develop's refresh left on its first token while builders' builds took each one freed
fresh; : > "$JOBSLOG"; hold token-1 token-2 token-3 token-4 token-5 token-6 token-7
( KARO_BUILD_CRITICAL=1 PROBE_GROW=1 PROBE_TOKEN=5 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1 ) & critw=$!
more() { [ ! -e "$SLOTS/token-want-more" ] || flock -n "$SLOTS/token-want-more" true 2>/dev/null && echo free || echo held; }
for _ in $(seq 60); do [ "$(more)" = held ] && break; sleep 0.05; done
is "critical grows first: short of a token, it says so" held "$(more)"
kill "$HELD_token_5"; wait "$critw"
is "critical grows first: the token freed is its own" "grown=token-5:held" "$(jobs_of grown)"
is "critical grows first: and says so no more once it ended" free "$(more)"
release
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-more" & wanting=$!
for _ in $(seq 100); do [ "$(more)" = held ] && break; sleep 0.05; done
fresh; : > "$JOBSLOG"
PROBE_GROW=1 PROBE_WAIT=$NONE PROBE_TOKEN=2 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "critical grows first: an ordinary build starts, and does not grow" "mark=1 " "$(last "$CALLS" | cut -d' ' -f1) $(jobs_of grown)"
# A BUILDER'S GATE BUILD GOES FIRST (499 T57, a trial): a builder tree's karo-gate build waiting for its first token marks
# `token-want-gate`, which a long build's first gives way to; short of a further token it holds `token-want-gate-more`, which no other
# build but a critical one grows past; `off` in `gate-first` backs it out. Catches the builder's build sharing the pool evenly
B="$TMP/.worktrees/b1"; mkdir -p "$TMP/.worktrees"; rm -rf "$B"; cp -r "$C" "$B"
mark_of() { [ ! -e "$SLOTS/$1" ] || flock -n "$SLOTS/$1" true 2>/dev/null && echo free || echo held; }
release; fresh; : > "$JOBSLOG"; hold token-2 token-3 token-4 token-5 token-6 token-7
( lent "$B/scripts/gates/karo-gate.sh" x > /dev/null 2>&1 ) & gatew=$!
for _ in $(seq 60); do [ "$(mark_of token-want-gate)" = held ] && break; sleep 0.05; done
is "gate first: a builder's gate build waiting for its first says so" held "$(mark_of token-want-gate)"
kill "$HELD_token_7"; wait "$gatew"
is "gate first: and says so no more once it ended" free "$(mark_of token-want-gate)"
release; fresh; : > "$JOBSLOG"; hold token-0 token-1 token-2 token-3 token-5 token-6 token-7
( PROBE_GROW=1 PROBE_TOKEN=5 lent "$B/scripts/gates/karo-gate.sh" x > /dev/null 2>&1 ) & gatew=$!
for _ in $(seq 60); do [ "$(mark_of token-want-gate-more)" = held ] && break; sleep 0.05; done
is "gate first: short of a token, a builder's gate build says so" held "$(mark_of token-want-gate-more)"
kill "$HELD_token_5"; wait "$gatew"
is "gate first: the token freed is its own" "grown=token-5:held" "$(jobs_of grown)"
is "gate first: and it says so no more once it ended" free "$(mark_of token-want-gate-more)"
release; echo off > "$SLOTS/gate-first"; fresh; : > "$JOBSLOG"; hold token-0 token-1 token-2 token-3 token-5 token-6 token-7
( PROBE_GROW=1 PROBE_TOKEN=5 lent "$B/scripts/gates/karo-gate.sh" x > /dev/null 2>&1 ) & gatew=$!
sleep 1
is "gate first, off: a builder's gate build marks nothing" free "$(mark_of token-want-gate-more)"
kill "$HELD_token_5"; wait "$gatew"; rm -f "$SLOTS/gate-first"
release
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-gate-more" & wanting=$!
for _ in $(seq 100); do [ "$(mark_of token-want-gate-more)" = held ] && break; sleep 0.05; done
fresh; : > "$JOBSLOG"
PROBE_GROW=1 PROBE_WAIT=$NONE PROBE_TOKEN=2 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "gate first: an ordinary build starts, and does not grow" "mark=1 " "$(last "$CALLS" | cut -d' ' -f1) $(jobs_of grown)"
fresh; : > "$JOBSLOG"
PROBE_GROW=1 PROBE_TOKEN=5 lent "$B/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "gate first: another builder's gate build grows" "grown=token-5:held" "$(jobs_of grown)"
release
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-gate" & wanting=$!
for _ in $(seq 100); do [ "$(mark_of token-want-gate)" = held ] && break; sleep 0.05; done
fresh; rm -f "$TMP/long-ended"
( lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1; echo done > "$TMP/long-ended" ) & longw=$!
sleep 1
is "gate first: a long build takes no first token while a builder's gate build waits" "" "$(cat "$TMP/long-ended" 2>/dev/null)"
kill "$wanting"; wait "$longw"
is "gate first: and goes on once none does" done "$(cat "$TMP/long-ended" 2>/dev/null)"
release
# ONE IDLE PLACE IS LENT AS A FIRST (`slot/pool.rs`' `borrowed`): a long build that waits starts on token-1 once it stood idle for
# `lend-idle` seconds. Catches one lent with none left below it, near the memory line, past a critical build or at `off`, one that
# critical builds are kept waiting by, and one held on beside a common place that stands free
started() { grep '"ev":"Token"' "$SLOTS/holds.jsonl" 2>/dev/null | tail -n 1 | sed 's/.*"token":"//; s/".*//'; }
# lends <label> <wanted token> [VAR=value]...: the token a long build has started on - waited for up to 30 s where one is wanted, since a loaded
# machine takes over a second to start it, else looked for a second - or none; then its places let go
lends() {
  local label=$1 wanted=$2; shift 2
  fresh; rm -f "$SLOTS/holds.jsonl"; hold token-2 token-3 token-4 token-5 token-6 token-7
  ( lent "$@" "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1 ) & longw=$!
  for _ in $(seq "$([ -n "$wanted" ] && echo 600 || echo 20)"); do [ -n "$(started)" ] && break; sleep 0.05; done
  is "one place lent: $label" "$wanted" "$(started)"
  kill "$HELD_token_7"; wait "$longw"
}
echo 0 > "$SLOTS/lend-idle"; echo $((1 << 30)) > "$SLOTS/mem-used"
lends "a long build that waits starts on the idle one" token-1 env; release
lends "none before it stood idle for the knob's time" "" env KARO_BUILD_LEND_IDLE=60; release
lends "none at the word off" "" env KARO_BUILD_LEND_IDLE=off; release
lends "a short build is lent none" "" env KARO_TOOL_BUILD_SLOT=small KARO_BUILD_POLICY=eight; release
hold token-0; lends "none with the other held" "" env; release
bash -c 'exec 9> "$1" && flock -s 9 && exec sleep 60' _ "$SLOTS/token-want-more" & wanting=$!
for _ in $(seq 100); do [ "$(mark_of token-want-more)" = held ] && break; sleep 0.05; done
lends "none while a critical build is short of one" "" env; release
echo $((9 << 30)) > "$SLOTS/mem-used"
lends "none with memory near its line" "" env; release
echo $((1 << 30)) > "$SLOTS/mem-used"
hold token-1; fresh; rm -f "$SLOTS/holds.jsonl"; hold token-2 token-3 token-4 token-5 token-6 token-7
KARO_BUILD_CRITICAL=1 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "one place lent: a critical build starts at once on the other" token-0 "$(started)"
release
# (the broker alone, its launcher a sleep: the lent token open here as the launcher holds it, a common one free)
sleep 60 & parent=$!
mkfifo "$SLOTS/lend.fifo" "$SLOTS/lend.fifo.tick"
back=$( . "$C/scripts/hooks/lib/build-slot.sh"; exec {BUILD_SLOT_TOKEN}<> "$SLOTS/token-1"; flock "$BUILD_SLOT_TOKEN"
  _build_slot_broker "$SLOTS" "$SLOTS/lend.fifo" 4 8 "$parent" 2 4 "" lent < /dev/null > /dev/null 2>&1 & broker=$!
  for _ in $(seq 100); do [ "$(mark_of token-1)" = free ] && break; sleep 0.05; done
  echo "$(mark_of token-1) $(mark_of token-4)"; rm -f "$SLOTS/lend.fifo" "$SLOTS/lend.fifo.tick"; wait "$broker" )
is "one place lent: it comes back once a common one is free, kept in its stead" "free held" "$back"
# S1716: the same with an ordinary build waiting, which keeps the lent one where it is until a critical build stands on the other;
# catches a borrower that keeps the last critical place beside a critical build
regains() { ( . "$C/scripts/hooks/lib/build-slot.sh"; _build_slot_regained "$SLOTS" 2 4 8 && echo "$_BUILD_SLOT_TOKEN_NAME" || echo none ); }
is "one place lent: no common one is taken past a waiter with place 0 free" none "$(regains)"
hold token-0
is "one place lent: one is, a critical build on place 0" token-4 "$(regains)"
hold token-want-critical
is "one place lent: none past a critical build that waits for its first" none "$(regains)"; release
rm -f "$SLOTS/lend-idle" "$SLOTS/mem-used" "$SLOTS/lend.fifo.lent"
release
# ANY TOOL BUILD OF A PRIORITIZED TREE GOES FIRST TOO (511 T22, `slot/first.rs`): develop's `karo-rust first` answers for the tree, by the
# tree alone. Catches a prioritized builder's tool build waiting behind the others
ASK="$TMP/ask"; mkdir -p "$ASK/good"
printf '#!/bin/sh\necho "$1 $KARO_GATE_TREE" >> "%s/asked"\n[ "$1" = first ]\n' "$ASK" > "$ASK/good/karo-rust"; chmod +x "$ASK/good/karo-rust"
goes_first() { ( . "$C/scripts/hooks/lib/build-slot.sh"; KARO_TOOLS_DIR=$ASK build_slot_critical_of "$1"; _build_slot_gate "$SLOTS" "$1" "$2" tool-build && echo first || echo no ); }
is "first: a prioritized tree's guard build goes first" first "$(goes_first "$C" karo-guard)"
is "first: it is asked of the tree" "first $C" "$(grep first "$ASK/asked")"
echo off > "$SLOTS/gate-first"
is "first: backed out with the gate build's" no "$(goes_first "$C" karo-guard)"; rm -f "$SLOTS/gate-first"
printf '#!/bin/sh\nexit 1\n' > "$ASK/good/karo-rust"
is "first: a tree of no prioritized task's guard build does not" no "$(goes_first "$C" karo-guard)"
release; fresh; hold token-4 token-5 token-6 token-7
out=$(KARO_BUILD_SLOT_NOTICE=100000 timeout 2 env -u KARO_BUILD_TOKENS_EXPRESS "$C/scripts/gates/karo-gate.sh" x 2>&1 > /dev/null)
has "tokens: a waiter's line says which tokens it means" "all 4 of the 8 that it may start on held (477 T707): tree (pid " "$out"
release; echo places > "$SLOTS/policy"; fresh; hold slot-0 slot-1 slot-2 slot-3
KARO_BUILD_SLOT_CEILING=0 lent "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1
is "policy places: the four places held, none taken" "mark=" "$(last "$CALLS" | cut -d' ' -f1)"
release; rm -f "$SLOTS/policy"

# 18. THE CEILING ONLY PAST A HUNG HOLDER (477 T628, `_build_slot_live`): past the ceiling the build waits while a slot's signer is
#     a live compile (a cargo in its tree), and runs without one once that compile is gone, its slot still held
mkdir -p "$TMP/live"; printf '#!/bin/sh\nread x\n' > "$TMP/live/cargo"; chmod +x "$TMP/live/cargo"; mkfifo "$TMP/live/fifo"
"$TMP/live/cargo" <> "$TMP/live/fifo" & livepid=$!
# a slot let go keeps its last signer's words: one compiling elsewhere is no holder, so a build kept from the free slots by one waiting
# ahead runs without a slot past the ceiling (S1680)
fresh; rm -f "$TMP/live/freed"; hold ahead small-0
for f in slot-0 slot-1; do echo "other (pid $livepid, make builder-checks): cargo test" > "$SLOTS/$f"; done
( KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null; echo done > "$TMP/live/freed" ) & waiter=$!
for _ in $(seq 200); do [ -e "$TMP/live/freed" ] && break; sleep 0.05; done
is "ceiling, a free slot's old signer compiling elsewhere: not waited on" done "$(cat "$TMP/live/freed" 2>/dev/null)"
[ -e "$TMP/live/freed" ] || kill "$waiter"
is "ceiling, a free slot's old signer: built without the mark" "mark=" "$(last "$CALLS" | cut -d' ' -f1)"
release
"$TMP/live/cargo" <> "$TMP/live/fifo" & livepid=$!
fresh; hold small-0 slot-0 slot-1
for f in slot-0 slot-1; do echo "other (pid $livepid, make builder-checks): cargo test" > "$SLOTS/$f"; done
( KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null; echo done > "$TMP/live/ended" ) & waiter=$!
sleep 1
is "ceiling, a live holder: still waiting" "" "$(cat "$TMP/live/ended" 2>/dev/null)"
kill "$livepid"; wait "$livepid" 2>/dev/null
wait "$waiter"
is "ceiling, the holder's compile gone: built without the mark" "mark= small-0:held slot-0:held slot-1:held" "$(last "$CALLS")"
has "ceiling, the holder's compile gone: said on stderr" "runs without one" "$(cat "$TMP/err")"
release

# 19. THE CRITICAL PATH'S TOOL BUILDS TAKE THE CRITICAL SLOT (477 T706; check-2996 waited 300+ s on 2026-12-17 for slot-0 and slot-1,
#     held by a builder's pre-warm and tool build): a tool build under `KARO_BUILD_CRITICAL` (the correctness tier's makes) takes
#     `critical-0` where the counted wide slots are held, at the critical -j; where that is held too it waits holding `critical-wait`,
#     which a run keeping its place between builds reads; a build not marked never takes it; and a waiter's line names each holder and its class
# Asserts COMPILER_PLACES_SHARED.critical_first.
crit_free() { flock -s -n "$SLOTS/critical-wait" true 2>/dev/null && echo free || echo held; }
fresh; rm -f "$JOBSLOG"; : > "$SLOTS/critical-0"; hold slot-0 slot-1
KARO_BUILD_CRITICAL=1 gate x > /dev/null
has "critical: built in critical-0 with every wide slot held" "\"slot\":\"critical\"" "$(lasthold "$SLOTS/holds.jsonl")"
has "critical: critical-0 signed by the build" "tree (pid " "$(cat "$SLOTS/critical-0")"
is "critical: no wait" none "$(case $(last "$PHASES") in *slot-wait:*) echo waited ;; *) echo none ;; esac)"
is "critical: on the reserved token-0, no fixed -j" "token-0=held cargo-jobs=unset" "$(jobs_of token-0) $(jobs_of cargo-jobs)"
release
fresh; hold slot-0 slot-1 critical-0
( KARO_BUILD_CRITICAL=1 gate x > /dev/null; echo done > "$TMP/crit-ended" ) & critw=$!
for _ in $(seq 200); do [ "$(crit_free)" = held ] && break; sleep 0.05; done
is "critical, every slot held: it waits holding critical-wait" held "$(crit_free)"
kill "$HELD_slot_1"; wait "$critw"
is "critical: built once a slot freed" done "$(cat "$TMP/crit-ended" 2>/dev/null)"
is "critical: critical-wait let go once it held a slot" free "$(crit_free)"
release
fresh; : > "$SLOTS/critical-0"; hold slot-0 slot-1
echo "b3 (pid 999991): cargo test --no-run" > "$SLOTS/slot-0"
echo "b3 (pid 999992): cargo build --profile tool -p karo_gate" > "$SLOTS/slot-1"
KARO_BUILD_SLOT_CEILING=0 gate x > /dev/null
is "not marked: critical-0 never taken" "" "$(cat "$SLOTS/critical-0")"
has "a waiter's line names each holder's class" "held by: [check] b3 (pid 999991): cargo test --no-run; [tool build] b3 (pid 999992): cargo build --profile tool -p karo_gate" "$(cat "$TMP/err")"
release

# 21. THE EXPRESS LANE'S TOOL BUILDS (489 T47): told by cargo's own list of a binary's sources (`<binary>.d`) against the start of the
# last green build - nothing listed newer, no build at all (489 T63); only the binary's own crate: the lane; else wide. The refresh,
# which does start a cargo with nothing to compile, is told in section 10
# Asserts COMPILER_PLACES_SHARED.short_builds_apart.
fresh; mkdir -p "$C/rust/gate/src"; : > "$C/rust/gate/src/main.rs"
gate x > /dev/null
is "express: the first build is wide" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
# and its Phase line says why (497 T46)
has "express: the first build's line says why it is wide" "--wide no record of a green build" "$(last "$PHASES")"
printf '%s: %s %s\n' "$TMP/target/tool/karo-gate" "$C/rust/gate/src/main.rs" "$C/rust/guard/lib.rs" > "$TMP/target/tool/karo-gate.d"
later() { touch -d '+2 seconds' "$@"; }  # past the last build's start, whatever the clock's grain
later "$C/rust/guard/unlisted.rs"; hold slot-0 slot-1 small-0 small-1; : > "$CALLS"
out=$(gate x)
is "express: nothing to compile, every place held: run at once, no build (489 T63)" "ran small-0:held slot-0:held slot-1:held, 0 built" "$out, $(wc -l < "$CALLS" | tr -d ' ') built"
release; rm -f "$C/rust/guard/unlisted.rs"; sleep 0.01
later "$C/rust/gate/src/main.rs"
gate x > /dev/null
is "express: the binary's own crate alone: the lane" "mark=1 small-0:held slot-0:free slot-1:free" "$(last "$CALLS")"
case $(last "$PHASES") in *--wide*) is "express: a build told short says no why" none said ;; *) is "express: a build told short says no why" 1 1 ;; esac
# every token a long build may take held: the lane's own (token-2) starts it at once; a wide build waits for one of theirs
later "$C/rust/gate/src/main.rs"; hold token-3 token-4 token-5 token-6 token-7; : > "$JOBSLOG"
KARO_BUILD_TOKENS_EXPRESS=1 gate x > /dev/null
is "express: the long builds' tokens held: the lane's own taken" "token-2=held" "$(grep -m1 token-2 "$JOBSLOG")"
case $(last "$PHASES") in *slot-wait*) is "express: the lane's token: no wait" none waited ;; *) is "express: the lane's token: no wait" 1 1 ;; esac
( sleep 3; kill "$HELD_token_7" ) &
later "$C/rust/guard/lib.rs"
KARO_BUILD_TOKENS_EXPRESS=1 gate x > /dev/null
has "express: a wide build never takes it: it waits" "slot-wait:" "$(last "$PHASES")"
# under a lowered memory limit (four tokens) the lane keeps one of its own and the long builds one
release; limit 8; hold token-3; : > "$JOBSLOG"
# an old time that the case gives is no file put back: named as the gate names those it gives (`given-times`, scripts/hooks/lib/put-back.sh)
old() { touch -d '-1 hour' "$@"; mkdir -p "$C/.git"; (cd "$C" && find "${@#"$C/"}" -maxdepth 0 -printf '%T@ %C@ %p\n' | sed -E 's/([.][0-9]{9})0 /\1 /g') >> "$C/.git/given-times"; }
aged() { old "$C/rust/guard/lib.rs"; later "$C/rust/gate/src/main.rs"; }  # the last case's source, put ahead of the clock, reads old
aged
KARO_BUILD_TOKENS_EXPRESS=2 gate x > /dev/null
is "express: the limit lowered to 8: the lane's own still" "token-2=held" "$(grep -m1 token-2 "$JOBSLOG")"
case $(last "$PHASES") in *slot-wait*) is "express: the limit lowered: no wait" none waited ;; *) is "express: the limit lowered: no wait" 1 1 ;; esac
( sleep 3; kill "$HELD_token_3" ) &
later "$C/rust/guard/lib.rs"
KARO_BUILD_TOKENS_EXPRESS=2 gate x > /dev/null
has "express: the limit lowered: a wide build waits for the common one" "slot-wait:" "$(last "$PHASES")"
release; limit 10; hold token-4 token-5 token-6 token-7; : > "$JOBSLOG"; aged
( unset KARO_BUILD_TOKENS_EXPRESS; gate x > /dev/null )
is "express: two tokens are the lane's by default" "token-2=held" "$(grep -m1 token-2 "$JOBSLOG")"
release
# THE NINTH TOKEN (497 T96): with every token of the lane's class held a short build starts on `token-quick`, the memory in use well under
# the limit; near it, on a stale figure, at the word `eight` or by a wide build it is left, and the build waits. Catches a ninth compiler
# started where memguard is about to kill, and one a long build takes
used() { echo "$(($1 << 20))" > "$SLOTS/mem-used"; }
# NINTH: whether one build waited, tokens 2 to 7 held, one of them freed once it is seen waiting (or after 10 s of no wait)
ninth() {
  local freer
  hold token-2 token-3 token-4 token-5 token-6 token-7
  ( for _ in $(seq 200); do flock -n "$SLOTS/token-want" true 2>/dev/null || break; sleep 0.05; done; kill "$HELD_token_2" ) & freer=$!
  gate x > /dev/null
  case $(last "$PHASES") in *slot-wait*) NINTH=waited ;; *) NINTH=none ;; esac
  kill "$freer" 2>/dev/null; wait "$freer" 2>/dev/null; release
}
rm -f "$SLOTS/holds.jsonl"
aged; used 7168; ninth; is "ninth: every other token held: a short build starts at once" none "$NINTH"
# its Token line names the ninth (499 T30): catches a take of `token-quick` the marks cannot tell from the eight
has "ninth: its Token line names token-quick" '"ev":"Token"' "$(grep '"token":"token-quick"' "$SLOTS/holds.jsonl")"
is "ninth: on a token of its own, freed once it ended" free "$([ -e "$SLOTS/token-quick" ] && flock -n "$SLOTS/token-quick" true && echo free)"
aged; used 8070; ninth; is "ninth: the memory in use near the kill line: left" waited "$NINTH"
aged; used 7168; touch -d '-5 minutes' "$SLOTS/mem-used"; ninth; is "ninth: a stale figure: left" waited "$NINTH"
aged; used 7168; echo eight > "$SLOTS/policy"; ninth; is "ninth: policy eight: left" waited "$NINTH"
rm -f "$SLOTS/policy"; aged; limit 8; used 100; ninth; is "ninth: the limit lowered: left" waited "$NINTH"
limit 10; aged; KARO_BUILD_TOKENS=8 ninth; is "ninth: a count set by hand: left" waited "$NINTH"
aged; hold token-quick; ninth; is "ninth: there is one" waited "$NINTH"
later "$C/rust/guard/lib.rs"; ninth; is "ninth: a wide build never takes it" waited "$NINTH"
# S1716: catches a critical build that waits with places 0 and 1 held, one by another critical build and one by a borrower
aged; used 7168; hold token-0 token-1; rm -f "$SLOTS/holds.jsonl"; KARO_BUILD_CRITICAL=1 ninth
is "ninth: a critical build starts on it, every other held" "none 1" "$NINTH $(grep -c '"token":"token-quick"' "$SLOTS/holds.jsonl")"
rm -f "$SLOTS/mem-used"
later "$C/rust/guard/lib.rs"
gate x > /dev/null
is "express: a listed source of another crate: wide" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
has "express: a listed source of another crate: named" "--wide newer: rust/guard/lib.rs" "$(last "$PHASES")"
# a gate binary built before the word refuses the call: the line is written without it
printf '#!/usr/bin/env bash\ncase "$*" in *--wide*) exit 2 ;; esac\necho "$*" >> "$PHASES"\n' > "$TMP/old-gate"; chmod +x "$TMP/old-gate"
: > "$PHASES"; later "$C/rust/guard/lib.rs"
KARO_TOOL_PHASE_GATE="$TMP/old-gate" gate x > /dev/null
has "express: an older phase writer: the line still written" ":0:karo-gate" "$(last "$PHASES")"
old "$C/rust/guard/lib.rs" "$C/rust/gate/src/main.rs"; later "$C/rust/Cargo.lock"
gate x > /dev/null
is "express: a lockfile newer: wide" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
old "$C/rust/Cargo.lock"
has "express: a lockfile newer: named" "--wide newer: rust/Cargo.lock" "$(last "$PHASES")"
echo '[workspace]' > "$C/rust/Cargo.toml"; later "$C/rust/Cargo.toml"; gate x > /dev/null
has "express: a manifest newer: named" "--wide newer: rust/Cargo.toml" "$(last "$PHASES")"
# a comment beside a source edit is no compile of its own (S161): the lane, where the time alone sent it to a wide slot
echo '# why' >> "$C/rust/Cargo.toml"; later "$C/rust/Cargo.toml" "$C/rust/gate/src/main.rs"; gate x > /dev/null
is "express: a manifest's comment beside the binary's own crate: the lane" "mark=1 small-0:held slot-0:free slot-1:free" "$(last "$CALLS")"
old "$C/rust/Cargo.toml" "$C/rust/gate/src/main.rs"
# a list that cannot be read whole tells nothing: a path with a space (escaped in it), a source that is gone
whys=("no list of its sources that can be read" "a listed source is gone")
for listed in "$C/rust/a\\ b.rs" "$C/rust/gone.rs"; do
  printf 'x: %s %s\n' "$C/rust/gate/src/main.rs" "$listed" > "$TMP/target/tool/karo-gate.d"
  later "$C/rust/guard/unlisted.rs"
  gate x > /dev/null
  is "express: ${listed##*/} listed: wide" "mark=1 small-0:free slot-0:held slot-1:free" "$(last "$CALLS")"
  has "express: ${listed##*/} listed: said" "--wide ${whys[0]}" "$(last "$PHASES")"; whys=("${whys[@]:1}")
  rm -f "$C/rust/guard/unlisted.rs"
done

# 20. A REPAIR PROMOTION WAITS FOR TAKES IT TOO (494 T58; r635's checks stood 720, 180 and 900 s in single waits): with no mark in the
#     environment, develop's `karo-rust critical` is asked whether the tree's held repair is one promotion waits for - exit 0 marks this
#     build alone; a no (an ordinary builder, an integrate repair) and a build too old to know the word leave it unmarked
# Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
export ASKED="$TMP/asked"
asked() { # <exit code>: develop's karo-rust, which notes what it was asked of which tree
  mkdir -p "$TMP/ask/good"; printf '#!/usr/bin/env bash\necho "$* $KARO_GATE_TREE" >> "$ASKED"\nexit %s\n' "$1" > "$TMP/ask/good/karo-rust"; chmod +x "$TMP/ask/good/karo-rust"
}
taken() { [ -s "$SLOTS/critical-0" ] && echo critical || echo none; }
held_build() { # <exit code> <gate words>...: one build with both wide slots held, at no ceiling to wait
  asked "$1"; shift; fresh; rm -f "$ASKED"; : > "$SLOTS/critical-0"; hold slot-0 slot-1
  KARO_TOOLS_DIR="$TMP/ask" KARO_BUILD_SLOT_CEILING=0 gate "$@" > /dev/null; release
}
held_build 0 x
is "an awaited repair: critical-0 taken with both wide slots held" critical "$(taken)"
is "an awaited repair: asked of this tree" "critical $C" "$(last "$ASKED")"
held_build 1 x
is "an ordinary builder or an integrate repair: asked, critical-0 never taken" "none critical $C" "$(taken) $(head -n 1 "$ASKED")"
held_build 2 x
is "a build too old to know the word: critical-0 never taken" none "$(taken)"
# the guards' build asks it the same way
asked 0; fresh; rm -rf "$G"; : > "$SLOTS/critical-0"; hold slot-0 slot-1
echo '{}' | KARO_TOOLS_DIR="$TMP/ask" KARO_BUILD_SLOT_CEILING=0 guard Stop > /dev/null 2>&1
for _ in $(seq 200); do [ -s "$CALLS" ] && break; sleep 0.05; done
is "an awaited repair's guard build: critical-0 taken" critical "$(taken)"
release

# 23. THE BUILD'S LINE SAYS WHAT CARGO COMPILED AND THE TOKENS IT HAD (499 T55; 499 T50 had to estimate both): cargo asked for its JSON
#     (diagnostics still rendered), that file named to the Phase writer by `--cargo-json` and gone after; the broker's most tokens
#     held at once as `--tokens-lent`, none where no broker ran; a gate built before the words asked again with `--wide` alone
fresh; rm -f "$PHASES.json"
PROBE_JSON=1 PROBE_GROW=1 gate x > /dev/null
has "built: cargo's JSON named to the Phase writer" '"name":"karo_probe"},"fresh":false}' "$(cat "$PHASES.json" 2>/dev/null)"
has "built: the file named on the line" "--cargo-json /" "$(last "$PHASES")"
is "built: the file gone after" "" "$(f=$(last "$PHASES" | sed -n 's/.*--cargo-json \([^ ]*\).*/\1/p'); [ -e "$f" ] && echo "$f")"
lent=$(last "$PHASES" | sed -n 's/.*--tokens-lent \([0-9]*\).*/\1/p')
is "built: the broker lent at least the token cargo read" yes "$([ "${lent:-0}" -ge 1 ] && echo yes)"
is "built: no lent file left beside the slots" "" "$(ls "$SLOTS" | grep '\.lent$')"
fresh
KARO_BUILD_TOKENS=0 gate x > /dev/null
is "no broker: no --tokens-lent" "" "$(last "$PHASES" | grep -o -- '--tokens-lent')"
fresh; rm -f "$PHASES.json"
OLD_GATE=1 gate x > /dev/null
is "an older gate: asked again without the build's words" "" "$(last "$PHASES" | grep -o -- '--cargo-json\|--tokens-lent')"
has "an older gate: its line still written" "tool-build:" "$(last "$PHASES")"
has "an older gate: --wide kept" "--wide " "$(last "$PHASES")"

exit $FAILED
