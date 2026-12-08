#!/usr/bin/env bash
# test-layout-world.sh - the guards' cases run with the trees of a scratch world of the develop branch layout as their cwd (feature 463
# T113, step 5 unit E1b; plan E1's job 2). `layout-world.sh` builds the world - a bare origin, the main checkout, its trees
# `.worktrees/{coordinator,b1,check,land}` (each `.git` a file), the registry naming the coordinator's - and each case stands in one
# of those trees, through the guard's own link (`tests/hooks/<guard>.sh` -> `guard-shim.sh` -> `l7r-guard --only <guard>`), as a
# session's hook does: the process's cwd and the payload's `cwd` both the tree.
#
# The guards are step 2's units whose answer turns on where a tree stands: main-tree (H1, T011: the mirror is the main checkout, never
# the tree's own top cut at `/.clones/`), no-branch's push to main (H1, T011: the switch record is the coordinator's, read from any
# tree) and new-file's ledger (H11, T021: the main checkout's `.specify/prefixes.jsonl`). Before step 2 (d654dac278, L0's parent) the
# guards took each tree for its own mirror and clone, so section 1's rewrites, section 2's refusals and section 3's ledger reads fail.
# Run: tests/hooks/test-layout-world.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 463 T113 - a new suite: the guards in the new layout's trees.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=tests/hooks/layout-world.sh
. "$HERE/layout-world.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log" HOME="$T/home"; mkdir -p "$HOME"
layout_world "$T" || { echo "FAIL  the scratch world could not be built"; exit 1; }

js() { jq -nc '$ARGS.positional[0]' --args -- "$1"; }
bash_in() { # bash_in <guard> <tree> <command> -> RC, OUT
  OUT=$(cd "$2" && printf '{"session_id":"t","cwd":"%s","tool_name":"Bash","transcript_path":"%s/none.jsonl","tool_input":{"command":%s}}' \
        "$2" "$T" "$(js "$3")" | "$HERE/$1.sh" pretool 2>&1); RC=$?
}
write_in() { # write_in <guard> <tree> <file> -> RC, OUT
  OUT=$(cd "$2" && printf '{"session_id":"t","cwd":"%s","tool_name":"Write","transcript_path":"%s/none.jsonl","tool_input":{"file_path":%s,"content":"x"}}' \
        "$2" "$T" "$(js "$3")" | "$HERE/$1.sh" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }
untouched() { case "$OUT" in *updatedInput*) printf 'FAIL  %s - rewrote: %s\n' "$1" "$OUT"; FAIL=$((FAIL+1));;
              *) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; esac; }
name() { printf '%s' "${1#"$LW_MAIN"/}"; }

echo "--- 0. the world is the new shape ---"
for t in $LW_TREES; do
  [ -f "$t/.git" ] && [ "$(git -C "$t" rev-parse --path-format=absolute --git-common-dir)" = "$LW_MAIN/.git" ] \
    && { printf 'ok    %s is a worktree of the main checkout\n' "$(name "$t")"; PASS=$((PASS+1)); } \
    || { printf 'FAIL  %s is no worktree of the main checkout\n' "$(name "$t")"; FAIL=$((FAIL+1)); }
done

echo "--- 1. main-tree: the mirror is the main checkout, from every tree (H1) ---"
for t in $LW_TREES; do
  bash_in main-tree-hooks "$t" "cd $LW_MAIN && echo x > f"
  check "$(name "$t"): a cd into the main checkout, then a write -> rewritten" 0 "$RC"
  says "  ...the cd now names the coordinator's tree" "\"command\":\"cd $LW_COORD && echo x > f\""
  bash_in main-tree-hooks "$t" "echo x > $LW_MAIN/f"
  check "$(name "$t"): a write that names the main checkout -> refused" 2 "$RC"
  says "  ...naming the file" "Named: $LW_MAIN/f"
  bash_in main-tree-hooks "$t" "echo x > f"
  check "$(name "$t"): a write standing in the tree itself -> allowed" 0 "$RC"
  untouched "  ...and not rewritten: the tree is no mirror"
done

echo "--- 2. no-branch: a push to main reads the coordinator's switch record, from every tree (H1) ---"
mkdir -p "$LW_COORD/docs/settings" && echo '{"hand-in-base": {"state": "staged"}}' > "$LW_COORD/docs/settings/switches.json"
for t in $LW_TREES $LW_MAIN; do
  bash_in no-branch-hooks "$t" "git push origin HEAD:main"
  check "$(name "$t"): git push origin HEAD:main under a staged hand-in base -> refused" 2 "$RC"
  says "  ...naming the staged route" "make file-staged MSG="
done

echo "--- 3. new-file: a tree reads the main checkout's prefix ledger (H11) ---"
mkdir -p "$LW_MAIN/.specify"
echo '{"kind": "question", "prefix": 244, "key": "new"}' > "$LW_MAIN/.specify/prefixes.jsonl"
for t in $LW_COORD $LW_B1; do
  mkdir -p "$t/research/questions"
  write_in new-file-hooks "$t" "$t/research/questions/0244-new.html"
  check "$(name "$t"): a question on the prefix the ledger reserved for it -> allowed" 0 "$RC"
  write_in new-file-hooks "$t" "$t/research/questions/0245-other.html"
  check "$(name "$t"): a question on a prefix the ledger never reserved -> refused" 2 "$RC"
  says "  ...naming make reserve" "make reserve KIND=question"
done

echo
echo "test-layout-world: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
