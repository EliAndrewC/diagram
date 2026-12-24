#!/usr/bin/env bash
# test-l7r-gate.15.sh - the fifteenth shard of l7r-gate.sh's suite: A PROMOTION WAITS BEHIND NO OLDER TIP'S BUILD (502 T67,
# scripts/hooks/lib/tool-source.sh's `tools_leave` and `tools_staging_wait`). Shard 6's scratch checkout, the lane's tree (a
# builder's waits for no build and makes none) beside the coordinator's with the tools on, and its two fake cargos: the tree's own build answers `own`, the tools' `develop <VERSION>`.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_KEPT L7R_GATE_KEPT_SAID L7R_GATE_OWN_BUILD

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate/crates/core" "$M/rust/gate/crates/checks" "$M/rust/gate/crates/lane" "$M/rust/gate/crates/rustc" "$M/rust/gate/crates/rustc_base" "$M/rust/guard" "$M/docs/settings" "$M/docs"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/tool-source.sh" "$ROOT/scripts/hooks/lib/tool-refresh.sh" "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$ROOT/scripts/hooks/lib/tool-store.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo v1 > "$M/VERSION"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
echo a > "$M/rust/gate/crates/core/lib.rs"; echo a > "$M/docs/x.md"
for k in checks lane rustc rustc_base; do echo a > "$M/rust/gate/crates/$k/lib.rs"; done
# the manifests the switch home walks for a command's dependency closure (477 T74): checks builds on core, core on the guard's shared
# crate (the table form too); lane is only a dev-dependency of checks, not in the binary
mkdir -p "$M/rust/guard/shared"; echo a > "$M/rust/guard/shared/lib.rs"; : > "$M/rust/guard/shared/Cargo.toml"
printf '[package]\nname = "c"\n\n[dependencies]\nl7r_gate_core = { path = "../core" }\n\n[dev-dependencies]\nl7r_gate_lane = { path = "../lane" }\n' \
  > "$M/rust/gate/crates/checks/Cargo.toml"
printf '[package]\nname = "k"\n\n[dependencies.l7r_shared]\npath = "../../../guard/shared"\n' > "$M/rust/gate/crates/core/Cargo.toml"
printf '{\n  "hand-in-base": {\n    "state": "staged",\n    "why": "t"\n  }\n}\n' > "$M/docs/settings/switches.json"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base && git -C "$M" branch develop
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; L="$M/.worktrees/land"
git -C "$M" worktree add -q --detach "$C"
# the registry as the pool writes it (serde_json, pretty): the lane's tree, then the coordinator's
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
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "own $*"\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOF
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
v=$(cat VERSION); echo "$v" >> "$OWN_CALLS.tools"
[ -e BREAK ] && exit 101
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "develop %s guard"\n' "$v" > "$CARGO_TARGET_DIR/tool/l7r-guard"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\ncase " $* " in *" handed "*) echo "$L7R_GATE_KEPT|$L7R_GATE_TREE|$L7R_GATE_BUILD"; exit ;; *" fresh "*) echo "fresh=$L7R_GATE_FRESH"; exit ;; esac\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
export L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_CARGO="$TMP/cargo-tools" OWN_CALLS="$TMP/own-calls" \
  L7R_GATE_TARGET="$TMP/own-target" L7R_GATE_CARGO="$TMP/cargo-own"
