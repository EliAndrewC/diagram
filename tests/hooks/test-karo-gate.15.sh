#!/usr/bin/env bash
# test-karo-gate.15.sh - the fifteenth shard of karo-gate.sh's suite: A PROMOTION WAITS FOR NO SHARED BUILD OF
# STAGING'S (516 T54, and none is made since 2026-12-23), AND A CHECK THAT COMPILES NOTHING FOR NONE AT ALL (516 T21). Shard 6's scratch
# checkout, a builder's tree (the one kind that waits, `tools_which`) beside the coordinator's with the tools on, and its two fake cargos: the tree's own build answers `own`, the tools' `develop <VERSION>`.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset KARO_GATE_FRESH KARO_GATE_PRINT_FRESH KARO_GATE_TOOLS KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_KEPT KARO_GATE_KEPT_SAID KARO_GATE_OWN_BUILD

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate/crates/core" "$M/rust/gate/crates/checks" "$M/rust/gate/crates/lane" "$M/rust/gate/crates/rustc" "$M/rust/gate/crates/rustc_base" "$M/rust/gate/crates/memory" "$M/rust/gate/crates/comments" "$M/rust/guard" "$M/.settings" "$M/docs"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/tool-source.sh" "$ROOT/scripts/hooks/lib/"tool-{refresh,command}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo v1 > "$M/VERSION"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
echo a > "$M/rust/gate/crates/core/lib.rs"; echo a > "$M/docs/x.md"
for k in checks lane rustc rustc_base memory comments; do echo a > "$M/rust/gate/crates/$k/lib.rs"; done
# the manifests the switch home walks for a command's dependency closure (477 T74): checks builds on core, core on the guard's shared
# crate (the table form too); lane is only a dev-dependency of checks, not in the binary
mkdir -p "$M/rust/guard/shared"; echo a > "$M/rust/guard/shared/lib.rs"; : > "$M/rust/guard/shared/Cargo.toml"
printf '[package]\nname = "c"\n\n[dependencies]\nkaro_gate_core = { path = "../core" }\n\n[dev-dependencies]\nkaro_gate_lane = { path = "../lane" }\n' \
  > "$M/rust/gate/crates/checks/Cargo.toml"
printf '[package]\nname = "k"\n\n[dependencies.karo_shared]\npath = "../../../guard/shared"\n' > "$M/rust/gate/crates/core/Cargo.toml"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base && git -C "$M" branch develop
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; L="$M/.worktrees/b1"
git -C "$M" worktree add -q --detach "$C"
# the registry as the pool writes it (serde_json, pretty): the builder's tree, then the coordinator's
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
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\necho "own $*"\n' > "$CARGO_TARGET_DIR/tool/$b"; chmod +x "$CARGO_TARGET_DIR/tool/$b"; done
EOF
cat > "$TMP/cargo-tools" <<'EOF'
#!/usr/bin/env bash
v=$(cat VERSION); echo "$v" >> "$OWN_CALLS.tools"
[ -e BREAK ] && exit 101
mkdir -p "$CARGO_TARGET_DIR/tool"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "develop %s guard"\n' "$v" > "$CARGO_TARGET_DIR/tool/karo-guard"
for b in karo-gate karo-rust; do printf '#!/usr/bin/env bash\ncase " $* " in *" handed "*) echo "$KARO_GATE_KEPT|$KARO_GATE_TREE|$KARO_GATE_BUILD"; exit ;; *" fresh "*) echo "fresh=$KARO_GATE_FRESH"; exit ;; esac\necho "develop %s %s $*"\n' "$v" "$b" > "$CARGO_TARGET_DIR/tool/$b"; done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
chmod +x "$TMP/cargo-own" "$TMP/cargo-tools"
TOOLS="$TMP/tools"
export KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo-tools" OWN_CALLS="$TMP/own-calls" \
  KARO_GATE_TARGET="$TMP/own-target" KARO_GATE_CARGO="$TMP/cargo-own"
