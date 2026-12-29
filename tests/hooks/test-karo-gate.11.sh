#!/usr/bin/env bash
# test-karo-gate.11.sh - the eleventh shard of karo-gate.sh's suite: A LIGHT BUILDER'S TREE BUILDS NOTHING (497 T09). A scratch checkout with
# a light tree and a Rust one: the light tree's `karo-gate` and `karo-rust` are the kept shared build, its tool source edited or not; with
# no build kept it is refused, a hook's query skipped, and no cargo is ever run; an engine is refused; its guard is the kept one too.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset KARO_GATE_FRESH KARO_GATE_PRINT_FRESH KARO_GATE_TOOLS KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_HOOK KARO_GUARD_FRESH KARO_GUARD_PRINT_FRESH KARO_GUARD_TARGET KARO_GUARD_CARGO
M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/rust/gate" "$M/rust/guard" "$M/.cargo" "$M/.settings"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"; cp -r "$ROOT/scripts/hooks/lib" "$M/scripts/hooks/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; L="$M/.worktrees/light1"
for t in "$C" "$L"; do git -C "$M" worktree add -q --detach "$t"; done
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$C" > "$M/.git/builder-pool.json"
# cargo is a trap: any call of it leaves a file
printf '#!/usr/bin/env bash\ntouch "%s/cargo-ran"\nexit 1\n' "$TMP" > "$TMP/cargo"; chmod +x "$TMP/cargo"
export KARO_TOOLS_DIR="$TMP/tools" KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo" KARO_TOOLS_CARGO="$TMP/cargo"
gate() { "$L/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }

gate --version; is "no shared build: refused" 1 "$?"
KARO_GATE_HOOK=1 gate --version; is "a hook's query is skipped" 75 "$?"
for engine in browser embed building-maps hamlet; do gate "$engine" x; is "the engine $engine is refused" 1 "$?"; done
# S1824: the refusal sends a task that needs one to light.md, which tells both ends, never to the hand-in alone (S1572)
case "$("$L/scripts/gates/karo-gate.sh" hamlet x 2>&1)" in *'goes to one as docs/instructions/builder/light.md says'*) said=yes ;; *) said=no ;; esac
is "it names light.md" yes "$said"
# a shared build kept for this clone
sha=$(git -C "$M" rev-parse HEAD); mkdir -p "$TMP/tools/good.$sha"
for b in karo-gate karo-rust karo-guard; do printf '#!/usr/bin/env bash\necho "kept %s $*"\n' "$b" > "$TMP/tools/good.$sha/$b"; chmod +x "$TMP/tools/good.$sha/$b"; done
echo "$sha" > "$TMP/tools/good.$sha/commit"; echo "$C" > "$TMP/tools/good.$sha/clone"; ln -s "good.$sha" "$TMP/tools/good"; echo "$C" > "$TMP/tools/on"
# the tools stay on only where develop is there
git -C "$M" branch -q develop
is "the kept build runs" "kept karo-gate --version" "$(gate --version)"
is "and its karo-rust" "kept karo-rust base" "$(gate rust base)"
# 519 T07: the record's places are named for the push checks too, which build the record in their own process, and for no other of the rest
mv "$TMP/tools/good.$sha/karo-gate" "$TMP/kept-gate"
printf '#!/usr/bin/env bash\necho "places ${KARO_RECORD_PLACES_DIR:+named}"\n' > "$TMP/tools/good.$sha/karo-gate"; chmod +x "$TMP/tools/good.$sha/karo-gate"
is "the push checks are told the record's places" "places named" "$(env -u KARO_RECORD_PLACES_DIR "$L/scripts/gates/karo-gate.sh" push-checks x 2>/dev/null)"
is "the measurements are told the places" "places named" "$(env -u KARO_RECORD_PLACES_DIR "$L/scripts/gates/karo-gate.sh" measure x 2>/dev/null)"
is "a push gate is told none" "places " "$(env -u KARO_RECORD_PLACES_DIR "$L/scripts/gates/karo-gate.sh" push-gate skip x 2>/dev/null)"
mv "$TMP/kept-gate" "$TMP/tools/good.$sha/karo-gate"
echo '// a comment' >> "$L/rust/gate/lib.rs"
is "a tool source edited: the kept build still" "kept karo-gate --version" "$(gate --version)"
is "named where the fresh one is asked" "$TMP/tools/good.$sha/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 gate)"
is "its guard is the kept one" "kept karo-guard messages store" "$(HOME="$TMP/home" KARO_GATE_TARGET= bash "$L/scripts/hooks/karo-guard.sh" messages store 2>/dev/null)"
# 500 T18: A GUARD'S SUITE IN A LIGHT TREE RUNS THE KEPT GUARD - its shim names the tree's target and the real cargo, which made the
# wrapper read a fixture and build (500 T04: 119 of 128 context-cap-hooks cases red); the shim, HOME moved as parts.sh moves it, the
# guard edited (stale beside any build), still runs the kept one. The shim reads the real home's tools, so the fixture's are named
mkdir -p "$L/tests/hooks" && cp "$ROOT/tests/hooks/guard-shim.sh" "$L/tests/hooks/" && ln -s guard-shim.sh "$L/tests/hooks/fx-hooks.sh"
echo '// a comment' >> "$L/rust/guard/lib.rs"
is "a light tree's suite shim runs the kept guard" "kept karo-guard --only fx-hooks PreToolUse" \
  "$(HOME="$TMP/home" KARO_GATE_TARGET= KARO_GUARD_TARGET="$TMP/gtarget" KARO_GUARD_CARGO="$TMP/cargo" "$L/tests/hooks/fx-hooks.sh" pretool < /dev/null 2>/dev/null)"
is "no cargo ran" no "$([ -e "$TMP/cargo-ran" ] && echo yes || echo no)"
# ...and the tools it names, with none set: the real home's in a light tree, as the wrapper's light rule reads them; none in a Rust one
real=$(getent passwd "$(id -u)" | cut -d: -f6)
for t in light2 b3; do
  mkdir -p "$TMP/$t/tests/hooks" "$TMP/$t/scripts/hooks" && cp "$ROOT/tests/hooks/guard-shim.sh" "$TMP/$t/tests/hooks/"
  ln -s guard-shim.sh "$TMP/$t/tests/hooks/fx-hooks.sh"
  printf '#!/usr/bin/env bash\necho "tools [${KARO_TOOLS_DIR:-}]"\n' > "$TMP/$t/scripts/hooks/karo-guard.sh"; chmod +x "$TMP/$t/scripts/hooks/karo-guard.sh"
done
is "a light tree's shim names the real home's tools" "tools [$real/.cache/l7r-tools]" "$(env -u KARO_TOOLS_DIR HOME="$TMP/home" "$TMP/light2/tests/hooks/fx-hooks.sh" pretool)"
is "a Rust tree's shim names none" "tools []" "$(env -u KARO_TOOLS_DIR HOME="$TMP/home" "$TMP/b3/tests/hooks/fx-hooks.sh" pretool)"
exit "$FAILED"
