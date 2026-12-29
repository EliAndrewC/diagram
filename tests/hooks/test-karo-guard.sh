#!/usr/bin/env bash
# Tests for karo-guard.sh, the Rust guards' one hook entry (feature 449 T004, plan D7). Run: tests/hooks/test-karo-guard.sh
#
# The wrapper runs in a scratch tree beside a fake cargo that records each call and "builds" a stub binary, so every case - a
# stale build rebuilt, a fresh one not, a build that fails to compile or fails its self-check falling back to the last good binary,
# none ever built failing open with its notice and its guard-log line - is decided in milliseconds. One case builds the real crate
# with the real cargo, so the wrapper is proven against the binary it exists to run.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
pass=0; fail=0
ok() { pass=$((pass+1)); }
bad() { fail=$((fail+1)); printf 'FAIL: %s\n' "$1"; show_log; }
# A RED CHECK SHOWS THE BUILD LOG AS IT STOOD (477 T82): the 26 checks red in the correctness tier only (check-1591..1594, 477 T73)
# each read build.log, which hookrun.sh's kept log did not hold - each case's target is removed by the next, and the run's by its
# exit - so the cause could not be read. A failing check prints it under its FAIL line, once a content (26 reds of one log, one copy)
shown=
show_log() {
  local f=${KARO_GUARD_TARGET:-}/build.log s; [ -n "${KARO_GUARD_TARGET:-}" ] && [ -f "$f" ] || return 0
  s=$(cksum < "$f"); [ "$s" = "$shown" ] && return 0; shown=$s
  printf '  build.log as it stood (%s):\n' "$f"; sed 's/^/  | /' "$f"
}
check() { if [ "$2" = "$3" ]; then ok; else bad "$1: wanted [$3], got [$2]"; fi; }

W=$(mktemp -d); trap 'settle; rm -rf "$W"' EXIT
# settle: wait (30 s at most) for a build left running detached past its call's limit (451 T452) - the wrapper's own process under
# this tree's path, alive after the call that started it returned - to end
settle() { local n=0; while pgrep -f -- "$W/tree/scripts/hooks/karo-guard.sh" > /dev/null && [ "$n" -lt 600 ]; do sleep 0.05; n=$((n+1)); done; }
T="$W/tree"; mkdir -p "$T/scripts/hooks/lib" "$T/rust/guard/src"
cp "$ROOT/scripts/hooks/karo-guard.sh" "$T/scripts/hooks/"
cp "$ROOT/scripts/hooks/lib/guardlog.sh" "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$ROOT/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$T/scripts/hooks/lib/"
# the guard log's entry is the gate's `log guard` (feature 449 T143), reached through the tree's `karo-gate.sh`: here the real one, as the
# other suites' fixture trees stand it in, with this machine's tools and never a case's (KARO_TOOLS_DIR), which hold no gate
mkdir -p "$T/scripts/gates"
printf '#!/usr/bin/env bash\nunset KARO_TOOLS_DIR; exec "%s" "$@"\n' "$ROOT/scripts/gates/karo-gate.sh" > "$T/scripts/gates/karo-gate.sh"; chmod +x "$T/scripts/gates/karo-gate.sh"
printf 'fn main() {}\n' > "$T/rust/guard/src/main.rs"; : > "$T/rust/Cargo.toml"; : > "$T/rust/Cargo.lock"

# the fake cargo: BUILD=ok writes a stub answering with $VERSION, BUILD=broken fails to compile, BUILD=unchecked writes one whose
# self-check fails; each call is appended to $W/cargo.calls
cat > "$W/cargo" <<'EOF'
#!/usr/bin/env bash
echo build >> "$CALLS"
[ -z "${SAYS:-}" ] || echo "compiled by build $(wc -l < "$CALLS" | tr -d ' ')"
pwd > "$CALLS.dir"
ps -o sid= -p $$ | tr -d ' ' > "$CALLS.sid"
# hold <secs>: a slow build's length. Where the test names a file in $HOLD the build ends on an EVENT - that file appearing (60 s at
# most) - so "the call returned while its build ran" is read from the lock, never from a clock a loaded machine outruns (462 T573:
# 'slow: the call returns at its limit ... got [waited 2.88696]' on a 0.3 s limit against a 3 s sleep, load 17, 2026-11-28)
hold() { local n=0; [ -n "${HOLD:-}" ] || { sleep "$1"; return; }; until [ -e "$HOLD" ] || [ "$n" -ge 1200 ]; do sleep 0.05; n=$((n+1)); done; }
[ "$BUILD" = broken ] && { echo "error[E0308]: mismatched types" >&2; exit 101; }
[ "$BUILD" = slowbroken ] && { hold "${SLOW_SECS:-1}"; echo "error[E0308]: mismatched types" >&2; exit 101; }
# slowok: a build that outlasts a short limit, its last line written as it ends
[ "$BUILD" = slowok ] && { hold "${SLOW_SECS:-1}"; echo "Finished late" >&2; }
# hung: one that holds its token and writes nothing (60 s at most)
[ "$BUILD" = hung ] && { echo $$ > "$CALLS.pid"; sleep 60; }
# BUILD=link*: rust-lld's undefined hidden symbol while the stale rlib is there (linkalways: whatever is there); linkslow's rebuild sleeps
case $BUILD in link*)
  if [ "$BUILD" = linkalways ] || [ -e "$CARGO_TARGET_DIR/tool/deps/libkaro_guard-0bad.rlib" ]; then
    printf 'error: linking with `cc` failed: exit status: 1\n  = note: rust-lld: error: undefined hidden symbol: anon.0b.1.llvm.17\n' >&2; exit 101
  fi
  [ "$BUILD" = linkslow ] && hold 3
  # linkloop: the rebuild writes the bad rlib again and is cut at the limit - a heal that never takes. The cut is its exit 124,
  # `timeout`'s own status for one, never a ceiling a loaded machine outruns (474 T49: a 1 s ceiling cut the FIRST build there, so the
  # heal began a call late, 'wanted [3], got [4]' 4 of 24 under bursty load)
  [ "$BUILD" = linkloop ] && { : > "$CARGO_TARGET_DIR/tool/deps/libkaro_guard-0bad.rlib"; exit 124; } ;;
esac
[ "$2 $3" = "--profile tool" ] || { echo "fake cargo: built $2 $3, not --profile tool (T95)" >&2; exit 101; }
mkdir -p "$CARGO_TARGET_DIR/tool"
check=0; [ "$BUILD" = unchecked ] && check=1
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit %s\ncat > /dev/null; echo "%s $*"\n' "$check" "$VERSION" > "$CARGO_TARGET_DIR/tool/karo-guard"
chmod +x "$CARGO_TARGET_DIR/tool/karo-guard"
EOF
chmod +x "$W/cargo"

# a named slot directory makes the fake cargo too queue for the machine's compiler tokens, minutes under load: past every short limit
# below, so that other cases failed at each run of a trial that exported it (F532.T92). The cases of the queue name one of their own
unset KARO_BUILD_SLOT_DIR
export KARO_GUARD_TARGET="$W/target" KARO_GUARD_CARGO="$W/cargo" CALLS="$W/cargo.calls" GUARD_LOG_DIR="$W/log"
# the container setup's stamp (467 T27) read from the scratch tree, never this machine's ~/.cache
export SETUP_STAMP_DIR="$W/setup"
IN='{"session_id": "s", "cwd": "/c", "tool_name": "Bash", "tool_input": {"command": "ls"}}'
run() { BUILD=$1 VERSION=$2 "$T/scripts/hooks/karo-guard.sh" PreToolUse < <(printf '%s' "$IN"); }
calls() { wc -l < "$CALLS" 2>/dev/null | tr -d ' ' || echo 0; }
touch_sources() { sleep 0.01; touch "$T/rust/guard/src/main.rs"; }
# await_calls <n>: wait (30 s at most) for the fake cargo's n-th call. A build left detached reaches its cargo some time AFTER the call
# that started it returned at a short limit, so a count read at once is a race the load decides: 'slow: one build tried: wanted [1],
# got [0]' and the slow heal's count both failed so under load on 2026-11-28 (462 T573)
# building <target>: a build still holds that target's guard.lock; H, the file a held build (HOLD=$H) ends on
building() { ! flock -n "$1/guard.lock" true 2>/dev/null; }
H="$W/hold"
await_calls() { local n=0; until [ "$(calls)" -ge "$1" ] 2>/dev/null || [ "$n" -ge 600 ]; do sleep 0.05; n=$((n+1)); done; }
# hold_lock <lock file>: a process of its own holds that lock, as another call's build would, until let_go - or 20 s at most, under the
# 30 s and 45 s a call would wait, so a call that WAITED on it ends only after it is let go. "No wait" is then read from the lock still
# held when the call returned, never from a clock (474 T49; 469 T14 and 474 T48's pattern): the calibrated bound, 3x the slowest of three
# unlocked calls, went red under bursty load 2 of 24 ('locked: no wait') - a burst that lands on the case and not on the calibration
hold_lock() {
  local n=0; rm -f "$W/letgo" "$W/held"
  ( exec 8> "$1"; flock 8; : > "$W/held"; n=0; until [ -e "$W/letgo" ] || [ "$n" -ge 400 ]; do sleep 0.05; n=$((n+1)); done ) & holder=$!
  until [ -e "$W/held" ] || [ "$n" -ge 600 ]; do sleep 0.05; n=$((n+1)); done
}
let_go() { touch "$W/letgo"; wait "$holder"; rm -f "$W/letgo" "$W/held"; }

# 0. none built yet and the build is slow or already running elsewhere: through at once, said and logged, nothing stamped failed -
# and the slow build is NOT CUT (451 T452): left running detached, it finishes, and the next call runs what it built
out=$(HOLD=$H KARO_GUARD_BUILD_SECS=0.3 run slowok v0 2>/dev/null); rc=$?
building "$W/target" && gone=bounded || gone="waited for its build"
check "slow: the call returns at its limit, not the build's end" "$gone" bounded
check "slow: exit" "$rc" 0
case "$out" in *"went through unguarded"*) ok ;; *) bad "slow: notice [$out]" ;; esac
grep -q "passed this call's 0.3 s limit; it carries on detached" "$W/target/build.log" && ok || bad "slow: the limit said in build.log [$(cat "$W/target/build.log")]"
[ ! -e "$W/target/guard.failed" ] && ok || bad "slow: a build past its limit is not stamped failed"
await_calls 1; check "slow: one build tried" "$(calls)" 1
sleep 0.4; touch "$H"; settle; rm -f "$H"  # (held past the 0.3 s limit, so its overrun is recorded below: a floor load only raises)
check "slow: not cut - it finished, and the next call runs what it built" "$(run broken vx 2>/dev/null)" "v0 PreToolUse"
check "slow: ...with no second build" "$(calls)" 1
grep -q "Finished late" "$W/target/build.log" && ok || bad "slow: the detached build's late output in build.log [$(cat "$W/target/build.log")]"
grep -q "the build took [0-9.]* s, past the hook's 0.3 s limit; it finished detached (feature 451 T452)" "$W/target/build.log" && ok || bad "slow: the overrun recorded [$(cat "$W/target/build.log")]"
sid=$(cat "$CALLS.sid" 2>/dev/null); [ -n "$sid" ] && [ "$sid" != "$(ps -o sid= -p $$ | tr -d ' ')" ] && ok || bad "slow: the build ran in a session of its own, not the hook's [$sid]"
# 0a. WHERE THE DETACHED BUILD'S OUTPUT WENT (477 T82): its first line, written to build.log by path, names its stderr and whether
# that is build.log - here it is
grep -q "^karo-guard: the detached build (pid [0-9]*) began; its stderr is $W/target/build.log (build.log)$" "$W/target/build.log" && ok \
  || bad "detached: where its stderr goes said in build.log [$(cat "$W/target/build.log")]"