refresh() { L7R_GATE_TOOLS=1 L7R_GATE_PRINT_FRESH=1 "$C/scripts/gates/l7r-gate.sh" > /dev/null 2>&1; }  # the runners' query: waits
# tree [<rev>]: the lane's tree afresh at <rev> (develop), its own target empty, as a handout leaves it
tree() {
  git -C "$C" worktree remove --force "$L" 2>/dev/null; rm -rf "$L" "$TMP/b1-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$L" "${1:-develop}" 2>/dev/null
}
lgate() { L7R_GATE_TARGET="${LT:-$TMP/b1-target}" "$L/scripts/gates/l7r-gate.sh" "$@" 2>/dev/null; }
owns() { { wc -l < "$OWN_CALLS"; } 2>/dev/null | tr -d ' ' || echo 0; }
staged_build() { cat "$OWN_CALLS.tools" 2>/dev/null | grep -cx "$1"; }
# staging <version> [<file> <text>]: staging moved to one commit past develop, as `develop` moves it
staging() {
  local w="$M/.worktrees/sw"; rm -rf "$w"; git -C "$C" worktree add -q --detach "$w" "${BASE:-develop}" 2>/dev/null
  echo "$1" > "$w/VERSION"; [ -n "${2:-}" ] && echo "$3" > "$w/$2"
  git -C "$w" add -A && git -C "$w" commit -q -m "$1"; git -C "$w" update-ref refs/heads/staging HEAD; git -C "$C" worktree remove --force "$w"
}
cat > "$TMP/cargo-held" <<EOF
#!/usr/bin/env bash
v=\$(cat VERSION); : > "$TMP/began.\$v"
for _ in \$(seq 300); do [ -e "$TMP/go.\$v" ] && break; sleep 0.1; done
exec "$TMP/cargo-tools" "\$@"
EOF
chmod +x "$TMP/cargo-held"
until_there() { local _; for _ in $(seq 300); do [ -e "$1" ] && return 0; sleep 0.1; done; return 1; }

develop v11; refresh
# A PROMOTION'S l7r-rust (516 T54): the check tree at a snapshot that leaves that program's own crates as develop has them runs develop's
# kept one; at one that changes them it builds its own at once - rustc_base among them, whose edit no list named after 501 T98. Staging's
# shared build is held open all the while, so an answer that waited for it would say so. Another detached tree still runs its own build
K="$M/.worktrees/check"
snapshot() { staging "$@"; git -C "$C" worktree remove --force "$K" 2>/dev/null; rm -rf "$K" "$TMP/check-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$K" staging 2>/dev/null; }
kgate() { L7R_TOOLS_WAIT_SECS=2 L7R_TOOLS_CARGO="$TMP/cargo-held" L7R_GATE_TARGET="$TMP/check-target" "$K/scripts/gates/l7r-gate.sh" "$@" 2> "$TMP/k.err"; }
waited() { grep -c "waiting for the shared build of staging's" "$TMP/k.err"; }
snapshot c1 rust/guard/shared/lib.rs c1
is "a snapshot of a crate l7r-rust only builds on: develop's kept one" "develop v11 l7r-rust y" "$(kgate rust y)"
is "...no build of its own, no wait" "0 0" "$(owns) $(waited)"
is "...and l7r-gate, of the same snapshot, is its own" "own x" "$(kgate x)"
git -C "$K" commit -q --allow-empty -m "a change taken out"; rm -rf "$TMP/check-target" "$OWN_CALLS"
is "a snapshot off both branches: the kept one still" "develop v11 l7r-rust y 0" "$(kgate rust y) $(owns)"
for k in rustc rustc_base core; do
  snapshot "c-$k" "rust/gate/crates/$k/lib.rs" c2
  is "a snapshot of the $k crate: its own, at once" "own y 0" "$(kgate rust y) $(waited)"
done
for v in c1 c-rustc c-rustc_base c-core; do : > "$TMP/go.$v"; done; flock "$TOOLS/staging/lock" true
staging s4 rust/gate/lib.rs s4; ST=$(git -C "$C" rev-parse staging)
# staging's 4b99e5a2ac stood 1,140 s in line for a common compiler token on
# 2026-12-22, holding staging's lock, a promotion over 10 minutes behind it. Every common token held here, the reserved ones free: a
# marked run's wait gives the build in line its mark, and a tip staging has moved past leaves the line unless a tree still waits for it
S9="$TMP/slots9"; mkdir -p "$S9"; HELD9=()
hold9() { local i; for i in 2 3 4 5 6 7; do bash -c 'exec 9> "$1" && flock 9 && exec sleep 120' _ "$S9/token-$i" & HELD9+=($!)
  until [ -e "$S9/token-$i" ] && ! flock -n "$S9/token-$i" true; do sleep 0.02; done; done; }
