#!/usr/bin/env bash
# test-one-build.sh - THE TOOLS ARE COMPILED IN ONE PLACE (the GM, 2026-12-24: "develop will compile the canonical copies of the tools,
# and then we use those ... We don't want everyone to compile their own version"). karo-gate and its parts, karo-guard, karo-rust, l7r-embed and l7r-browser are
# built by develop's refresh, and every other caller runs that kept copy (`tools_which`, scripts/hooks/lib/tool-source.sh). This suite
# reads the repository for a line that compiles one of them, calls the launchers' build functions or asks for a tree's own build, and
# is red on one in a file not on the list below. A new place is no row for its author to add: it runs develop's copy - by the launcher,
# or `$TOOLS/good/<name>` - unless the GM agrees an exception, whose reason is then its row.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}

# THE LIST: <file>|<why it may hold such a line>
LIST="scripts/hooks/lib/tool-refresh.sh|the one place: develop's refresh compiles the three, and after them the search and browser programs
scripts/hooks/lib/tool-source.sh|starts that refresh, and holds the question which copy a call runs
scripts/hooks/lib/tool-store.sh|hands a build already made to the next that wants it; compiles nothing
scripts/hooks/lib/build-slot.sh|reads the words a held slot was signed with; compiles nothing
rust/gate/crates/rustc/src/rustc/slot.rs|reads those words too, for the same line; compiles nothing
scripts/gates/karo-gate.sh|a builder's cheap build, the two drawing programs until 526 has them built once, and KARO_GATE_OWN_BUILD=1; it asks tools_no_compile first
scripts/hooks/karo-guard.sh|the same for the guard, KARO_GUARD_OWN_BUILD=1; it asks tools_no_compile first
"

# what a compile of a tool looks like: cargo building a tool's package or by the tools' profile, whatever cargo is called; the build
# functions of the launchers and of the refresh; a call that asks a launcher for the tree's own build, or gives the guard a target of its own
# (by the end of a package's name: the search and browser programs begin as their own project names them)
PLACES='build [^|;]*(-p|--package)[ =]"?[a-z0-9]+_(gate|guard|rust|embed|browser)([^a-z_]|$)'
PLACES+='|build [^|;]*(-p|--package)[ =]"?karo_gate_rustc'
PLACES+='|cargo[})"]* build [^|;]*--profile'
PLACES+='|(^|[^a-z_])(own_detached|detached_build|tools_compile|tools_build|tools_refresh|tools_cargo_build|tools_side_build|tools_side_compile|tool_store_turn)([^a-z_]|$)'
PLACES+='|KARO_(GATE|GUARD)_OWN_BUILD=1 +([A-Z0-9_]+=[^ ]* +)*("?[$./a-z{][^ ]*karo-g(ate|uard)\.sh|make |"?\$[({]?MAKE)'
PLACES+='|export [^|;]*KARO_(GATE|GUARD)_OWN_BUILD|KARO_GUARD_TARGET="?\$HOME'

# places <root>: the files of <root> that hold such a line, comments, prose, records and tests left out
places() {
  git -C "$1" grep --untracked -nIE -e "$PLACES" -- ':!docs' ':!specs' ':!research' ':!tests' ':!*.md' ':!*tests.rs' ':!*/tests/*' 2>/dev/null \
    | grep -vE '^[^:]+:[0-9]+:[[:space:]@]*(#|//|: ")' | cut -d: -f1 | sort -u
}
listed() { cut -d'|' -f1 <<< "$LIST" | sort; }
# new_places <root>: each place off the list, and what to do with it
new_places() {
  local f
  while IFS= read -r f; do
    [ -z "$f" ] || echo "$f compiles a tool: run develop's kept copy instead, by scripts/gates/karo-gate.sh or scripts/hooks/karo-guard.sh"
  done < <(comm -23 <(places "$1") <(listed))
}

# 1. the repository as it stands
is "no file off the list compiles a tool" "" "$(new_places "$ROOT")"
is "every file on the list still holds such a line (one that does not: take its row out)" "" "$(comm -13 <(places "$ROOT") <(listed))"
is "every row gives its reason" "" "$(awk -F'|' 'length($2) < 20 { print $1 }' <<< "$LIST")"

