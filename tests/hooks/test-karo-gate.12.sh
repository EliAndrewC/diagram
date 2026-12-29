#!/usr/bin/env bash
# test-karo-gate.12.sh - the twelfth shard of karo-gate.sh's suite: EVERY REAL CARGO JOINS THE MACHINE'S TOKEN POOL (497 T54). A build
# is a test's where its CARGO is a stand-in, never because its target directory was named or its slot directory is a scratch one:
# samples of 2026-12-17 to 12-20 held up to 23 rustc against the pool's 8. Here `$H` stands as the account's home
# (`KARO_TOOLS_HOME`), its `.cargo/bin/cargo` a stand-in that says what it ran under, so no real cargo runs and no machine file is held.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/tests/hooks" "$C/rust/gate" "$C/rust/guard"
cp "$ROOT"/scripts/gates/{karo-gate,rust-compiles}.sh "$C/scripts/gates/" 2>/dev/null
cp "$ROOT/scripts/hooks/karo-guard.sh" "$C/scripts/hooks/"; cp "$ROOT/scripts/hooks/lib/"*.sh "$C/scripts/hooks/lib/"
cp "$ROOT/tests/hooks/guard-cases.sh" "$C/tests/hooks/"
for f in Cargo.toml Cargo.lock gate/Cargo.toml gate/lib.rs guard/Cargo.toml guard/lib.rs; do : > "$C/rust/$f"; done
git init -q "$C"
H="$TMP/account"; MACHINE="$H/.cache/karo-build-slots"; SCRATCH="$TMP/scratch"; mkdir -p "$H/.cargo/bin" "$SCRATCH" "$TMP/cgroup"
echo $((10 << 30)) > "$TMP/cgroup/memory.max"
export CALLS="$TMP/calls" PHASES="$TMP/phases" MACHINE KARO_TOOLS_HOME="$H" KARO_MEM_CGROUP="$TMP/cgroup" KARO_BUILD_SLOT_POLL=0.05
# what the cargo ran under: the holder's mark, whose jobserver it was named (by the fifo's directory), and whether a machine's token is held
cat > "$H/.cargo/bin/cargo" <<'EOS'
#!/usr/bin/env bash
at=none; [[ ${CARGO_MAKEFLAGS:-} == *fifo:* ]] && { at=${CARGO_MAKEFLAGS##*fifo:}; [ -p "$at" ] && at=${at%/*} || at=gone; }
[ "$at" = "$MACHINE" ] && at=machine
held=no; for i in "$MACHINE"/token-[0-9]*; do [ -e "$i" ] && ! flock -n "$i" true && held=yes; done
echo "mark=${KARO_BUILD_SLOT_HELD:-} jobs=$at token=$held" >> "$CALLS"
echo "$*" >> "$CALLS.words"
[ "$1" = build ] || exit "${CARGO_EXIT:-0}"
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in karo-gate karo-rust karo-guard; do printf '#!/usr/bin/env bash\nexit 0\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOS
cp "$H/.cargo/bin/cargo" "$TMP/fake-cargo"
printf '#!/usr/bin/env bash\necho "$*" >> "$PHASES"\n' > "$TMP/phase-gate"
chmod +x "$H/.cargo/bin/cargo" "$TMP/fake-cargo" "$TMP/phase-gate"
REAL="$H/.cargo/bin/cargo" POOLED="mark=1 jobs=machine token=yes" BARE="mark= jobs=none token=no"
fresh() { rm -rf "$CALLS" "$CALLS.words" "$PHASES" "$TMP/target" "$MACHINE"; }
ran() { sort -u "$CALLS" 2>/dev/null; }
gate() { KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$1" "$C/scripts/gates/karo-gate.sh" x > /dev/null 2>&1; }
guard() { echo '{}' | KARO_GUARD_BUILD_SECS=20 KARO_GUARD_TARGET="$TMP/target" KARO_GUARD_CARGO="$1" "$C/scripts/hooks/karo-guard.sh" Stop > /dev/null 2>&1; }
cases() { KARO_GUARD_TARGET="$TMP/target" KARO_GUARD_CARGO="$1" "$C/tests/hooks/guard-cases.sh" some > /dev/null 2>&1; }

# 1. the target named (guard-shim.sh, land-tooling.sh, test-pair-hooks.sh), the cargo the account's own: pooled
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
for who in gate guard; do
  fresh; "$who" "$REAL"
  is "$who, its target named, the account's cargo: in the machine's pool" "$POOLED" "$(ran)"
done
# a suite's moved HOME is no pool of its own
fresh; HOME="$TMP/moved" guard "$REAL"
is "guard, a suite's moved HOME: in the machine's pool" "$POOLED" "$(ran)"
# the cargo PATH finds is the machine's too
fresh; mkdir -p "$TMP/bin"; cp "$TMP/fake-cargo" "$TMP/bin/cargo"
PATH="$TMP/bin:$PATH" gate cargo
is "gate, the cargo PATH finds: in the machine's pool" "$POOLED" "$(ran)"
# 2. a stand-in cargo is a test's: no slot, no token
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
for who in gate guard; do
  fresh; "$who" "$TMP/fake-cargo"
  is "$who, a stand-in cargo: no slot, no token" "$BARE" "$(ran)"
done
# 3. a scratch slot directory holds slots, never a second pool of tokens for a real cargo
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
export KARO_BUILD_SLOT_DIR="$SCRATCH"
for who in gate guard cases; do
  fresh; "$who" "$REAL"
  is "$who, a scratch slot directory: its tokens the machine's" "$POOLED" "$(ran)"
done
is "a scratch slot directory: the slot itself is its own" yes "$([ -e "$SCRATCH/slot-0" ] && [ ! -e "$MACHINE/slot-0" ] && echo yes || echo no)"
fresh; gate "$TMP/fake-cargo"
is "gate, a stand-in cargo on a scratch slot directory: all of it there" "mark=1 jobs=$SCRATCH token=no" "$(ran)"
unset KARO_BUILD_SLOT_DIR

# 4. the lane's compile check of a carry (`make rust-compiles`): one hold over its crates, its line rooted where the lane says
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
compiles() { (cd "$C" && KARO_TOOL_PHASE_GATE="$TMP/phase-gate" make -s -f "$ROOT/Makefile" rust-compiles CRATE="rust/gate rust/guard" > /dev/null 2>&1); }
fresh; compiles; rc=$?
is "rust-compiles: in the machine's pool" "0 $POOLED" "$rc $(ran)"
is "rust-compiles: it took its own directory's turn (519 T13)" "$H/.cache/l7r-cargo-target/tree/debug/.karo-turn" "$(ls "$H"/.cache/l7r-cargo-target/*/*/.karo-turn 2>&1)"
is "rust-compiles: each crate checked, its tests too" "check --all-targets --quiet --manifest-path $C/rust/gate/Cargo.toml
check --all-targets --quiet --manifest-path $C/rust/guard/Cargo.toml" "$(cat "$CALLS.words" 2>/dev/null)"
# its hold's broker says the most tokens it lent (499 T55): how many it took before the stand-in cargo ended is the scheduler's, so
# the count reads as `n`. Only its rust-compiles lines are the case's (501 T01): the Makefile's parse-time `log goals` call runs the
# real tree's launcher, which builds that tree's karo-gate-rest where it has none yet and books a `tool-build` line to the same Phase
# gate (snapshot check-3479's prefix p56 read one rooted in /karo/.worktrees/check)
line() { grep -F -- ":rust-compiles " "$PHASES" 2>/dev/null | sed -E 's/check:[0-9.]+:[0-9.]+:/check:/; s/--tokens-lent [0-9]+/--tokens-lent n/'; }
is "rust-compiles: its Phase line" "measure event-log phase --root $C --src rust check:0:rust-compiles --tokens-lent n" "$(line)"
fresh; KARO_COMPILES_ROOT="$TMP/lane" compiles
is "rust-compiles: its line and its start mark in the lane's tree" "measure event-log phase --root $TMP/lane --src rust check:0:rust-compiles --tokens-lent n 1" \
  "$(line) $(grep -c "\"clone\":\"$TMP/lane\".*\"step\":\"check\",\"name\":\"rust-compiles\"" "$MACHINE/holds.jsonl" 2>/dev/null)"
fresh; CARGO_EXIT=101 compiles; rc=$?
is "rust-compiles: the first red ends it, red" "2 1 measure event-log phase --root $C --src rust check:101:rust-compiles --tokens-lent n" "$rc $(grep -c . "$CALLS" 2>/dev/null) $(line)"
[ "$FAILED" -eq 0 ] && echo "test-karo-gate.12.sh: all passed"
exit "$FAILED"