refresh() { KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 "$C/scripts/gates/karo-gate.sh" > /dev/null 2>&1; }  # the runners' query: waits
# tree [<rev>]: the builder's tree afresh at <rev> (develop), its own target empty, as a handout leaves it
tree() {
  git -C "$C" worktree remove --force "$L" 2>/dev/null; rm -rf "$L" "$TMP/b1-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$L" "${1:-develop}" 2>/dev/null
}
owns() { { wc -l < "$OWN_CALLS"; } 2>/dev/null | tr -d ' ' || echo 0; }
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
# A PROMOTION'S karo-rust (516 T54): the check tree at a snapshot that leaves that program's own crates as develop has them runs develop's
# kept one, and so does one that changes them (the GM, 2026-12-24): no tool is built there.
K="$M/.worktrees/check"
snapshot() { staging "$@"; git -C "$C" worktree remove --force "$K" 2>/dev/null; rm -rf "$K" "$TMP/check-target" "$OWN_CALLS"
  git -C "$C" worktree add -q --detach "$K" staging 2>/dev/null; }
kgate() { KARO_TOOLS_WAIT_SECS=2 KARO_GATE_TARGET="$TMP/check-target" "$K/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/k.err"; }
waited() { grep -c "waiting for" "$TMP/k.err"; }
snapshot c1 rust/guard/shared/lib.rs c1
is "a snapshot of a crate karo-rust only builds on: develop's kept one" "develop v11 karo-rust y" "$(kgate rust y)"
is "...no build of its own, no wait" "0 0" "$(owns) $(waited)"
is "...and karo-gate, of the same snapshot, is the kept one too" "develop v11 karo-gate x 0" "$(kgate x) $(owns)"
git -C "$K" commit -q --allow-empty -m "a change taken out"; rm -rf "$TMP/check-target" "$OWN_CALLS"
is "a snapshot off both branches: the kept one still" "develop v11 karo-rust y 0" "$(kgate rust y) $(owns)"
for k in rustc rustc_base memory comments core; do
  snapshot "c-$k" "rust/gate/crates/$k/lib.rs" c2
  is "a snapshot of the $k crate: the kept one, no build and no wait" "develop v11 karo-rust y 0 0" "$(kgate rust y) $(owns) $(waited)"
done
# A CHECK THAT COMPILES NOTHING WAITS FOR NO BUILD (516 T21): a builder's first call stood over three minutes behind a shared build
slots9() { env -u KARO_BUILD_TOKENS -u KARO_BUILD_TOKENS_RESERVED -u KARO_BUILD_TOKENS_EXPRESS -u KARO_BUILD_SLOT_HELD -u CARGO_MAKEFLAGS -u KARO_BUILD_CRITICAL \
  KARO_MEM_CGROUP="$TMP/no-cgroup" KARO_BUILD_SLOT_DIR="$TMP/slots9" KARO_BUILD_SLOT_NOTICE=100000 KARO_BUILD_SLOT_POLL=0.1 "$@"; }
said() { local _; for _ in $(seq 300); do grep -q "$1" "$2" 2>/dev/null && { echo yes; return 0; }; sleep 0.1; done; echo no; }  # <words> <file>: in it within 30 s
# at9 <file> [VAR=value ...]: a gate call of the builder's tree, detached: AT9 its pid, its answer in <file>, what it says in <file>.err
at9() { local f=$1; shift; slots9 KARO_GATE_TARGET="$TMP/b1-target" "$@" "$L/scripts/gates/karo-gate.sh" x > "$f" 2> "$f.err" & AT9=$!; }
ended9() { local _; for _ in $(seq 300); do kill -0 "$1" 2>/dev/null || { echo ended; return 0; }; sleep 0.1; done; kill "$1"; echo waiting; }
printf '#!/usr/bin/env bash\necho "$*" >> "%s/phases"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
develop v17 rust/gate/lib.rs v17; slots9 KARO_TOOLS_DIR="$TOOLS" HOME="$TMP" KARO_TOOLS_CARGO="$TMP/cargo-held" bash "$C/scripts/hooks/lib/tool-source.sh" check "$C"
until_there "$TMP/began.v17"; tree
is "as built, develop's build compiling: the newest kept build its HEAD holds, at once" "ended develop v11 karo-gate x" \
  "$(at9 "$TMP/a17" KARO_GATE_AS_BUILT=1; ended9 $AT9) $(cat "$TMP/a17")"