release9() { kill "${HELD9[@]}" 2>/dev/null; wait "${HELD9[@]}" 2>/dev/null; HELD9=(); }
slots9() { env -u L7R_BUILD_TOKENS -u L7R_BUILD_TOKENS_RESERVED -u L7R_BUILD_TOKENS_EXPRESS -u L7R_BUILD_SLOT_HELD -u CARGO_MAKEFLAGS -u L7R_BUILD_CRITICAL \
  L7R_MEM_CGROUP="$TMP/no-cgroup" L7R_BUILD_SLOT_DIR="$S9" L7R_BUILD_SLOT_NOTICE=100000 L7R_BUILD_SLOT_POLL=0.1 "$@"; }
look9() { slots9 L7R_TOOLS_DIR="$TOOLS" HOME="$TMP" "$@" bash "$C/scripts/hooks/lib/tool-source.sh" check "$C"; }
said() { local _; for _ in $(seq 300); do grep -q "$1" "$2" 2>/dev/null && { echo yes; return 0; }; sleep 0.1; done; echo no; }  # <words> <file>: in it within 30 s
in_line() { said "waiting on a compiler token.*staging's ${1:0:10}" "$TOOLS/build.log"; }
tip9() { BASE=staging staging "$1" rust/gate/lib.rs "$1"; ST=$(git -C "$C" rev-parse staging); }
# at9 <file> [VAR=value ...]: a gate call of the lane's tree, detached: AT9 its pid, its answer in <file>, what it says in <file>.err
at9() { local f=$1; shift; slots9 L7R_GATE_TARGET="$TMP/b1-target" "$@" "$L/scripts/gates/l7r-gate.sh" x > "$f" 2> "$f.err" & AT9=$!; }
ended9() { local _; for _ in $(seq 300); do kill -0 "$1" 2>/dev/null || { echo ended; return 0; }; sleep 0.1; done; kill "$1"; echo waiting; }

hold9; tip9 s7; look9
is "staging's build, every common token held: it stands in line" yes "$(in_line "$ST")"
tree staging; at9 "$TMP/a7" L7R_BUILD_CRITICAL=1
is "a marked run at that tip: the build in line takes its mark, the common tokens held on" "ended develop s7 l7r-gate x 1" "$(ended9 $AT9) $(cat "$TMP/a7") $(staged_build s7)"

# (an unmarked tree waits for the older one all the while, `staging/wait.<tip>` held as its wait holds it: the marked run goes first)
tip9 s8; st8=$ST; look9; in_line "$st8" > /dev/null
exec 8<> "$TOOLS/staging/wait.$st8"; flock -s 8
tip9 s9 8>&-; tree staging; at9 "$TMP/a9" L7R_BUILD_CRITICAL=1 8>&-
is "an older tip in line, a marked run at the newer: the newer built at once, the older never" "ended develop s9 l7r-gate x 1 0" \
  "$(ended9 $AT9) $(cat "$TMP/a9") $(staged_build s9) $(staged_build s8)"
exec 8>&-
is "the older tip's look says it left the line" yes "$(said "staging's ${st8:0:10} left the line" "$TOOLS/build.log")"
is "a tip that left the line is not marked failed" 0 "$(grep -c "staging's ${st8:0:10} moved" "$TOOLS/build.log")"

tip9 s10; st10=$ST; look9; in_line "$st10" > /dev/null; tip9 s11
is "staging moved past a tip in line, no run waiting: it starts over at the new tip" "yes yes" "$(said "staging's ${st10:0:10} left the line" "$TOOLS/build.log") $(in_line "$ST")"
tree staging; at9 "$TMP/a11"; said "waiting for the shared build of staging's tools" "$TMP/a11.err" > /dev/null
for _ in $(seq 100); do [ -e "$TOOLS/staging/wait.$ST" ] && break; sleep 0.1; done
st11=$ST; tip9 s12; sleep 1; release9
is "moved past a tip a tree still waits for: that tip is built, and the tree runs it" "ended develop s11 l7r-gate x 0" "$(ended9 $AT9) $(cat "$TMP/a11") $(grep -c "staging's ${st11:0:10} left the line" "$TOOLS/build.log")"
until_there "$TOOLS/good.$ST/clone"; flock "$TOOLS/staging/lock" true
is "...its wait file gone with it" no "$([ -e "$TOOLS/staging/wait.$st11" ] && echo yes || echo no)"
is "...and the newer tip after it" "1 0" "$(staged_build s12) $(staged_build s10)"

