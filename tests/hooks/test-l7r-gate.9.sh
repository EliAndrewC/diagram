#!/usr/bin/env bash
# test-l7r-gate.9.sh - the ninth shard of l7r-gate.sh's suite: A SCRATCH TREE OF THE TOOLS NEVER COMPILES (494 T70). A scratch
# checkout in the new shape - the coordinator's tree, the registry naming it - with a filing's scratch tree under its git directory
# (`.git/l7r-file-staged-<pid>`): git's merge of two sides' plan-review.json there runs the merge driver by that tree's launcher,
# which runs the build that started the filing, else the kept good build, else the coordinator's, and with none refuses - a fake
# cargo records any build.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_HOOK L7R_GATE_STARTED L7R_GATE_OWN_BUILD

M="$TMP/main"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks/lib" "$M/rust/gate" "$M/rust/guard" "$M/specs/f"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"tool-{source,refresh}.sh "$ROOT/scripts/hooks/lib/lld-path.sh" "$ROOT/scripts/hooks/lib/build-slot.sh" "$ROOT/scripts/hooks/lib/tool-store.sh" "$M/scripts/hooks/lib/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; echo a > "$M/rust/gate/lib.rs"; echo a > "$M/rust/guard/lib.rs"
echo 'specs/*/plan-review.json merge=plan-review' > "$M/.gitattributes"; echo '{"base": 1}' > "$M/specs/f/plan-review.json"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm base
git -C "$M" config merge.plan-review.driver 'L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh plan merge-record %O %A %B'
echo .worktrees/ >> "$M/.git/info/exclude"
C="$M/.worktrees/coordinator"; S="$M/.git/l7r-file-staged-99"; N="$M/.git/worktrees/coordinator/l7r-rows-filed"; U="$M/.worktrees/l7r-by-hand"
for side in ours theirs; do
  git -C "$M" checkout -q -B "$side" main; echo "{\"$side\": 1}" > "$M/specs/f/plan-review.json"; git -C "$M" commit -qam "$side"
done
git -C "$M" checkout -q main
for t in "$C" "$S" "$N" "$U"; do git -C "$M" worktree add -q --detach "$t"; done
printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$C" > "$M/.git/builder-pool.json"
# a built binary: it merges a record by writing whose build it is, and else says that, the tree it was handed and its arguments
built() { # <tool directory> <whose>
  mkdir -p "$1"
  for b in l7r-gate l7r-rust; do
    printf '#!/usr/bin/env bash\n[ "$1 ${2:-}" = "plan merge-record" ] && { echo "merged by %s" > "$4"; exit 0; }\n[ "$1" = started ] && { echo "$L7R_GATE_STARTED"; exit 0; }\necho "%s ${0##*/} $L7R_GATE_TREE $*"\n' "$2" "$2" > "$1/$b"; chmod +x "$1/$b"
  done
  touch -d '+1 hour' "$1/"*
}
printf '#!/usr/bin/env bash\necho "$*" >> "%s/cargo-calls"\nexit 101\n' "$TMP" > "$TMP/cargo"; chmod +x "$TMP/cargo"
export L7R_GATE_TARGETS="$TMP/targets" L7R_TOOLS_DIR="$TMP/tools" L7R_GATE_CARGO="$TMP/cargo" L7R_BUILD_SLOT_DIR="$TMP/slots"
scratch() { L7R_GATE_TARGET="$TMP/targets/${S##*/}" "$S/scripts/gates/l7r-gate.sh" "$@" 2>&1; }
merged() { # the record as git merges the two sides in the scratch tree
  local t; t=$(cd "$S" && L7R_GATE_TARGET="$TMP/targets/${S##*/}" git merge-tree --write-tree ours theirs 2>/dev/null | head -1)
  git -C "$M" show "$t:specs/f/plan-review.json" 2>/dev/null | head -1
}
cargos() { if [ -e "$TMP/cargo-calls" ]; then wc -l < "$TMP/cargo-calls" | tr -d ' '; else echo 0; fi; }

built "$TMP/targets/coordinator/tool" coordinator
built "$TMP/tools/good.abc" kept; ln -s good.abc "$TMP/tools/good"; echo "$C" > "$TMP/tools/good.abc/clone"; echo "$C" > "$TMP/tools/on"
built "$TMP/b1/tool" started
export L7R_GATE_STARTED="$TMP/b1/tool/l7r-gate"
is "a filing whose two sides both change plan-review.json is merged by the build that started it" "merged by started" "$(merged)"
is "and starts no cargo" 0 "$(cargos)"
is "any command there runs it, the tree its own" "started l7r-gate $S --version" "$(scratch --version)"
is "and its l7r-rust" "started l7r-rust $S test" "$(scratch rust test)"
is "a print-fresh call names it" "$TMP/b1/tool/l7r-gate" "$(L7R_GATE_PRINT_FRESH=1 scratch)"
is "a scratch tree under a worktree's own git directory too" "started l7r-gate $N x" \
  "$(L7R_GATE_TARGET="$TMP/targets/n" "$N/scripts/gates/l7r-gate.sh" x 2>&1)"
export L7R_GATE_STARTED="$TMP/gone/tool/l7r-gate"
is "the starting build gone: the kept good build" "merged by kept" "$(merged)"
rm "$TMP/tools/good"
is "no kept build: the coordinator's" "merged by coordinator" "$(merged)"
rm -rf "$TMP/targets/coordinator"
is "none at all: refused, what to run said" \
  "l7r-gate: no build of l7r-gate to run in the scratch tree $S, which never compiles one (494 T70): build the coordinator's, $C/scripts/gates/l7r-gate.sh --version, and run the command again" "$(scratch x)"
scratch x > /dev/null; is "exit 1" 1 "$?"
L7R_GATE_HOOK=1 scratch x > /dev/null; is "a hook's query: exit 75, its skip" 75 "$?"
is "no cargo in any of them" 0 "$(cargos)"
L7R_GATE_TARGET="$TMP/targets/u" "$U/scripts/gates/l7r-gate.sh" x > /dev/null 2>&1
is "a tree of that name outside the git directory builds its own" 1 "$(cargos)"
# the launcher names the build it runs, for a scratch tree that build makes
built "$TMP/own-u/tool" own
is "a command's build is named to what it starts" "$TMP/own-u/tool/l7r-gate" \
  "$(L7R_GATE_TARGET="$TMP/own-u" "$U/scripts/gates/l7r-gate.sh" started 2>&1)"
exit "$FAILED"