# 2. the reading finds each way a new place may do it, and passes what only names one
git init -q "$TMP/r"; mkdir -p "$TMP/r/scripts"
found() { # <label> <line> <found|passed>
  printf '%s\n' "$2" > "$TMP/r/scripts/new.sh"
  is "$1: $3" "$3" "$([ -n "$(new_places "$TMP/r")" ] && echo found || echo passed)"
}
found "cargo building the guard's package" 'cargo build --release -p karo_guard' found
found "cargo by a variable, the gate's package" 'CARGO_TARGET_DIR=$t "$cargo" build --quiet -p karo_gate' found
found "karo-rust's package" '"$CARGO" build --package=karo_gate_rustc' found
found "the tools' profile over a manifest" '"$cargo" build --manifest-path rust/Cargo.toml --profile tool' found
found "a launcher's build function" '  own_detached' found
found "the refresh's own, called from elsewhere" 'tools_build "$clone" "$sha"' found
found "a call that asks for the tree's own gate" 'KARO_GATE_OWN_BUILD=1 "$root/scripts/gates/karo-gate.sh" check x' found
found "the search program's package" 'cargo build --release -p l7r_embed' found
found "the browser program's" '"$cargo" build -p l7r_browser' found
found "a make that asks for it" 'KARO_GATE_OWN_BUILD=1 make decide' found
found "a setting exported for every later call" 'export KARO_GUARD_OWN_BUILD=1' found
found "a target of its own for the guard" 'export KARO_GUARD_TARGET="$HOME/.cache/l7r-cargo-target/mine"' found
found "a comment" '# cargo build -p karo_guard' passed
found "a message that names the setting" 'echo "KARO_GATE_OWN_BUILD=1 builds and runs the tree'"'"'s own"' passed
found "an engine's build" 'cargo build --release -p l7r_building_maps' passed
found "a call of the launcher" 'KARO_GATE_TOOLS=1 scripts/gates/karo-gate.sh check x' passed
rm "$TMP/r/scripts/new.sh"; printf 'tool:\n\t@cargo build --profile tool -p karo_gate\n' > "$TMP/r/Makefile"
is "a make recipe: found, and what to run instead said" \
  "Makefile compiles a tool: run develop's kept copy instead, by scripts/gates/karo-gate.sh or scripts/hooks/karo-guard.sh" "$(new_places "$TMP/r")"

# 3. each launcher asks which copy runs in one place, and the refusal stands ahead of its first compile
line() { grep -nE -m1 -e "$2" "$ROOT/$1" | cut -d: -f1; }
for f in scripts/gates/karo-gate.sh scripts/hooks/karo-guard.sh; do
  is "$f asks tools_which once" 1 "$(grep -cE '^[^#]*tools_which "' "$ROOT/$f")"
  refuse=$(line "$f" '^[^#]*! tools_no_compile'); first=$(line "$f" '^[^#]*("\$cargo" build|KARO_GUARD_DETACHED=\$secs .*setsid)')
  is "$f refuses ahead of its first compile" yes \
    "$([ -n "$refuse" ] && [ -n "$first" ] && [ "$refuse" -lt "$first" ] && echo yes || echo "no: ${refuse:-none}, ${first:-none}")"
done
# and the refusal is one line, naming the copy to use, in a tree that runs develop's and in no other
refusal() { ( . "$ROOT/scripts/hooks/lib/tool-source.sh"; TOOLS=/t TOOLS_WHICH=$1; tools_no_compile "$TMP/$2" karo-gate 2>&1; echo "rc $?" ); }
got=$(refusal kept coordinator)
is "a tree that runs develop's copy: refused in one line" "2 rc 0" "$(wc -l <<< "$got" | tr -d ' ') $(tail -n 1 <<< "$got")"
case $got in *"refused - coordinator compiles no karo-gate: it runs develop's kept copy, /t/good/karo-gate"*) got=named ;; esac
is "...which names the copy it runs" named "$got"
is "a builder's tree: not refused" "rc 1" "$(refusal builder b1)"
# promotion's check tree is one that runs develop's whatever it is asked, and whatever the tools are
never() { ( . "$ROOT/scripts/hooks/lib/tool-source.sh"; TOOLS=$TMP/none; tools_which "$1" karo-gate own; echo "$TOOLS_WHICH${TOOLS_ASKED:+ asked}" ); }
for t in check b1; do mkdir -p "$TMP/as/.worktrees/$t" "$TMP/as/.git/worktrees/$t"; echo "gitdir: $TMP/as/.git/worktrees/$t" > "$TMP/as/.worktrees/$t/.git"; done
is "promotion's check tree, its own build asked and the tools off: none compiled still" "kept, own" "$(never "$TMP/as/.worktrees/check"), $(never "$TMP/as/.worktrees/b1")"

[ "$FAILED" -eq 0 ] && echo "test-one-build.sh: all passed"
exit "$FAILED"