# an older tip compiling already, on common tokens: a marked run builds its own beside it
tip9 s13; look9 L7R_TOOLS_CARGO="$TMP/cargo-held"; until_there "$TMP/began.s13"; tip9 s14; tree staging; at9 "$TMP/a14" L7R_BUILD_CRITICAL=1
is "an older tip compiling: a marked run builds its own at once" "ended own x" "$(ended9 $AT9) $(cat "$TMP/a14")"
is "...and says why" 1 "$(grep -c "is compiling, so this tree builds its own now" "$TMP/a14.err")"
: > "$TMP/go.s13"; : > "$TMP/go.s14"; until_there "$TOOLS/good.$ST/clone"; flock "$TOOLS/staging/lock" true
is "...the shared builds made all the same" "1 1" "$(staged_build s13) $(staged_build s14)"

# the wait a marked run makes itself ends at its own tip: one that came meanwhile is a detached look's
tip9 s15; tree staging; st15=$ST
slots9 L7R_BUILD_CRITICAL=1 L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_CARGO="$TMP/cargo-held" HOME="$TMP" setsid -w flock "$TOOLS/staging/lock" \
  bash "$C/scripts/hooks/lib/tool-source.sh" staging "$C" "$st15" >> "$TOOLS/build.log" 2>&1 & own9=$!
until_there "$TMP/began.s15"; tip9 s16; : > "$TMP/go.s15"
is "a waiter's own look ends at its tip, the newer one not begun" "ended no" "$(ended9 $own9) $([ -e "$TMP/began.s16" ] && echo yes || echo no)"
flock "$TOOLS/staging/lock" true

# A CHECK THAT COMPILES NOTHING WAITS FOR NO BUILD (516 T21): a builder's first call stood over three minutes behind staging's shared build
printf '#!/usr/bin/env bash\necho "$*" >> "%s/phases"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
tip9 s17; look9 L7R_TOOLS_CARGO="$TMP/cargo-held"; until_there "$TMP/began.s17"; tree staging
is "as built, staging's build compiling: the newest kept build its HEAD holds, at once" "ended develop s15 l7r-gate x" \
  "$(at9 "$TMP/a17" L7R_GATE_AS_BUILT=1; ended9 $AT9) $(cat "$TMP/a17")"
is "...nothing waited for" 0 "$(wc -c < "$TMP/a17.err")"
at9 "$TMP/b17" L7R_TOOL_PHASE_GATE="$TMP/phase-gate"; said "waiting for the shared build of staging's tools" "$TMP/b17.err" > /dev/null
: > "$TMP/go.s17"
is "any other call waits for it" "ended develop s17 l7r-gate x" "$(ended9 $AT9) $(cat "$TMP/b17")"
is "...and its wait is a Phase line of the tree's own" 1 "$(grep -c -- "--root $L .*tool-wait:[0-9.]*:[0-9.]*:0:l7r-gate" "$TMP/phases")"
own17="$TMP/b1-target/tool/l7r-gate"; mkdir -p "${own17%/*}"; printf '#!/usr/bin/env bash\necho "own $*"\n' > "$own17"; chmod +x "$own17"
at9 "$TMP/c17" L7R_GATE_AS_BUILT=1
is "as built, the tree's own build current: that one" "ended own x" "$(ended9 $AT9) $(cat "$TMP/c17")"
touch -d '-1 day' "$own17"; mv "$TOOLS/on" "$TMP/on"; at9 "$TMP/d17" L7R_GATE_AS_BUILT=1
is "as built, the tools off: the tree's own, stale, and none built" "ended own x 0" "$(ended9 $AT9) $(cat "$TMP/d17") $(grep -c "" "$TMP/d17.err")"
mv "$TMP/on" "$TOOLS/on"
[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.15.sh: all passed"
exit "$FAILED"