# ...and a red check's output carries the build log as it stood, so the log hookrun.sh keeps of a red run holds it
red=$(fail=0; shown=; bad "a probe" 2>&1)
case "$red" in *"build.log as it stood ($W/target/build.log):"*"  | karo-guard: the detached build (pid"*"  | Finished late"*) ok ;;
  *) bad "red: a failing check shows build.log [$red]" ;; esac
# ...and a detached build whose stderr is not build.log says so in build.log, naming where it goes; the build's own output is there
mv "$W/target/build.log" "$W/target/build.log.0"
KARO_GUARD_DETACHED=0.3 BUILD=broken VERSION=vx "$T/scripts/hooks/karo-guard.sh" < /dev/null > /dev/null 2> "$W/elsewhere"
grep -q "^karo-guard: the detached build (pid [0-9]*) began; its stderr is $W/elsewhere (NOT build.log)$" "$W/target/build.log" && ok \
  || bad "detached: a stderr elsewhere named in build.log [$(cat "$W/target/build.log" 2>&1)]"
grep -q E0308 "$W/elsewhere" && ok || bad "detached: its build's output where its stderr goes [$(cat "$W/elsewhere")]"
# ...and ITS STDERR SURVIVES THE CLOSE LOOP WHATEVER IT INHERITS (477 T573): with 3-8, 9 and 10 open (a caller's descriptors, as the
# correctness tier's runner hands down), each closing `eval` under a `2>/dev/null` saved stderr in the lowest free descriptor from 10
# up, which was the number the loop closed next, so fd 2 stayed /dev/null - 28 reds in check-2760, the build's output lost
rm -f "$W/target/build.log"
KARO_GUARD_DETACHED=0.3 BUILD=broken VERSION=vx "$T/scripts/hooks/karo-guard.sh" < /dev/null > /dev/null 2> "$W/inherited" \
  3> /dev/null 4> /dev/null 5> /dev/null 6> /dev/null 7> /dev/null 8> /dev/null 9> /dev/null 10> /dev/null
grep -q "^karo-guard: the detached build (pid [0-9]*) began; its stderr is $W/inherited (NOT build.log)$" "$W/target/build.log" && ok \
  || bad "detached, fds 3-10 inherited: its stderr kept [$(cat "$W/target/build.log" 2>&1)]"
