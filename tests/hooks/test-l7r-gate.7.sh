#!/usr/bin/env bash
# test-l7r-gate.7.sh - the seventh shard of l7r-gate.sh's suite: A PAPERWORK DISPATCH'S TREE RUNS THE COORDINATOR'S BUILD (477 T656;
# `rust/gate/crates/task_base/src/paperwork_tree.rs`). A scratch checkout in the new shape - the coordinator's tree under its `.worktrees/`,
# the registry naming it - with a paperwork tree beside it (its own git directory holding the mark `l7r-paperwork`) and a hand tree
# with no mark: the marked tree's `l7r-gate` is the coordinator's build, run unbuilt with the tree as its own; the unmarked tree, and
# the marked one once the coordinator's build is gone, run their own.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_TARGET L7R_TOOLS_DIR

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate" "$M/rust/guard"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$ROOT/scripts/hooks/lib/tool-store.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; P="$M/.worktrees/paperwork-spec-cycle-481"; U="$M/.worktrees/paperwork-by-hand"
for t in "$C" "$P" "$U"; do git -C "$M" worktree add -q --detach "$t"; done
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$C" > "$M/.git/builder-pool.json"
printf '{"dispatch": "spec-cycle-481", "since": "t"}\n' > "$(git -C "$P" rev-parse --absolute-git-dir)/l7r-paperwork"
# a built binary: it says whose build it is, the tree the launcher handed it and its arguments
built() { # <target> <whose>
  mkdir -p "$1/tool"
  for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "%s $L7R_GATE_TREE $*"\n' "$2" > "$1/tool/$b"; chmod +x "$1/tool/$b"; done
  touch -d '+1 hour' "$1/tool/"*
}
export L7R_GATE_TARGETS="$TMP/targets"
built "$TMP/targets/coordinator" coordinator

is "a paperwork tree runs the coordinator's build, the tree its own" "coordinator $P --version" \
  "$("$P/scripts/gates/l7r-gate.sh" --version 2>&1)"
is "and its l7r-rust too" "coordinator $P test" "$("$P/scripts/gates/l7r-gate.sh" rust test 2>&1)"
# the unmarked tree, its own target a built binary: its own
built "$TMP/own-u" own
is "a hand tree with no mark runs its own build" "own $U --version" \
  "$(L7R_GATE_TARGET="$TMP/own-u" "$U/scripts/gates/l7r-gate.sh" --version 2>&1)"
# the coordinator's build gone: the marked tree's own
rm -rf "$TMP/targets/coordinator"
built "$TMP/own-p" own
is "a paperwork tree with no coordinator's build runs its own" "own $P --version" \
  "$(L7R_GATE_TARGET="$TMP/own-p" "$P/scripts/gates/l7r-gate.sh" --version 2>&1)"
exit "$FAILED"
