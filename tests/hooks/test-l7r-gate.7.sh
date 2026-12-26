#!/usr/bin/env bash
# test-l7r-gate.7.sh - the seventh shard of l7r-gate.sh's suite: A PAPERWORK DISPATCH'S TREE RUNS THE KEPT SHARED BUILD
# (`rust/gate/crates/task_base/src/paperwork_tree.rs`). A scratch checkout in the new shape - the coordinator's tree under its `.worktrees/`,
# the registry naming it - with a paperwork tree beside it (its own git directory holding the mark `l7r-paperwork`) and a hand tree
# with no mark: the marked tree's `l7r-gate` is the kept shared build though the coordinator's stands beside it, run unbuilt with the
# tree as its own; with none kept it is refused, the coordinator's own never run and nothing compiled; the unmarked tree's runs its own where the tools are off.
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
cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/"build-slot{,-pool}.sh "$ROOT/scripts/hooks/lib/tool-store.sh" "$ROOT/scripts/hooks/lib/put-back.sh" "$M/scripts/hooks/lib/"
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
export L7R_GATE_TARGETS="$TMP/targets" L7R_TOOLS_DIR="$TMP/tools"  # never the account's own tools
printf '#!/usr/bin/env bash\necho "$*" >> "%s/cargo-calls"\nexit 101\n' "$TMP" > "$TMP/cargo"; chmod +x "$TMP/cargo"; export L7R_GATE_CARGO="$TMP/cargo"
built "$TMP/targets/coordinator" coordinator

# no shared build kept, and none to come (the tools off here): refused, never the coordinator's own, nothing compiled
err=$("$P/scripts/gates/l7r-gate.sh" --version 2>&1); rc=$?
is "a paperwork tree with no kept build: refused, which copy to run said" "1 l7r-gate.sh: refused - paperwork-spec-cycle-481 compiles no l7r-gate: it runs develop's kept copy, $TMP/tools/good/l7r-gate, and none is there (why: $TMP/tools/build.log; mend it on develop, whose next refresh builds it); a builder's tree tries a change of the tool" \
  "$rc $(tail -n 1 <<< "$err")"
is "and its l7r-rust too" 1 "$("$P/scripts/gates/l7r-gate.sh" rust test > /dev/null 2>&1; echo $?)"
is "L7R_GATE_OWN_BUILD=1 is no way round it there" 1 "$(L7R_GATE_OWN_BUILD=1 "$P/scripts/gates/l7r-gate.sh" --version > /dev/null 2>&1; echo $?)"
is "a hook's query is skipped" 75 "$(L7R_GATE_HOOK=1 "$P/scripts/gates/l7r-gate.sh" --version > /dev/null 2>&1; echo $?)"
is "no cargo in any of them" no "$([ -e "$TMP/cargo-calls" ] && echo yes || echo no)"
# a shared build kept, the coordinator's still there
T="$TMP/tools"; rm -rf "$T"; sha=$(git -C "$M" rev-parse HEAD); mkdir -p "$T/good.$sha"
for b in l7r-gate l7r-rust; do printf '#!/usr/bin/env bash\necho "kept $L7R_GATE_TREE $*"\n' > "$T/good.$sha/$b"; chmod +x "$T/good.$sha/$b"; done
echo "$sha" > "$T/good.$sha/commit"; echo "$C" > "$T/good.$sha/clone"; ln -s "good.$sha" "$T/good"; echo "$C" > "$T/on"
mkdir -p "$C/docs/settings"; printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > "$C/docs/settings/switches.json"
git -C "$M" branch -q develop
kept() { L7R_TOOLS_DIR="$T" "$P/scripts/gates/l7r-gate.sh" "$@" 2>&1; }
is "a paperwork tree runs the kept shared build, not the coordinator's" "kept $P --version" "$(kept --version)"
is "and its l7r-rust, and nothing said" "kept $P test" "$(kept rust test)"
is "the match is kept in the tree's own git directory" 1 "$(ls -d "$(git -C "$P" rev-parse --absolute-git-dir)"/.tools-same.l7r-gate | wc -l)"
is "named where the fresh one is asked" "$T/good.$sha/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 kept)"
echo b >> "$P/rust/gate/lib.rs"
is "its sources match no kept build: develop's good one" "kept $P --version" "$(kept --version)"
git -C "$P" checkout -q -- rust
# the unmarked tree, the tools off, its own target a built binary: its own; the marked one is refused though it has one
printf '{\n  "hand-in-base": {\n    "state": "origin"\n  }\n}\n' > "$C/docs/settings/switches.json"; built "$TMP/own-u" own
is "a hand tree with no mark, the tools off, runs its own build" "own $U --version" \
  "$(L7R_GATE_TARGET="$TMP/own-u" "$U/scripts/gates/l7r-gate.sh" --version 2>&1)"
is "a paperwork tree, the tools off: refused" 1 "$(L7R_GATE_TARGET="$TMP/own-u" "$P/scripts/gates/l7r-gate.sh" --version > /dev/null 2>&1; echo $?)"
is "no cargo in any of them" no "$([ -e "$TMP/cargo-calls" ] && echo yes || echo no)"
exit "$FAILED"