grep -q E0308 "$W/inherited" && ok || bad "detached, fds 3-10 inherited: its build's output kept [$(cat "$W/inherited")]"
rm -rf "$W/target"; mkdir -p "$W/target"; : > "$CALLS"; echo "the running build's log" > "$W/target/build.log"
# THE CALL'S OWN WORK UNDER ANOTHER'S LOCK - its notice and the real gate's guard-log entry - and no wait for the lock (hold_lock above)
hold_lock "$W/target/guard.lock"
out=$(run ok v0 2>/dev/null)
building "$W/target" && gone=fast || gone=waited
let_go
check "locked: no wait on another call's build (it returned while the lock was held)" "$gone" fast
check "locked: no build" "$(calls)" 0
case "$out" in *"went through unguarded"*) ok ;; *) bad "locked: notice [$out]" ;; esac
check "locked: the running build's log left alone" "$(cat "$W/target/build.log")" "the running build's log"
: > "$CALLS"; rm -f "$W"/log/*.json

# 1. none ever built: the build fails, the call goes through with its notice and a guard-log line
out=$(run broken v0 2>/dev/null); rc=$?
check "none built: exit" "$rc" 0
case "$out" in *'"additionalContext": "karo-guard: no good guard binary has ever been built'*) ok ;; *) bad "none built: notice [$out]" ;; esac
log=$(cat "$W"/log/*.json 2>/dev/null)
case "$log" in *'"event": "failed-open"'*'"guard"'*|*'"guard": "karo-guard"'*'"event": "failed-open"'*) ok ;; *) bad "none built: guard-log line [$log]" ;; esac
grep -q E0308 "$W/target/build.log" && ok || bad "none built: the build's error kept in build.log"
# ...and where the gate has no binary either, the entry is still written, without one (`lib/failed-open-log.sh`, feature 449 T143's plan
# review), byte for byte the text `guard_log`'s Python wrote for this input
rm -f "$W"/log/*.json; cp "$ROOT/scripts/hooks/lib/failed-open-log.sh" "$T/scripts/hooks/lib/"
IN2='{"session_id": 12345678901234567890123, "cwd": "/cé", "tool_name": "Edit", "tool_input": {"command": "", "file_path": "/f"}}'
out=$(IN="$IN2" KARO_GATE_TARGET="$W/no-gate" SID=s run broken v0 2>/dev/null); rc=$?
check "none built, no gate: exit" "$rc" 0
files=$(ls "$W"/log/ 2>/dev/null)
case "$files" in [0-9]*T[0-9]*-[0-9]*.json) ok ;; *) bad "none built, no gate: one entry by name [$files]" ;; esac
want=$(printf '{\n  "utc": "<utc>",\n  "guard": "karo-guard",\n  "event": "failed-open",\n  "rule": "failed-open",\n  "session": 12345678901234567890123,\n  "session_name": 12345678901234567890123,\n  "cwd": "/c\\u00e9",\n  "tool": "Edit",\n  "transcript": "",\n  "detail": "no good karo-guard binary has been built (see %s)",\n  "command": "/f",\n  "context": null\n}' "$W/target/build.log")
got=$(sed -E 's/"utc": "[0-9TZ:-]+"/"utc": "<utc>"/' "$W"/log/*.json 2>/dev/null)
check "none built, no gate: the Python's entry, byte for byte" "$got" "$want"
rm -f "$T/scripts/hooks/lib/failed-open-log.sh" "$W"/log/*.json
# ...its session name read from the claim map under the MAIN CHECKOUT, the layout resolver's answer (463 T070): a session in the develop
# branch layout's `<checkout>/.worktrees/coordinator` finds `<checkout>/.tooling/session-claims/<sid>` - asked of `karo-gate.sh layout main-checkout` where the gate answers, and cut at `/.worktrees/` in shell where it has no binary
fo_name() { ( INPUT=$(printf '{"session_id": "s1", "cwd": "%s"}' "$1"); . "$ROOT/scripts/hooks/lib/failed-open-log.sh"; _fo_name "$2" ); }
FO=$W/fo; mkdir -p "$FO/co" "$FO/gate/scripts/gates" "$FO/none"
git -C "$FO/co" init -q && git -C "$FO/co" -c user.email=t@t -c user.name=T commit -q --allow-empty -m base \
  && git -C "$FO/co" worktree add -q --detach "$FO/co/.worktrees/coordinator"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$FO/co/.worktrees/coordinator" > "$FO/co/.git/builder-pool.json"
mkdir -p "$FO/co/.tooling/session-claims"
printf '/w/the-layout-session\n' > "$FO/co/.tooling/session-claims/s1"
# the stub gate notes the build switches it was asked under, then answers from a fresh gate (this run's, not a stale binary's)
printf '#!/usr/bin/env bash\necho "${KARO_GATE_STALE_OK:-}${KARO_GATE_NO_BUILD:-}" > "%s/asked"\nexec env -u KARO_GATE_STALE_OK -u KARO_GATE_NO_BUILD "%s" "$@"\n' "$FO" "$ROOT/scripts/gates/karo-gate.sh" > "$FO/gate/scripts/gates/karo-gate.sh"; chmod +x "$FO/gate/scripts/gates/karo-gate.sh"
check "failed-open, the new layout, the gate answering: the checkout's claim map" "$(fo_name "$FO/co/.worktrees/coordinator" "$FO/gate")" the-layout-session
check "failed-open, the new layout, no gate: the checkout's claim map" "$(fo_name "$FO/co/.worktrees/coordinator" "$FO/none")" the-layout-session
# a claim written before the map left .clones (503 T53) is found while the new place has none for the session, and only then
mkdir -p "$FO/co/.clones/.session-clones"; printf '/w/the-old-place\n' > "$FO/co/.clones/.session-clones/s1"
check "failed-open, claims at both places: the new one" "$(fo_name "$FO/co/.worktrees/coordinator" "$FO/none")" the-layout-session
rm "$FO/co/.tooling/session-claims/s1"
check "failed-open, a claim at the old place alone: found" "$(fo_name "$FO/co/.worktrees/coordinator" "$FO/none")" the-old-place
# the resolver is asked, not cut around: a coordinator's tree outside .worktrees/, named so by its registry, reads its checkout's claim
# map, as `Session::main` does (the shell's cut would read the tree's own)
mkdir -p "$FO/r" && git -C "$FO/r" init -q && git -C "$FO/r" -c user.email=t@t -c user.name=T commit -q --allow-empty -m base \
  && git -C "$FO/r" worktree add -q --detach "$FO/rwt" && mkdir -p "$FO/r/.tooling/session-claims" && printf '/w/the-repo-session\n' > "$FO/r/.tooling/session-claims/s1"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$FO/rwt" > "$FO/r/.git/builder-pool.json"
check "failed-open, a coordinator's tree outside .worktrees/: the resolver's main checkout" "$(fo_name "$FO/rwt" "$FO/gate")" the-repo-session
check "failed-open: the gate asked never to build, inside a hook" "$(cat "$FO/asked" 2>/dev/null)" 11
check "none built: one build tried" "$(calls)" 1
# ...and a Stop event, which takes no additionalContext, is told on stderr with a non-blocking exit
err=$(BUILD=broken VERSION=v0 "$T/scripts/hooks/karo-guard.sh" Stop < <(printf '{}') 2>&1 >/dev/null); rc=$?
check "none built, Stop: exit" "$rc" 1
case "$err" in *"went through unguarded"*) ok ;; *) bad "none built, Stop: notice [$err]" ;; esac
check "none built: a failed build is not retried until the sources change" "$(calls)" 1
# ...and a command leaves its caller's stdin unread: one held open, as a background make's is, hung `messages store` on a `cat` (527 T36)
mkfifo "$W/open"; exec 9<> "$W/open"
for c in "messages store $T" "deps --keys x" "--builder-status t"; do
  BUILD=broken VERSION=v0 timeout 30 "$T/scripts/hooks/karo-guard.sh" $c <&9 > /dev/null 2>&1; rc=$?
  check "none built, a command under an open stdin ends: ${c%% *}" "$rc" 1
done
exec 9>&-; rm -f "$W/open"

# 2. the sources change and the build passes: built, self-checked, kept and run
touch_sources
check "stale: rebuilt and run" "$(run ok v1)" "v1 PreToolUse"
check "stale: one more build" "$(calls)" 2
# 3. fresh: run without building
check "fresh: run" "$(run ok v1)" "v1 PreToolUse"
check "fresh: no build" "$(calls)" 2

# 4. a build that fails to compile runs the last good binary, and is not retried until the sources change again
touch_sources
check "broken: last good runs" "$(run broken v2 2>/dev/null)" "v1 PreToolUse"
check "broken: no retry" "$(run broken v2 2>/dev/null)" "v1 PreToolUse"
check "broken: one build" "$(calls)" 3
# 5. a build that compiles and fails its self-check is not kept
touch_sources
check "unchecked: last good runs" "$(run unchecked v3)" "v1 PreToolUse"
# 6. a good build after a failed one is kept again
touch_sources
check "recovered: the new build runs" "$(run ok v4)" "v4 PreToolUse"
check "recovered: builds" "$(calls)" 5

# 6b. the build runs from the tree's root, where cargo finds `.cargo/config.toml` (rust-lld, T96), though the hook ran from elsewhere
touch_sources
out=$(cd / && run ok v5)
check "from elsewhere: built and run" "$out" "v5 PreToolUse"
check "from elsewhere: cargo ran in the tree" "$(cat "$CALLS.dir")" "$T"
# 6c. a config whose rust-lld this toolchain lacks: no build tried, the last good runs, the fix in build.log
mkdir -p "$T/.cargo"; printf 'rustflags = ["-C", "link-arg=-B/no/such/gcc-ld"]\n' > "$T/.cargo/config.toml"
check "lld gone: last good runs" "$(run ok v6 2>/dev/null)" "v5 PreToolUse"
check "lld gone: no build tried" "$(calls)" 6
grep -q "rust-lld from /no/such/gcc-ld.*has no ld.lld.*rustc --print sysroot" "$W/target/build.log" && ok || bad "lld gone: the fix in build.log [$(cat "$W/target/build.log")]"
rm -rf "$T/.cargo"; touch_sources
check "lld back: built again" "$(run ok v7)" "v7 PreToolUse"

# 6d. THE RUN'S FRESH BINARY (feature 449 T205): KARO_GUARD_PRINT_FRESH=1 names the good binary where no source is newer, and a call
# given that name in KARO_GUARD_FRESH runs it without walking the sources - no build though they changed - writing their roots to the
# read recorder's log as `c-tree` lines; any other name walks and builds as before
GOOD="$W/target/karo-guard.good"
check "print-fresh: the fresh binary named" "$(KARO_GUARD_PRINT_FRESH=1 run ok v7)" "$GOOD"
touch_sources
err=$(KARO_GUARD_PRINT_FRESH=1 run broken v8 2>&1 >/dev/null); check "print-fresh: a stale binary whose build failed is not named" "$?" 1
check "print-fresh: ...and the build log's first error said (451 T449)" "$err" "error[E0308]: mismatched types"
check "print-fresh: ...after one build tried" "$(calls)" 8
touch_sources
out=$(KARO_GUARD_FRESH="$GOOD" KARO_TEST_DEP_LOG="$W/dep.log" KARO_TEST_DEP_FILE=s.sh run ok v9)
check "fresh: the named binary runs" "$out" "v7 PreToolUse"
check "fresh: no walk, no build, though the sources changed" "$(calls)" 8
check "fresh: the sources' roots in the recorder's log" "$(grep "$(printf '\tc-tree\t')" "$W/dep.log")" "$(printf 's.sh\tc-tree\t%s\n' "$T/rust/guard" "$T/rust/Cargo.toml" "$T/rust/Cargo.lock" "$T/.cargo/config.toml")"
out=$(KARO_GUARD_FRESH="$W/elsewhere/karo-guard.good" run ok v9)
check "another name: walked and built as before" "$out" "v9 PreToolUse"
check "another name: one more build" "$(calls)" 9

# Asserts GATE_ASKS_FREE_DISK.floor_waits_for_guard.
# 6e. A NEVER-BUILT GUARD BEFORE A MAKE STEP (451 T286): a fresh tree's first `make closing-checks` died at its disk floor, the wrapper's
# 45 s build limit passed by a cold build at load 56 (2026-11-26; two dead starts). With KARO_GUARD_COLD_SECS (the floor's, never a hook
# entry's) and no good binary, the call waits for another call's build and builds within that bound; with a good binary, or without the
# seam, nothing changes
CT="$W/cold"; cold() { KARO_GUARD_TARGET="$CT" BUILD=$1 VERSION=vc "$T/scripts/hooks/karo-guard.sh" --scratch-sweep floor < /dev/null; }
touch_sources; : > "$CALLS"
KARO_GUARD_BUILD_SECS=0.3 cold slowok > /dev/null 2>&1; check "cold, no seam: the floor's call dies as before" "$?" 1
settle; rm -rf "$CT"  # (its build finished detached: the seam's case starts from nothing again)
out=$(KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_COLD_SECS=30 cold slowok 2>/dev/null); check "cold, the seam: built and run past the hook limit" "$out:$?" "vc --scratch-sweep floor:0"
rm -rf "$CT"; mkdir -p "$CT"
( exec 7> "$CT/guard.lock"; flock 7; sleep 1 ) & held=$!; sleep 0.2
out=$(KARO_GUARD_COLD_SECS=30 cold ok 2>/dev/null); check "cold, another call's build running: waited for, then built" "$out:$?" "vc --scratch-sweep floor:0"
wait "$held"
rm -rf "$CT"; mkdir -p "$CT"
HOLD=$H KARO_GUARD_COLD_SECS=0.5 cold slowok > /dev/null 2>&1; rc=$?
building "$CT" && gone=bounded || gone=waited
check "cold, the bound passed: exit 1, within the bound" "$rc:$gone" "1:bounded"
[ ! -e "$CT/guard.failed" ] && ok || bad "cold, the bound passed: not stamped failed"
touch "$H"; settle; rm -f "$H"
cold ok > /dev/null 2>&1; touch_sources
hold_lock "$CT/guard.lock"
out=$(KARO_GUARD_COLD_SECS=30 cold ok 2>/dev/null)
building "$CT" && gone=fast || gone=waited
let_go
check "a good binary, stale, another build running: no wait (returned while the lock was held), the good one runs" "$out:$gone" "vc --scratch-sweep floor:fast"
grep -Eq '^DISK_FLOOR = .*KARO_GUARD_COLD_SECS=' "$ROOT/Makefile" && ok || bad "the Makefile's DISK_FLOOR passes KARO_GUARD_COLD_SECS to the floor's call"

# 6f. A LINK FAILURE (451 T449): rust-lld's undefined hidden symbol from a crate whose rlib is bad and whose fingerprint is fresh failed every
# build until the two crates' deps and fingerprints were set aside; the build drops them (and their incremental sessions), keeps every other
# crate's, and rebuilds once inside the same limit - stamping guard.failed only when the rebuild fails too
TD="$W/target/tool"
seed_bad() {
  mkdir -p "$TD/deps" "$TD/.fingerprint/serde-0ok" "$TD/incremental/serde-0ok"
  for c in karo_guard karo_guard_run_state karo_guard_command_rules karo_guard_upkeep karo_guard_session karo_guard_builders karo_guard_questions karo_guard_tree_rules karo_text karo_os karo_base karo_records karo_tree_walk karo_check_rounds karo_hooks karo_lane karo_lane_facts karo_paths karo_event_log karo_queue karo_set_down; do mkdir -p "$TD/.fingerprint/$c-0bad" "$TD/incremental/$c-0bad"; : > "$TD/deps/lib$c-0bad.rlib"; : > "$TD/deps/$c-0bad.d"; done
  : > "$TD/deps/libserde-0ok.rlib"
}
left() { ( cd "$TD" && ls -d deps/* .fingerprint/* incremental/* 2>/dev/null | grep -v '^deps/karo-guard' | tr '\n' ' ' ); }
seed_bad; touch_sources; : > "$CALLS"
printf '#!/usr/bin/env bash\nwhile [ $# -gt 1 ]; do [ "$1" = --cargo-json ] && cat "$2" > "%s/said"; shift; done\n' "$W" > "$W/phase-gate"; chmod +x "$W/phase-gate"
check "link failure: rebuilt once and the new build runs" "$(SAYS=1 KARO_TOOL_PHASE_GATE="$W/phase-gate" run linkonce v10)" "v10 PreToolUse"
check "link failure: two builds" "$(calls)" 2
check "link failure: the Phase line names what both builds compiled (499 T62)" "$(paste -sd, "$W/said")" "compiled by build 1,compiled by build 2"
check "link failure: the guard's and the shared crates' state dropped, the rest kept" "$(left)" ".fingerprint/serde-0ok deps/libserde-0ok.rlib incremental/serde-0ok "
grep -q "the link failed (rust-lld: undefined hidden symbol.*rebuilding once (feature 451 T449)" "$W/target/build.log" && ok || bad "link failure: said in build.log [$(cat "$W/target/build.log")]"
[ ! -e "$W/target/guard.failed" ] && ok || bad "link failure: a healed build is not stamped failed"
# ...a rebuild that fails to link too stamps guard.failed, and the last good binary runs
touch_sources
check "link failure twice: the last good runs" "$(run linkalways v11 2>/dev/null)" "v10 PreToolUse"
check "link failure twice: two builds, no third" "$(calls)" 4
[ -e "$W/target/guard.failed" ] && ok || bad "link failure twice: stamped failed"
# ...a compile error is not a link failure: one build, no rebuild
touch_sources; run broken v12 >/dev/null 2>&1
check "compile error: one build, no rebuild" "$(calls)" 5
# ...the rebuild keeps to the build's limit: cut there, it is not stamped failed and the next call carries it on
rm -f "$W/target/guard.failed"; seed_bad; touch_sources
out=$(HOLD=$H KARO_GUARD_BUILD_SECS=1 run linkslow v13 2>/dev/null)
building "$W/target" && took=bounded || took="waited for its rebuild"
check "link failure, slow rebuild: inside the limit" "$took" bounded
check "link failure, slow rebuild: the last good runs" "$out" "v10 PreToolUse"
[ ! -e "$W/target/guard.failed" ] && ok || bad "link failure, slow rebuild: not stamped failed"
await_calls 7; check "link failure, slow rebuild: two builds" "$(calls)" 7
touch "$H"; settle; rm -f "$H"  # ...and not cut (451 T452): the healed rebuild finished detached, and the next call runs it
check "link failure, slow rebuild: finished detached, the next call runs it" "$(run broken v14 2>/dev/null)" "v13 PreToolUse"
touch_sources
err=$(SLOW_SECS=3 KARO_GUARD_BUILD_SECS=1 KARO_GUARD_PRINT_FRESH=1 run slowok v13 2>&1 >/dev/null)
check "print-fresh: a build at its limit said" "$err" "its build did not finish inside the 1 s limit; run again and it carries on"
settle
# ...ONCE A SOURCE CHANGE, not once a call: a heal whose rebuild is cut and leaves the link broken is not tried again until the sources
# move - the second call's failed link is stamped, the third builds nothing (without the mark: two builds a call, the limit each time)
rm -f "$W/target/guard.failed"; seed_bad; touch_sources; : > "$CALLS"
# (the rebuild cut as a hung build is, KARO_GUARD_DETACHED_SECS, the one cut left (451 T452): the fake's exit 124)
for _ in 1 2 3; do KARO_GUARD_BUILD_SECS=1 run linkloop v15 >/dev/null 2>&1; settle; done
check "link failure, heal that never takes: three builds over three calls" "$(calls)" 3
[ -e "$W/target/guard.failed" ] && ok || bad "link failure, heal that never takes: stamped failed"
grep -q "its heal was tried since the sources last changed: stamped failed" "$W/target/build.log" && ok || bad "link failure, heal that never takes: said [$(cat "$W/target/build.log")]"
# ...cargo's lock of tool/ held (a gate build in the profile) to the limit: nothing dropped, the call inside its own limit, not stamped.
# "Inside its limit" is the heal still waiting (the build holding guard.lock) when the call returned, not a clock: the 2.5 s bound on a
# 1 s limit went red under bursty load 1 of 24 in each copy ('got [waited 2.72]', 474 T49). The heal's ceiling (4 s) is the margin a
# loaded call's return has over its 0.3 s limit, and the first build's link failure over its start
rm -f "$W/target/guard.failed" "$W/target/guard.healed"; seed_bad; touch_sources
exec 7> "$TD/.cargo-lock"; flock 7
KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_DETACHED_SECS=4 run linkonce v16 >/dev/null 2>&1
building "$W/target" && took=bounded || took="waited for the heal"
settle; exec 7>&-
check "link failure, cargo's lock held: inside the limit" "$took" bounded
[ -e "$TD/deps/libkaro_guard-0bad.rlib" ] && ok || bad "link failure, cargo's lock held: nothing dropped"
[ ! -e "$W/target/guard.failed" ] && ok || bad "link failure, cargo's lock held: not stamped failed"
grep -q "cargo's lock of tool/ stayed held to the limit: dropped nothing" "$W/target/build.log" && ok || bad "link failure, cargo's lock held: said [$(cat "$W/target/build.log")]"
# ...held past the call's limit but let go before the detached build's ceiling (451 T452): the heal waits it out and links - the lock
# the test holds on fd 7, which the detached build inherits, is closed there, or it would wait on itself to the ceiling
rm -f "$W/target/guard.healed"; seed_bad; touch_sources
exec 7> "$TD/.cargo-lock"; flock 7
KARO_GUARD_BUILD_SECS=0.5 run linkonce v16b >/dev/null 2>&1
building "$W/target" && took=bounded || took="waited for the heal"
exec 7>&-; settle
check "link failure, cargo's lock let go after the call: the call inside its limit" "$took" bounded
check "link failure, cargo's lock let go after the call: healed detached, the next call runs it" "$(run broken v16c 2>/dev/null)" "v16b PreToolUse"
[ ! -e "$TD/deps/libkaro_guard-0bad.rlib" ] && ok || bad "link failure, cargo's lock let go after the call: the bad rlib dropped"
# PRINT-FRESH WAITS ON ANOTHER CALL'S BUILD: a lock held a moment is waited for and the binary then named; held past the limit, said so
NT="$W/none"; mkdir -p "$NT"; ( exec 8> "$NT/guard.lock"; flock 8; sleep 1 ) & sleep 0.2
check "print-fresh: a lock held a moment is waited for, then built and named" "$(KARO_GUARD_TARGET="$NT" KARO_GUARD_BUILD_SECS=10 KARO_GUARD_PRINT_FRESH=1 run ok v17 2>/dev/null)" "$NT/karo-guard.good"
wait
touch_sources; exec 8> "$NT/guard.lock"; flock 8
err=$(KARO_GUARD_TARGET="$NT" KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_PRINT_FRESH=1 run ok v18 2>&1 >/dev/null)
exec 8>&-
check "print-fresh: a lock held past the limit said" "$err" "another call's build held the lock past the 0.3 s limit; run again"

# 6g. A BUILD PAST THE LIMIT IS NOT CUT (451 T452): the wrapper's `timeout` cut its own build at the limit, and T336 measured a cut build
# breaking the next link 16 of 31 times (docs/process/POOL_TREE_PREWARMED/measurements/2026-11-26/prewarm-link/). A call whose build outlasts its limit runs the last
# good binary at the limit, as before; the build finishes detached under guard.lock, and the next call runs what it built
touch_sources; check "past the limit: a good binary first" "$(run ok v19)" "v19 PreToolUse"
# (the build held to an event, HOLD=$H, and each call's return read from the lock it still holds - no clock, 474 T49)
touch_sources; : > "$CALLS"
out=$(HOLD=$H KARO_GUARD_BUILD_SECS=0.3 run slowok v20 2>/dev/null)
building "$W/target" && gone=bounded || gone="waited for its build"
check "past the limit: the call returns at its limit, its build still running" "$gone" bounded
check "past the limit: the last good runs" "$out" "v19 PreToolUse"
await_calls 1
# (its limit past the held build's 60 s: a call that waited on the lock would see the build end)
out=$(KARO_GUARD_BUILD_SECS=90 run ok v21 2>/dev/null)
building "$W/target" && gone=fast || gone=waited
check "past the limit, a second call mid-build: no wait, no second build, the last good runs" "$out:$gone:$(calls)" "v19 PreToolUse:fast:1"
touch "$H"; settle; rm -f "$H"
check "past the limit: not cut - the next call runs what it built" "$(run ok v22)" "v20 PreToolUse"
check "past the limit: one build in all" "$(calls)" 1
# ...A SOURCE EDITED WHILE IT RAN is newer than what it built: the result is stamped at the build's start, so the next call builds again.
# The edit lands once the fake cargo has run (its call counted, so the start stamped) and before the held build ends - events, not the
# 1 s sleep against a 0.2 s limit that let a loaded build start after the edit, 1 of 24 each under bursty load (474 T49)
touch_sources; HOLD=$H KARO_GUARD_BUILD_SECS=0.2 run slowok v23 > /dev/null 2>&1; await_calls 2; touch_sources; touch "$H"; settle; rm -f "$H"
check "edited mid-build: the next call builds again" "$(run ok v24):$(calls)" "v24 PreToolUse:3"
touch_sources; HOLD=$H KARO_GUARD_BUILD_SECS=0.2 run slowbroken v25 > /dev/null 2>&1; await_calls 4; touch_sources; touch "$H"; settle; rm -f "$H"
check "edited mid-build, the build failed: the next call builds again" "$(run ok v26):$(calls)" "v26 PreToolUse:5"
# ...the ceiling is never under the call's own limit: a caller that waits longer (`make builder-tree`'s 1800 s) is not cut at it
touch_sources
check "a ceiling under the call's limit: the call's limit stands" "$(SLOW_SECS=1 KARO_GUARD_BUILD_SECS=5 KARO_GUARD_DETACHED_SECS=0.3 run slowok v27)" "v27 PreToolUse"

# 6h. ONLY A HUNG BUILD IS CUT (527 T73): the limit counted the wait for a compiler token with the build, so on 2026-12-25 builds that
# had waited most of 600 s were cut a minute or two into their work, or never started. Catches: a clock that runs while the build waits
touch_sources; SL="$W/slots"; mkdir -p "$SL"; : > "$CALLS"
hold_lock "$SL/token-0"
KARO_BUILD_SLOT_DIR="$SL" KARO_BUILD_TOKENS=1 KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_DETACHED_SECS=1 run ok v28 > /dev/null 2>&1
sleep 2.5  # past the limit, the token still held
check "hung limit: a build waiting for its token is still there past the limit, cargo not started" "$(building "$W/target" && echo waiting):$(calls)" "waiting:0"
let_go; settle
check "hung limit: the wait not counted, the build made once its token came" "$(run broken v28b 2>/dev/null):$(calls)" "v28 PreToolUse:1"
# ...THE WATCHERS THEMSELVES, ON VALUES (S1799): the script's own functions with a stood-in `sleep`, `kill` and clock, the files real. A
# real build of 4 s against a 2 s limit stood here and went red at load (2026-12-25): its 0.2 s writes came up to 2.8 s apart
watcher() { sed -n "/^looks() {/p; /^$1() {/,/^}/p" "$T/scripts/hooks/karo-guard.sh"; }
# watched <hung_watch|run_watch> <looks in all> <looks that see life> [<look a 900 s stall falls on>]: `cut at <look>` or `not cut`, a 600 s limit
watched() (
  TARGET="$W/watched" OUT=tool LOG="$W/watched/log" KARO_GUARD_RUN_GONE_SECS=600; rm -rf "$TARGET"; mkdir -p "$TARGET/tool"; touch -d '-1 hour' "$TARGET/tool"
  end=$2 life=" $3 " stall=${4:-0} look=0; unset EPOCHREALTIME; EPOCHREALTIME=1000; . <(watcher "$1")
  sleep() {
    look=$((look+1)); EPOCHREALTIME=$((EPOCHREALTIME+${1%.*})); echo 7.7 > "$TARGET/guard.run"
    [ ! -e "$TARGET/tool/part" ] || { rm "$TARGET/tool/part"; touch -d '-1 hour' "$TARGET/tool"; }
    [ "$look" -le "$end" ] || { echo "not cut"; exit; }
    case $life in *" $look "*) touch -d '+1 hour' "$TARGET/tool/part"; alive=7.7 ;; *) alive= ;; esac
    [ "$look" != "$stall" ] || EPOCHREALTIME=$((EPOCHREALTIME+900))
  }
  kill() { [ "$1" = -0 ] || echo "cut at $look"; }; pkill() { echo "cut at $look"; }; ps() { echo $$; }; run_id() { echo "$alive"; }
  "$1" 7 600 "$TARGET/cut"
)
# Catches: a limit on the build's whole length; a watcher that never cuts, or cuts early; one that takes a stall of the machine for a hang
check "hung limit: a slow build that writes files is not cut" "$(watched hung_watch 90 "39 78")" "not cut"
check "hung limit: a build is cut at its limit of looks that saw no write, 40 of 15 s" "$(watched hung_watch 50 "3")" "cut at 43"
check "hung limit: a stall of the machine is one look, not the limit" "$(watched hung_watch 30 "3" 10)" "not cut"
check "its run: a build is ended at its limit of looks that saw no run, 120 of 5 s" "$(watched run_watch 130 "3")" "cut at 123"
check "its run: a stall of the machine is one look, not the limit" "$(watched run_watch 30 "3" 10)" "not cut"
# ...one that writes nothing is ended, its cargo with it, said, and not stamped failed: the next call builds again
touch_sources; rm -f "$CALLS.pid" "$W/target/guard.failed"; KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_DETACHED_SECS=1 run hung v30 > /dev/null 2>&1; settle
hung=$(cat "$CALLS.pid" 2>/dev/null)
[ -n "$hung" ] && ! kill -0 "$hung" 2>/dev/null && ok || bad "hung limit: the hung cargo ended [$hung]"
grep -q "the build was cut: it wrote no file for 1 s" "$W/target/build.log" && ok || bad "hung limit: said [$(cat "$W/target/build.log")]"
[ ! -e "$W/target/guard.failed" ] && ok || bad "hung limit: not stamped failed"
check "hung limit: the next call builds again" "$(run ok v31)" "v31 PreToolUse"

# 6h1. A BUILD ENDS WITH THE RUN IT WAS MADE FOR (527 T01): 522 T33's build still stood in line for a token 22 minutes after its run was
# dead. A run here is a process of this test's own (`sleep`), named on the call, its two minutes turned down. Catches: a build that
# watches no run, one ended under a living run or one that took it over, and one a call of no run asked for ended with another's
ended() { local n=0; while building "$W/target" && [ "$n" -lt 600 ]; do sleep 0.05; n=$((n+1)); done; ! building "$W/target"; }
for_run() { KARO_BUILD_SLOT_DIR="$SL" KARO_BUILD_TOKENS=1 KARO_GUARD_BUILD_SECS=0.3 KARO_GUARD_RUN_GONE_SECS=1 KARO_GUARD_RUN=$1 run "$2" "$3" > /dev/null 2>&1; }
gone_said() { grep -c "the run it was made for has been gone for 1 s" "$W/target/build.log"; }
end_run() { kill "$1"; wait "$1" 2>/dev/null; }
# (the token held here to an end of this case's own: hold_lock lets go by itself at 20 s)
exec 8> "$SL/token-0"; flock 8
touch_sources; : > "$CALLS"
sleep 60 8>&- & run1=$!; for_run "$run1" ok v32 8>&-; sleep 2
check "its run: a build in line for its token goes on while the run lives" "$(building "$W/target" && echo waiting):$(gone_said)" "waiting:0"
sleep 60 8>&- & run2=$!; for_run "$run2" ok v32 8>&-; end_run "$run1"; sleep 2
check "its run: a second run takes the build over from the first, gone" "$(building "$W/target" && echo waiting):$(gone_said)" "waiting:0"
end_run "$run2"
ended && ok || bad "its run: a build in line for its token ends once its run is gone"
check "its run: ...cargo never started, and said" "$(calls):$(gone_said)" "0:1"
[ ! -e "$W/target/guard.failed" ] && ok || bad "its run: not stamped failed"
exec 8>&-; settle
check "its run: the next call builds again" "$(run ok v33):$(calls)" "v33 PreToolUse:1"
# ...one that compiles is ended with its cargo
touch_sources; : > "$CALLS"; rm -f "$CALLS.pid"; sleep 60 & run1=$!; for_run "$run1" hung v34; await_calls 1; end_run "$run1"
ended && ok || bad "its run: a build that compiles ends once its run is gone"
settle; hung=$(cat "$CALLS.pid" 2>/dev/null)
[ -n "$hung" ] && ! kill -0 "$hung" 2>/dev/null && ok || bad "its run: its cargo ended with it [$hung]"
# ...a call that names no run wants the build too: it is left to finish
touch_sources; : > "$CALLS"; sleep 60 & run1=$!; HOLD=$H for_run "$run1" slowok v35; run ok v35b > /dev/null 2>&1 & other=$!
n=0; while [ -e "$W/target/guard.run" ] && [ "$n" -lt 600 ]; do sleep 0.05; n=$((n+1)); done
end_run "$run1"; sleep 2
check "its run: a build a call of no run asked for goes on" "$(building "$W/target" && echo building):$(gone_said)" "building:0"
touch "$H"; wait "$other"; settle; rm -f "$H"
check "its run: ...and the next call runs what it built" "$(run broken v35c 2>/dev/null):$(calls)" "v35 PreToolUse:1"
# ...the runs of suites name themselves, and a suite run by hand is found: here the outermost is this one
for f in scripts/make/hooks-test.mk tests/hooks/hookrun.sh; do grep -Eq 'KARO_GUARD_RUN=\$+ .*KARO_GUARD_PRINT_FRESH=1' "$ROOT/$f" && ok || bad "its run: $f names its run"; done
grep -q 'KARO_GUARD_RUN=\$\$ .*deps --check' "$ROOT/scripts/gates/static-run.sh" && ok || bad "its run: static-run.sh names its run"
by=$(unset KARO_SUITE_BUILD; TOOLS_REAL=; tools_cargo() { :; }; tools_at() { :; }; tools_clone_of() { TOOLS_CLONE=; }; tools_builder_tree() { false; }; tools_newest() { false; }
  . "$ROOT/scripts/hooks/lib/suite-build.sh"; suite_kept "$W" karo-guard "$W/suite.stamp" "" "$T/rust"; echo "$SUITE_BY")
case $by in "$$".[0-9]*) ok ;; *) bad "its run: a suite run by hand is named by its pid and start [$by, this one $$]" ;; esac

# 6h. A HOOK'S CALL BESIDE A GOOD BINARY DOES NOT WAIT FOR ITS BUILD (462 T573; the GM 2026-11-28: "Waiting 45 seconds for a 63-second
# compilation seems like the worst of both worlds"): a hook's call waited 45 s on a 67.9 s build and then ran the last good binary. A call
# the launcher marks (KARO_GUARD_HOOK=1) with a good binary runs it at once, the build left detached and said so in build.log by the
# wait the wrapper names (read from it here, never a second copy of the number); with NO good binary, with KARO_GUARD_BUILD_SECS set, as a
# print-fresh call, or unmarked (a suite, a make target), it waits as before. Judged by WHICH binary answers, never by the clock.
settle; rm -f "$W/target/guard.failed" "$W/target/guard.healed"
hook() { KARO_GUARD_HOOK=1 run "$@"; }
stale_secs=$(grep -o 'KARO_GUARD_STALE_SECS:-[0-9.]*' "$ROOT/scripts/hooks/karo-guard.sh" | head -1 | cut -d- -f2)
slow=$(awk -v s="${stale_secs:-0}" 'BEGIN { print s + 1 }')  # a build one second longer than the hook's wait
touch_sources; check "hook: a good binary first" "$(run ok h0)" "h0 PreToolUse"
touch_sources; : > "$CALLS"
check "hook, a good binary, a build longer than its wait: the last good runs (the wrapper's KARO_GUARD_STALE_SECS, not the 45 s)" "$(SLOW_SECS=$slow hook slowok h1 2>/dev/null)" "h0 PreToolUse"
grep -q "passed this call's ${stale_secs:-?} s limit; it carries on detached" "$W/target/build.log" && ok || bad "hook: the build left detached said, with the hook's wait [$(cat "$W/target/build.log")]"
await_calls 1; settle
check "hook: not cut - the next call runs what it built, with no second build" "$(hook broken hx 2>/dev/null):$(calls)" "h1 PreToolUse:1"
touch_sources
check "hook, the knob raised past the build: the new build runs on the same call" "$(KARO_GUARD_STALE_SECS=30 hook ok h2)" "h2 PreToolUse"
touch_sources
check "hook, KARO_GUARD_BUILD_SECS set: it is the wait" "$(SLOW_SECS=0.5 KARO_GUARD_BUILD_SECS=30 hook slowok h3 2>/dev/null)" "h3 PreToolUse"
touch_sources
check "not a hook's call (a suite, a make target): waits as before" "$(SLOW_SECS=0.5 run slowok h4 2>/dev/null)" "h4 PreToolUse"
touch_sources
check "hook's mark on a print-fresh call: waits as before, the new build named" "$(SLOW_SECS=0.5 KARO_GUARD_PRINT_FRESH=1 hook slowok h5 2>/dev/null)" "$GOOD"
# 6h2. A HOOK'S CALL WITH NO GOOD BINARY DOES NOT WAIT EITHER (467 T27): the only hook that meets none is a fresh container's (its
# ~/.cache wiped; 2026-11-28 13:16Z the one on record), whose build from nothing passed the 45 s at load (451 T286: load 56) and
# whose every other call meanwhile went through unguarded anyway - the wait bought the guards on one call at most. So it goes through
# at once with D7's notice, saying the build runs, and the call after the build ends runs what it built.
# NO CLOCK IN THIS CASE (474 T48, 469 T14's pattern): "at once" is read from the limit the call itself wrote to build.log - the hook's
# KARO_GUARD_STALE_SECS, not the 45 s - and "its build left running" from the held build still holding the lock when the call returned.
# Its calibrated bound (3x the slowest of three unlocked calls, floor 1 s) went red in lane-97's gate, 2026-12-02 ("got
# [waited:building]"): this call also starts a detached bash and writes the gate's guard-log entry, which a loaded host outran
HT="$W/hook-none"
out=$(KARO_GUARD_TARGET="$HT" HOLD=$H hook slowok h6 2>/dev/null)
building "$HT" && held=building || held=ended
waited=$(grep -o "passed this call's [0-9.]* s limit" "$HT/build.log" 2>/dev/null | head -1)
check "hook, none ever built: through at once (the hook's ${stale_secs:-?} s limit), its build left running" "$waited:$held" "passed this call's ${stale_secs:-?} s limit:building"
case "$out" in *"went through unguarded"*"its build is running"*) ok ;; *) bad "hook, none ever built: the notice says the build runs [$out]" ;; esac
[ ! -e "$HT/guard.failed" ] && ok || bad "hook, none ever built: a build left running is not stamped failed"
touch "$H"; settle; rm -f "$H"
check "hook, none ever built: the call after the build runs what it built" "$(KARO_GUARD_TARGET="$HT" hook broken hx 2>/dev/null)" "h6 PreToolUse"
# ...and the mark goes no further than the wrapper: the guard binary, and a suite it starts, are no hook's call
printf '#!/usr/bin/env bash\necho "mark [${KARO_GUARD_HOOK:-}]"\n' > "$HT/karo-guard.good"
check "hook: the mark is not handed on to the binary" "$(KARO_GUARD_TARGET="$HT" hook ok h7)" "mark []"
# ...while a suite's call of one guard is told to the binary, which then asks a project's listed guards for this tree's own code (F532.T62);
# a hook's call is not, so none builds there. Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
printf '#!/usr/bin/env bash\necho "suite [${KARO_LISTED_SUITE:-}]"\n' > "$HT/karo-guard.good"
only() { KARO_GUARD_TARGET="$HT" "$T/scripts/hooks/karo-guard.sh" --only x-hooks PreToolUse < /dev/null 2>/dev/null; }
check "a suite's call of one guard is marked, a hook's is not" "$(only):$(KARO_GUARD_HOOK=1 only):$(KARO_GUARD_TARGET="$HT" hook ok h7)" "suite [1]:suite []:suite []"

settle; rm -f "$W/target/guard.failed" "$W/target/guard.healed"  # (the sections above may leave a stamp or a build in flight)

# 6h3. A BUILD THAT FAILED BEFORE THE CONTAINER'S SETUP FINISHED IS TRIED AGAIN AFTER IT (467 T27): a fresh container's first hook
# builds while SessionStart's setup entry is still installing the toolchain, so the build fails for want of cargo or rust-lld and is
# stamped failed; the sources then never move, and every call went through unguarded (2026-11-28 13:16Z to 13:19Z, 32 entries, until a
# hand `rm guard.failed`). The setup's stamp newer than guard.failed makes the guard stale again - once: a build that fails after it stays failed
PT="$W/provision"; rm -rf "$W/setup"
KARO_GUARD_TARGET="$PT" run broken p0 > /dev/null 2>&1
[ -e "$PT/guard.failed" ] && ok || bad "provision: the build before setup stamped failed"
sleep 0.01; mkdir -p "$W/setup"; touch "$W/setup/karo-dev-env.stamp"
check "provision: setup finished after the failed build - built again and run (the setup stamp in karo-guard.sh's stale)" "$(KARO_GUARD_TARGET="$PT" run ok p1 2>/dev/null)" "p1 PreToolUse"
PT2="$W/provision2"; : > "$CALLS"
KARO_GUARD_TARGET="$PT2" run broken p2 > /dev/null 2>&1
KARO_GUARD_TARGET="$PT2" run ok p3 > /dev/null 2>&1
check "provision: a build failed after setup finished is not tried again" "$(calls)" 1
rm -rf "$W/setup"

# 6i. THE TOOLS FROM DEVELOP (feature 464 T62, lib/tool-source.sh): a HOOK's call, with develop's tools on and a good guard there,
# runs THAT guard and builds nothing here; with the tools off, or no good guard yet, its own as before; a call that asks for this
# tree's build (unmarked, print-fresh, a build limit set) is never redirected
TD="$W/tools"; mkdir -p "$TD/good"
printf '#!/usr/bin/env bash\ncat > /dev/null; echo "develop $*"\n' > "$TD/good/karo-guard"; chmod +x "$TD/good/karo-guard"
touch_sources; run ok d0 > /dev/null; : > "$CALLS"
check "tools off: a hook's call runs its own guard" "$(KARO_TOOLS_DIR="$TD" hook ok d1)" "d0 PreToolUse"
# the tools' tree in the new shape (476 T58): the coordinator's tree under a checkout's .worktrees/, its `.git` a file naming its git
# directory (feature 463 T073, D2) - read as a directory, every hook ran its own guard there
CO="$W/co/.worktrees/coordinator"
echo "$W/co/.worktrees/gone" > "$TD/on"
check "tools on for a tree that is gone: a hook's call runs its own" "$(KARO_TOOLS_DIR="$TD" hook ok d1b)" "d0 PreToolUse"
mkdir -p "$W/co/.git/worktrees/coordinator" "$CO"; printf 'gitdir: %s\n' "$W/co/.git/worktrees/coordinator" > "$CO/.git"; echo "$CO" > "$TD/on"
# a good build made from ANOTHER tree's develop is not served (463 T147: 'on' taken at the layout cutover while 'good' was built
# before it put every hook on a guard that did not know the new layout); the build's `clone` stamp names where it came from
echo "$W/co/.worktrees/old" > "$TD/good/clone"
check "tools on, the good build another tree's: a hook's call runs its own" "$(KARO_TOOLS_DIR="$TD" hook ok d1c)" "d0 PreToolUse"
echo "$CO" > "$TD/good/clone"; settle; touch_sources; : > "$CALLS"
check "tools on: a hook's call runs develop's guard" "$(KARO_TOOLS_DIR="$TD" hook ok d2)" "develop PreToolUse"
check "tools on: and builds nothing here" "$(calls)" 0
check "tools on: an unmarked call (a suite, a make target) runs this tree's" "$(KARO_TOOLS_DIR="$TD" run ok d3)" "d3 PreToolUse"
check "tools on: a print-fresh call names this tree's" "$(KARO_TOOLS_DIR="$TD" KARO_GUARD_PRINT_FRESH=1 hook ok d4)" "$GOOD"
# 6i2. THE OWED LIST'S COMMANDS RUN THE HOOKS' GUARD (477 T357): `make owe`, `owed`, `owed-done` and `promise-ruled` reach this
# launcher unmarked, so in the coordinator's tree each staging move touching rust/guard rebuilt its guard first (owe 47.6 s, owed-done
# 23.1 s, one build 136 s of which a 79 s slot wait, 2026-12-10) while the hooks that read the list run develop's. An `--escalation`
# call runs develop's guard where a hook's would, builds nothing here, and never reads its stdin; a crash (a panic's 101, an exec
# failure or a signal) falls to this tree's; a refusal's exit (1, 2) is develop's answer; a call with a build limit or a seam is this tree's
esc() { BUILD=$1 VERSION=$2 "$T/scripts/hooks/karo-guard.sh" --escalation owed "$T" < /dev/null; }
touch_sources; : > "$CALLS"
check "tools on: an escalation call runs develop's guard" "$(KARO_TOOLS_DIR="$TD" esc ok e1)" "develop --escalation owed $T"
check "tools on: an escalation call builds nothing here" "$(calls)" 0
check "tools on: an escalation call with a build limit runs this tree's" "$(KARO_TOOLS_DIR="$TD" KARO_GUARD_BUILD_SECS=45 esc ok e2)" "e2 --escalation owed $T"
touch_sources
check "tools off: an escalation call runs this tree's" "$(esc ok e3)" "e3 --escalation owed $T"
cp "$TD/good/karo-guard" "$W/develop-guard"
printf '#!/usr/bin/env bash\necho "develop refuses" >&2; exit 1\n' > "$TD/good/karo-guard"
check "develop's guard refuses an escalation call: its answer stands" "$(KARO_TOOLS_DIR="$TD" esc ok e4 2>&1)" "develop refuses"
check "develop's guard refuses an escalation call: its exit stands" "$(KARO_TOOLS_DIR="$TD" esc ok e4 >/dev/null 2>&1; echo $?)" 1
printf '#!/usr/bin/env bash\necho "thread main panicked" >&2; exit 101\n' > "$TD/good/karo-guard"
check "develop's guard crashes on an escalation call: this tree's answers" "$(KARO_TOOLS_DIR="$TD" esc ok e5 2>/dev/null)" "e3 --escalation owed $T"
mv "$W/develop-guard" "$TD/good/karo-guard"
# 6i3. THE OTHER COMMANDS ON THE HOOKS' STATE RUN THE HOOKS' GUARD TOO (477 T361): `make guard-edit` and `context-ok` (permit grant),
# `builder-status`, the by-hand sweeps (`scratch-sweep`, `cache-clean`, `disk-audit`, `disk-sweep`) and the
# agent-stall and finished-run paths write or read what hooks read and write, so each runs develop's guard as `--escalation` does,
# building nothing here; a command that asks for this tree's own guard - the disk floor's first build (451 T286) and the land's
# sweeps after it, the message store, deps, trace, bench, --version - stays this tree's
unm() { local v=$1; shift; BUILD=ok VERSION=$v "$T/scripts/hooks/karo-guard.sh" "$@" < /dev/null; }
touch_sources; : > "$CALLS"
for c in "permit grant $T/Makefile why" "--builder-status $T/t.jsonl" "--scratch-sweep now" \
  "--scratch-sweep dry" "--scratch-sweep cache" "--scratch-sweep cache-dry" "--scratch-sweep audit" "--scratch-sweep hourly" "--agent-stall pending $T" \
  "--finished-run live $T"; do
  # shellcheck disable=SC2086 # (each command's words, split on purpose)
  check "tools on: $c runs develop's guard" "$(KARO_TOOLS_DIR="$TD" unm u1 $c)" "develop $c"
done
check "tools on: those commands build nothing here" "$(calls)" 0
for c in "--scratch-sweep floor" "--scratch-sweep trees" "--scratch-sweep landed 477" "messages check a b" "deps --own f" \
  "trace fresh g" "bench" "--version" "permit check f"; do
  touch_sources
  # shellcheck disable=SC2086
  check "tools on: $c runs this tree's" "$(KARO_TOOLS_DIR="$TD" unm u2 $c 2>/dev/null)" "u2 $c"
done
touch_sources; run ok d3 > /dev/null  # (this tree's build as the cases below find it)
mv "$TD/good" "$TD/none"
check "tools on, no good build yet: a hook's call runs its own" "$(KARO_TOOLS_DIR="$TD" hook ok d5)" "d3 PreToolUse"
settle
# 6j. ONE BAD PROMOTION CANNOT LOCK EVERY SESSION OUT (477 T45; the GM 2026-12-07 asked the hooks onto develop "until it gets reviewed
# later"): develop's guard runs, and where it CRASHES (an exit but 0, a pass, or 2, a block: a panic's 101, a signal's 128+n, an exec
# failure's 126) another kept guard answers, else main's copy - this tree's own guard, as it stands -, given the same input, and the
# crash is written to the guard log. A develop whose last tools build FAILED (`failed`, stamped by lib/tool-refresh.sh) leaves the last good one
mv "$TD/none" "$TD/good"; run ok j0 > /dev/null
printf '#!/usr/bin/env bash\nprintf "main %%s|%%s" "$*" "$(cat)"\n' > "$W/target/karo-guard.good"  # main's copy, showing the input it got
printf '#!/usr/bin/env bash\ncat > /dev/null; echo "thread main panicked at guards.rs" >&2; exit 101\n' > "$TD/good/karo-guard"
check "develop's guard crashes: main's copy answers, given the same input" "$(KARO_TOOLS_DIR="$TD" hook ok j1 2>/dev/null)" "main PreToolUse|$IN"
check "develop's guard crashes: the call's exit is main's" "$(KARO_TOOLS_DIR="$TD" hook ok j1 >/dev/null 2>&1; echo $?)" 0
log=$(cat "$W/log"/*.json 2>/dev/null)
case "$log" in *'"event": "develop-crashed"'*'exit 101'*|*'exit 101'*'"event": "develop-crashed"'*) ok ;; *) bad "develop's guard crashes: a guard-log entry naming its exit [$log]" ;; esac
printf '#!/usr/bin/env bash\ncat > /dev/null; kill -SEGV $$\n' > "$TD/good/karo-guard"
check "develop's guard killed by a signal: main's copy answers" "$(KARO_TOOLS_DIR="$TD" hook ok j2 2>/dev/null)" "main PreToolUse|$IN"
# Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes: a guard past its memory bound (exit 97) is asked again through no copy, said and logged
# (S1833: on 2026-12-26 the second copy took 6.4 GB after the first's 5.2)
past() { # <label> <out>
  case "$2" in *'"additionalContext"'*"passed their memory bound"*) ok ;; *) bad "$1: the notice [$2]" ;; esac
  case "$2" in *"main PreToolUse"*) bad "$1: another copy was asked [$2]" ;; *) ok ;; esac
  case "$(cat "$W/log"/*.json 2>/dev/null)" in *'"event": "past-bound"'*) ok ;; *) bad "$1: a guard-log entry" ;; esac
  rm -f "$W/log"/*.json
}
printf '#!/usr/bin/env bash\ncat > /dev/null; exit 97\n' > "$TD/good/karo-guard"; rm -f "$W/log"/*.json
past "develop's guard past its bound" "$(KARO_TOOLS_DIR="$TD" hook ok j2b 2>/dev/null)"
past "the kept dispatcher's guard past its bound" "$(KARO_GUARD_PAST_BOUND=1 KARO_TOOLS_DIR="$TD" hook ok j2c 2>/dev/null)"
printf '#!/usr/bin/env bash\ncat > /dev/null; exit 101\n' > "$TD/good/karo-guard"
cp "$W/target/karo-guard.good" "$W/target/aside"; printf '#!/usr/bin/env bash\ncat > /dev/null; exit 97\n' > "$W/target/karo-guard.good"
past "the guard asked after a crash past its bound" "$(KARO_TOOLS_DIR="$TD" hook ok j2d 2>/dev/null)"
cat "$W/target/aside" > "$W/target/karo-guard.good"; rm "$W/target/aside"
# ...a block (exit 2) and a pass (exit 0) are develop's answers, never a crash: passed through, main's copy not asked
printf '#!/usr/bin/env bash\ncat > /dev/null; echo "develop blocks"; echo "refused" >&2; exit 2\n' > "$TD/good/karo-guard"
check "develop's guard blocks: its answer stands" "$(KARO_TOOLS_DIR="$TD" hook ok j3 2>/dev/null)" "develop blocks"
check "develop's guard blocks: exit 2 passed through" "$(KARO_TOOLS_DIR="$TD" hook ok j3 >/dev/null 2>&1; echo $?)" 2
check "develop's guard blocks: its stderr passed through" "$(KARO_TOOLS_DIR="$TD" hook ok j3 2>&1 >/dev/null)" "refused"
printf '#!/usr/bin/env bash\nprintf "develop %%s|%%s" "$*" "$(cat)"\n' > "$TD/good/karo-guard"
check "develop's guard passes: its answer stands, given the whole input" "$(KARO_TOOLS_DIR="$TD" hook ok j4 2>/dev/null)" "develop PreToolUse|$IN"
# ...A BROKEN DEVELOP BUILD: its sha stamped `failed` (the good build an older develop's), the good build answers on, and none is built
echo 0123abcd > "$TD/failed"; before=$(calls); touch_sources
check "develop's last build failed: the last good guard answers" "$(KARO_TOOLS_DIR="$TD" hook ok j5 2>/dev/null)" "develop PreToolUse|$IN"
settle; check "develop's last build failed: this tree compiles none for it" "$(calls)" "$before"
rm "$TD/failed"
# ...a crash with an older kept guard beside it and none of this tree's own: that one answers
mkdir -p "$TD/good.0ld"; printf '#!/usr/bin/env bash\nprintf "older %%s|%%s" "$*" "$(cat)"\n' > "$TD/good.0ld/karo-guard"; chmod +x "$TD/good.0ld/karo-guard"
mv "$W/target/karo-guard.good" "$W/target/aside"; cp "$TD/good/karo-guard" "$TD/whole"; printf '#!/usr/bin/env bash\ncat > /dev/null; exit 101\n' > "$TD/good/karo-guard"
check "develop's guard crashes, an older one kept: that one answers" "$(KARO_TOOLS_DIR="$TD" hook ok j5b 2>/dev/null)" "older PreToolUse|$IN"
settle; check "...and no guard is compiled for it" "$(calls)" "$before"
cat "$TD/whole" > "$TD/good/karo-guard"; rm -r "$TD/good.0ld" "$TD/whole"; mv "$W/target/aside" "$W/target/karo-guard.good"
check "develop's next build passed: develop's guard again" "$(KARO_TOOLS_DIR="$TD" hook ok j6 2>/dev/null)" "develop PreToolUse|$IN"
# ...ITS STDIN A SOCKET, AS THE HARNESS GIVES IT (477 T76): `$(< /dev/stdin)` opens /dev/stdin, which a socket refuses (ENXIO, "No
# such device or address"), so from main's 396b745741 (2026-12-07 04:10Z) every hook handed develop's guard an empty input and it
# passed - no guard ran, no check pass, event or check state was written (the spec-cycles' 5 spec-fidelity passes unlogged, so
# `make ledger-owed` listed none). The input is read from fd 0 itself; perl's socketpair stands in for the harness's socket
sockin() { perl -MSocket -e 'socketpair(my $p, my $c, AF_UNIX, SOCK_STREAM, PF_UNSPEC) or die "socketpair: $!"; my $pid = fork // die "fork: $!"; if (!$pid) { close $p; open(STDIN, "<&", $c) or die "dup: $!"; close $c; exec @ARGV or die "exec: $!" } close $c; local $/; my $in = <STDIN>; syswrite($p, $in) if length $in; shutdown($p, 1); waitpid($pid, 0); exit($? >> 8)' "$@"; }
check "develop's guard, its stdin a socket: given the whole input" "$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TD" KARO_GUARD_HOOK=1 BUILD=ok VERSION=j7 sockin "$T/scripts/hooks/karo-guard.sh" PreToolUse 2>/dev/null)" "develop PreToolUse|$IN"
check "develop's guard, its stdin a socket: nothing said on stderr" "$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TD" KARO_GUARD_HOOK=1 BUILD=ok VERSION=j7 sockin "$T/scripts/hooks/karo-guard.sh" PreToolUse 2>&1 >/dev/null)" ""
mv "$TD/good" "$TD/none"; settle
# 6g. THE STALENESS WALK IS ONE `find` (451 T439): the bash walk of rust/guard/** (449 paths, 8.8 ms a call in place, 2026-11-27) is
# one `find -newer -print -quit` (4.1 ms less); a `find` on PATH that records each call and its exit stands in front of the real one.
# A fresh call asks it once and it succeeds (no start path missing: `.cargo/config.toml` is absent here); an edit of a nested source,
# a file added and a file removed each still rebuild; a `find` that fails falls back to the bash walk, never to "fresh"
FB="$W/findbin"; mkdir -p "$FB"; REALFIND=$(command -v find)
printf '#!/bin/sh\n[ -n "$FIND_FAIL" ] && { echo "find: broken" >&2; exit 1; }\n"%s" "$@"; rc=$?\necho "find $rc" >> "%s"\nexit $rc\n' "$REALFIND" "$W/find.calls" > "$FB/find"; chmod +x "$FB/find"
frun() { : > "$W/find.calls"; PATH="$FB:$PATH" run "$@"; }
mkdir -p "$T/rust/guard/shared/records/src/checks/deep"; printf 'x\n' > "$T/rust/guard/shared/records/src/checks/deep/a.rs"; sleep 0.01
check "find: a nested source added, rebuilt" "$(frun ok v20)" "v20 PreToolUse"
check "find: fresh, run without building" "$(frun ok v20)" "v20 PreToolUse"
check "find: the first look after a build lists the directories too (S1889)" "$(cat "$W/find.calls")" $'find 0\nfind 0'
check "find: fresh again" "$(frun ok v20)" "v20 PreToolUse"
check "find: fresh, one find and it succeeded" "$(cat "$W/find.calls")" "find 0"
b=$(calls); sleep 0.01; printf 'y\n' >> "$T/rust/guard/shared/records/src/checks/deep/a.rs"
check "find: a nested source edited (its directory's time unmoved), rebuilt" "$(frun ok v21)" "v21 PreToolUse"
sleep 0.01; rm "$T/rust/guard/shared/records/src/checks/deep/a.rs"
check "find: a source removed, rebuilt" "$(frun ok v22)" "v22 PreToolUse"
check "find: two builds, the edit and the removal" "$(( $(calls) - b ))" 2
sleep 0.01; printf 'z\n' > "$T/rust/guard/shared/records/src/checks/deep/b.rs"
check "find fails: the bash walk still sees the edit" "$(FIND_FAIL=1 frun ok v23 2>/dev/null)" "v23 PreToolUse"
check "find fails: fresh after, no build" "$(FIND_FAIL=1 frun ok v24 2>/dev/null)" "v23 PreToolUse"
check "find fails: nothing said on stderr" "$(FIND_FAIL=1 frun ok v24 2>&1 >/dev/null)" ""

# 8. THE SETTINGS' HOOK COMMANDS ARE SHORT (feature 451 T169, the GM 2026-11-23 "on hook output length"): the harness prints an
# entry's command with every block or notice it emits, and the ~245-character commands were 1.66M characters of one session's
# transcript (6,665 stored occurrences, measured 2026-11-23). Each entry is the launcher `scripts/hooks/karo-hook` and its event; what the
# commands carried - the mirror-or-tree choice, the escape marker's reasons - is the launcher's. The budget is a knob, GUESS: the
# longest event's command (`PostToolUseFailure`, 63 characters) and one to spare.
BUDGET=${HOOK_COMMAND_BUDGET:-64}
S="$ROOT/.claude/settings.json"
LAUNCH='"$CLAUDE_PROJECT_DIR"/scripts/hooks/karo-hook'
entries=$(jq -r '.hooks | to_entries[] | .key as $e | .value[].hooks[] | [$e, (.timeout // 0 | tostring), .command] | @tsv' "$S")
long=$(printf '%s\n' "$entries" | awk -F'\t' -v b="$BUDGET" 'length($3) > b { printf "%s: %d characters\n", $1, length($3) }')
check "settings: every hook command within $BUDGET characters (move what a longer one does into scripts/hooks/karo-hook, its why into that file's header)" "$long" ""
# ...and each is the launcher with one word, run here as the harness runs it - `sh -c`, CLAUDE_PROJECT_DIR the tree - in a tree of
# stubs with no mirror, so the eight events still reach the dispatcher by their own names, stdin with them, and the setup its script
L="$W/launch"; mkdir -p "$L/scripts/hooks" "$L/scripts/container" "$L/mirror/scripts/hooks" "$L/mirror/scripts/container"
cp "$ROOT/scripts/hooks/karo-hook" "$L/scripts/hooks/karo-hook" 2>/dev/null
stub() { printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$(cat)"; printf "said on stderr" >&2; exit ${STUB_RC:-0}\n' "$2" > "$1"; chmod +x "$1"; }
stub "$L/scripts/hooks/karo-guard.sh" tree; stub "$L/scripts/container/setup-dev-env.sh" tree-setup
stub "$L/mirror/scripts/hooks/karo-guard.sh" mirror; stub "$L/mirror/scripts/container/setup-dev-env.sh" mirror-setup
fired=$(printf '%s\n' "$entries" | while IFS=$'\t' read -r ev secs cmd; do
  word=${cmd#"$LAUNCH "}
  case "$cmd:$word" in
    "$LAUNCH "*:*[!A-Za-z]*|*:) printf '%s: not the launcher and one word [%s]\n' "$ev" "$cmd" ;;  # never run: another command may reach the real guards
    "$LAUNCH "*) printf '%s: %s\n' "$ev" "$(printf '{"e": "%s"}' "$ev" | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/none" sh -c "$cmd" 2>/dev/null)" ;;
    *) printf '%s: not the launcher and one word [%s]\n' "$ev" "$cmd" ;;
  esac
done | sort)
want=$(for ev in PostToolUse PostToolUseFailure PreToolUse SessionStart Stop SubagentStart SubagentStop UserPromptSubmit; do
  printf '%s: tree %s|{"e": "%s"}\n' "$ev" "$ev" "$ev"; done; printf 'SessionStart: tree-setup --ensure|{"e": "SessionStart"}\n'
  printf 'Stop: tree --idle-check|{"e": "Stop"}\n'  # the Stop's background idle check (451 T183)
  printf 'SessionStart: tree --watchdog-start|{"e": "SessionStart"}\n'  # the session-start watchdog (477 T488, routed by 477 T498)
  printf 'SessionStart: tree --watchdog-guard|{"e": "SessionStart"}\nStop: tree --watchdog-guard|{"e": "Stop"}\n'  # the watchdog's guard, at both
  printf 'Stop: tree --watchdog-start|{"e": "Stop"}\n')  # the watchdog restarted at each Stop (477 T515) GUARD_EDIT_OK: 477 T515 adding an operation
check "settings: each entry reaches the dispatcher by its event, or the setup (write it as $LAUNCH <event>)" "$fired" "$(printf '%s\n' "$want" | sort)"
# ...each dispatcher entry's timeout above the wrapper's build limit, so a bounded build ends before the harness kills the hook (449 T005)
limit=$(grep -o 'KARO_GUARD_BUILD_SECS:-[0-9][0-9]*' "$ROOT/scripts/hooks/karo-guard.sh" | head -1 | cut -d- -f2)
short=$(printf '%s\n' "$entries" | awk -F'\t' -v l="${limit:-45}" '$3 !~ / setup$/ && $2 + 0 <= l + 0 { printf "%s: %s s\n", $1, $2 }')
check "settings: every dispatcher entry's timeout above the wrapper's ${limit:-?} s build limit" "$short" ""
# 8b. THE LAUNCHER: the mirror's copy where it is executable (its setup where it is a file), else the tree's own - stdin, the event,
# the exit code and stderr passed through unchanged
lr() { printf 'in' | CLAUDE_PROJECT_DIR="$L" "$@" sh -c "$LAUNCH PreToolUse"; }
check "launcher: the mirror's dispatcher first" "$(lr env CLONE_MAIN="$L/mirror" 2>/dev/null)" "mirror PreToolUse|in"
check "launcher: exit 2 passed through" "$(lr env CLONE_MAIN="$L/mirror" STUB_RC=2 >/dev/null 2>&1; echo $?)" 2
check "launcher: stderr passed through" "$(lr env CLONE_MAIN="$L/mirror" 2>&1 >/dev/null)" "said on stderr"
# ...the dispatcher run by bash, never by its shebang (451 T456: `#!/usr/bin/env bash` started uutils' env, about 3 ms of every hook
# call, 12.28 against 9.23 ms median, 40 runs, load 15.5, 2026-11-27): a dispatcher whose shebang names no interpreter still answers
sed -i '1s|.*|#!/nonexistent-t456/bash|' "$L/mirror/scripts/hooks/karo-guard.sh"
check "launcher: the dispatcher run by bash, not by its shebang (exec bash \"\$h\" in scripts/hooks/karo-hook)" "$(lr env CLONE_MAIN="$L/mirror" 2>/dev/null)" "mirror PreToolUse|in"
check "launcher: the Idle check run by bash, not by its shebang" "$(printf '' | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/mirror" sh -c "$LAUNCH Idle" 2>/dev/null)" "mirror --idle-check|"
# ...and a hook's call is MARKED for the dispatcher (462 T573): with a good binary it does not wait for a guard build
printf '#!/usr/bin/env bash\nprintf "%%s" "${KARO_GUARD_HOOK:-unmarked}"\n' > "$L/mirror/scripts/hooks/karo-guard.sh"
check "launcher: the call marked a hook's (export KARO_GUARD_HOOK=1 in scripts/hooks/karo-hook)" "$(lr env CLONE_MAIN="$L/mirror" 2>/dev/null)" "1"
check "launcher: the Idle check marked too" "$(printf '' | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/mirror" sh -c "$LAUNCH Idle" 2>/dev/null)" "1"
chmod -x "$L/mirror/scripts/hooks/karo-guard.sh"
check "launcher: a mirror copy not executable, the tree's own" "$(lr env CLONE_MAIN="$L/mirror" 2>/dev/null)" "tree PreToolUse|in"
check "launcher: the mirror's setup first, by bash with --ensure" "$(printf '' | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/mirror" sh -c "$LAUNCH setup" 2>/dev/null)" "mirror-setup --ensure|"
chmod -x "$L/mirror/scripts/container/setup-dev-env.sh"
check "launcher: a setup that is a file needs no exec bit" "$(printf '' | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/mirror" sh -c "$LAUNCH setup" 2>/dev/null)" "mirror-setup --ensure|"
rm "$L/mirror/scripts/container/setup-dev-env.sh"
check "launcher: no mirror setup, the tree's own" "$(printf '' | CLAUDE_PROJECT_DIR="$L" CLONE_MAIN="$L/mirror" sh -c "$LAUNCH setup" 2>/dev/null)" "tree-setup --ensure|"

# 7. the real crate, built by the real cargo into this tree's own target, answers through the wrapper
CARGO_BIN=$( [ -x "$HOME/.cargo/bin/cargo" ] && echo "$HOME/.cargo/bin/cargo" || command -v cargo)
if [ -n "$CARGO_BIN" ]; then
  # this tree through its own wrapper into the wrapper's own target - the one `make done`'s hook calls already build - so
  # a changed guard crate is built once, not twice; the build, self-check and keep paths are cases 1-6's, on the fake cargo. Until
  # 449 T94 a copy of `rust/` was built here into a second `-guard` target: cargo keys a build on the package's path as well as its
  # sources, so the copy recompiled the guard crate on every run (54.9 s and 60.0 s under landings, 2026-11-10/11)
  R="$ROOT"
  RT="$HOME/.cache/l7r-cargo-target/$(basename "$ROOT")"
  t0=${EPOCHREALTIME/,/.}
  # the build's own limit (45 s) is case 1's subject; here a cold target on a loaded machine outran it (2026-11-10 54.9 s, 2026-11-11
  # 60.0 s, both landings), so this case gives the real build room and judges only what it answers
  # (env -u KARO_GUARD_FRESH, T205: make hooks-test names this binary fresh, and this case walks and builds as a session's hook does)
  # (a real cargo takes the machine's slot and token though its target and cargo are named: 470 T44 for this case, 497 T54 for every one)
  out=$(env -u KARO_GUARD_FRESH KARO_GUARD_BUILD_SECS=600 KARO_GUARD_TARGET="$RT" KARO_GUARD_CARGO="$CARGO_BIN" "$R/scripts/hooks/karo-guard.sh" --version < /dev/null 2>&1)
  case "$out" in "karo-guard "*) ok ;; *) bad "real build: --version [$out]" ;; esac
  # the binary that call ran, as print-fresh names it: this tree's own, or in a builder's tree a kept one or its cheap one
  RG=$(env -u KARO_GUARD_FRESH KARO_GUARD_PRINT_FRESH=1 KARO_GUARD_BUILD_SECS=600 KARO_GUARD_TARGET="$RT" KARO_GUARD_CARGO="$CARGO_BIN" "$R/scripts/hooks/karo-guard.sh" < /dev/null 2>/dev/null)
  [ -x "$RG" ] && ok || bad "real build: the self-checked binary kept"
  # Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes: a hook's call past its bound ends with exit 97, a command has none
  big=$(head -c 3000000 /dev/zero | tr '\0' x)
  check "real build: a call past its memory bound" "$(printf '{"tool_name": "%s"}' "$big" | KARO_GUARD_MOST_MB=2 "$RG" PreToolUse > /dev/null 2>&1; echo $?)" 97
  check "real build: a command has no bound" "$(KARO_GUARD_MOST_MB=0 "$RG" --version > /dev/null 2>&1; echo $?)" 0
  # the self-check touches nothing: run in the coordinator's tree with a feature (the new shape, 476 T62: a checkout, the tree under
  # its .worktrees/, the registry naming it), it writes no event log into the common directory, where the event log lives (T012)
  SC="$W/sc"; git init -q "$SC" && git -C "$SC" -c user.email=t@t -c user.name=T commit -q --allow-empty -m base \
    && git -C "$SC" worktree add -q --detach "$SC/.worktrees/coordinator" && printf '.worktrees/\n' >> "$SC/.git/info/exclude"
  printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$SC/.worktrees/coordinator" > "$SC/.git/builder-pool.json"
  mkdir -p "$SC/.worktrees/coordinator/.tooling"; printf '{"feature_directory": "specs/open/features/1-x"}' > "$SC/.worktrees/coordinator/.tooling/feature.json"
  ( cd "$SC/.worktrees/coordinator" && "$RG" --self-check >/dev/null 2>&1 )
  [ ! -e "$SC/.git/karo-events" ] && [ ! -e "$SC/.git/worktrees/coordinator/karo-events" ] && ok || bad "real build: the self-check wrote into the tree it ran in"
  # a tool verb reads no stdin: under `make` it inherits one that never closes, and `read_to_string` waited on it for ever (T050, a window target hung 590 s)
  # stdin from a process substitution, not a pipe: a pipeline waits for its `sleep` (30 s on every run until 449 T94), and its right
  # side ran in a subshell, so this case's ok/bad never reached the counts
  timeout 10 "$RG" deps --bogus >/dev/null 2>&1 < <(sleep 30)
  [ $? -ne 124 ] && ok || bad "real build: a tool verb waited on an open stdin"
  awk -v a="$t0" -v b="${EPOCHREALTIME/,/.}" 'BEGIN { printf "real build through the wrapper: %.1f s\n", b - a }'
else
  bad "real build: no cargo found"
fi

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