is "...nothing waited for" 0 "$(wc -c < "$TMP/a17.err")"
# THE BUILD HANDED ON (S2225): the path an earlier call answered is run unasked, the sources not walked. Would catch it asked again, a
# path to another program or to none believed, and the path handed on to whatever the program starts.
mkdir "$TMP/handed"; printf '#!/usr/bin/env bash\necho "handed $* ${KARO_GATE_AS_BUILT:-} ${KARO_STEP_SPANS:-none}"\n' > "$TMP/handed/karo-gate"; chmod +x "$TMP/handed/karo-gate"
handed17() { local p=$1; shift; KARO_GATE_AS_BUILT="$p" KARO_STEP_SPANS="$TMP/spans" KARO_GATE_TARGET="$TMP/b1-target" slots9 "$L/scripts/gates/karo-gate.sh" "$@"; }
is "as built, a build handed on: that one, the program told only that it is as built" "handed x 1 none" "$(handed17 "$TMP/handed/karo-gate" x)"
is "...its start logged to the caller's file" 1 "$(grep -cE '^tool-start:[0-9.]+:[0-9.]+:0:karo-gate$' "$TMP/spans")"
is "...another program asked for: its own is looked for" "develop v11 karo-rust y" "$(handed17 "$TMP/handed/karo-gate" rust y)"
cp "$TMP/handed/karo-gate" "$TMP/handed/karo-gate-checks"
is "...the program of the verb's own area: that one" "handed check y 1 none" "$(handed17 "$TMP/handed/karo-gate-checks" check y)"
is "...of another area's verb: asked for" "develop v11 karo-gate land" "$(handed17 "$TMP/handed/karo-gate-checks" land)"
is "...a path to none: the same, and each start logged" "develop v11 karo-gate x 5" "$(handed17 "$TMP/gone/karo-gate" x) $(wc -l < "$TMP/spans")"
# S2502: would catch the ask of a test run handed on to the launchers its tests start
is "...asked for this program alone: it runs, and is told nothing of it" "handed x  none" "$(KARO_GATE_RUN_AS_BUILT="$TMP/handed/karo-gate" handed17 1 x)"
mkdir "$TMP/hid"; mv "$TOOLS"/good* "$TMP/hid/"  # beside a kept build no call waits
at9 "$TMP/b17" KARO_TOOL_PHASE_GATE="$TMP/phase-gate"; said "waiting for the shared build of develop's tools" "$TMP/b17.err" > /dev/null
: > "$TMP/go.v17"
is "any other call, with none kept, waits for it" "ended develop v17 karo-gate x" "$(ended9 $AT9) $(cat "$TMP/b17")"
is "...and its wait is a Phase line of the tree's own" 1 "$(grep -c -- "--root $L .*tool-wait:[0-9.]*:[0-9.]*:0:karo-gate" "$TMP/phases")"
own17="$TMP/b1-target/tool/karo-gate"; mkdir -p "${own17%/*}"; printf '#!/usr/bin/env bash\necho "own $*"\n' > "$own17"; chmod +x "$own17"
at9 "$TMP/c17" KARO_GATE_AS_BUILT=1
is "as built, the tree's own build current: that one" "ended own x" "$(ended9 $AT9) $(cat "$TMP/c17")"
touch -d '-1 day' "$own17"; git -C "$C" update-ref -d refs/heads/develop; at9 "$TMP/d17" KARO_GATE_AS_BUILT=1
is "as built, the tools off: the tree's own, stale, and none built" "ended own x 0" "$(ended9 $AT9) $(cat "$TMP/d17") $(grep -c "" "$TMP/d17.err")"
# S2286: would catch a tool run past `started`, whose tests then write their own steps to the file of the checks that run them
is "every exec of a chosen build goes by started" 0 "$(grep -E '^ *([a-z]+; )?exec "\$(TOOLS_BIN|RUN|handed)" ' "$L/scripts/gates/karo-gate.sh" | grep -vc 'started; exec')"
[ "$FAILED" -eq 0 ] && echo "test-karo-gate.15.sh: all passed"
exit "$FAILED"
