#!/usr/bin/env bash
# Tests for sync-with-main.sh - the route decision, the mirror refresh, and the gated/direct pushes
# (feature 130; rust/guard/guide/04-writing-a-guard.md: the route decision is a guard, so it ships with its test).
# Run: tests/hooks/test-sync-with-main.sh   (exit 0 = all green). Runs under `make hooks-test`, which
# derives this companion's name from the script's (test-<script>).
#
# The fixture stands in for the whole topology: a bare "github" repository, a MAIN checkout that is
# its mirror, and the coordinator's TREE c, a worktree of the checkout at main/.worktrees/c that the pool's registry names
# (476 T56: the develop branch layout, the old shape's clone under main/.clones/ gone). CLONE_MAIN, CLONE_GITHUB, CI_ROUTE and
# CI_MERGE are the script's test seams - the real route decision calls `make ci-status ROUTE=1`,
# which needs the whole skill and is tested in tests/ci/; here the seam supplies the answer.
set -uo pipefail
# the suite's own runs start clean: the lane's make land (once 451 T88's land-alone's) exports SYNC_BACKUP=off and
# L7R_LAND_ALONE=1, which every scratch run here would otherwise inherit (cases 10-11 then saw no backup); and a caller's
# L7R_GATE_STALE_OK read as the hook's own in case 43's sync-in by hand (511 T18, 2026-12-23)
unset SYNC_BACKUP L7R_LAND_ALONE L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_TOOLS
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SYNC="$HERE/../../scripts/sync-with-main.sh"
source "$HERE/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
source "$HERE/cited-idents.sh"  # cited_idents <dest>: the docs/process/<IDENT>/ directories scripts/ cites, copied into a fixture (481 T07)
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
# GUARD_EDIT_OK: feature 170 - sync-with-main.sh RECORDS now (its GATE_STAMP_OK escape was the third
# silent permit), so this suite writes into a throwaway log rather than the live census. Caught by the
# derived isolation check the moment the guard started recording, which is the point of deriving it.
export GUARD_LOG_DIR="$T/guard-log"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t HOME=$T
# NO FIXTURE'S GIT RUNS A REAL SSH (feature 469 T11): case_38's new-layout sync-in fetched the main checkout's origin by name, an
# ssh://git@example.invalid remote, and /usr/bin/ssh sat in state R 18+ minutes in the correctness tier's check-557 (2026-12-01; 996 s
# in check-555), holding the tier to the suite's 1200 s bound. BatchMode and a ConnectTimeout (469 T10, hookrun.sh) bound neither a
# DNS lookup nor a run of this suite outside hookrun, and in that tier an unreachable host still took past 10 s; a fixture needs no
# ssh at all, so the suite's git gets one that fails at once and names the fix (pinned by case_39)
export GIT_SSH_COMMAND='t11_no_ssh() { echo "test-sync-with-main: a fixture fetched an ssh remote ($1) - no fixture may reach the network; name a missing local one, file://\$D/<name>.git (469 T11)" >&2; return 255; }; t11_no_ssh'

check() { # label expected-rc actual-rc
  if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "${OUT:-}"; FAIL=$((FAIL+1)); return; fi
  PASS=$((PASS+1))
}
expect_out() { case "$OUT" in *"$1"*) : ;; *) echo "FAIL  output lacks '$1': $OUT"; FAIL=$((FAIL+1)) ;; esac; }

# ---- fixture ------------------------------------------------------------------------------------
# THE TOPOLOGY IS BUILT ONCE AND COPIED PER CASE (feature 449 T106, measured 2026-11-11): building it - the scripts tree copied
# into a seed, committed, pushed and cloned twice - cost 0.25 s a case against 0.03 s for a `cp -a` of the same four repositories,
# and the first `stamp --write` in a fresh clone computed the id of every scripts/ file (by codeid.py until 449 T247; by its blob id since). So template_build makes it once,
# before the parts, with the clone's id cache warmed (the semantic-id-cache a real clone holds after its first stamp, keyed by
# blob, so a copied entry is exactly what a cold run computes) and the stamps that warming wrote removed; topology copies it
# and re-points the two origins at the copy's own github.git (the template's path would make every sync-in re-point and say so).
# Each case still gets its own copy - nothing is shared between cases but the read-only template.
template_build() { # $1 = dir; builds $1/{github.git,seed,main,main/.worktrees/c}
  local d=$1; rm -rf "$d"; mkdir -p "$d"
  git init -q --bare -b main "$d/github.git"
  # THE CITATION BASELINE'S SCRIPTS ROWS GO WITH THE SCRIPTS (repair r315): the push's process-idents row (479 T05/T06) reads every setting in
  # scripts/ against docs/settings/process-citation-baseline.jsonl, and a world holding the scripts without it refused every push for 22 uncited
  # settings (check-1591, 44 failures); its other rows name files this world lacks, which the check refuses as stale
  # A SWITCHES FILE FROM THE SEED (485 T165): BUILDER_PRE_REVIEW's files name docs/settings/switches.json, so the refs.json cited_idents
  # wrote without it went stale once a case added one, and the push refused 4 cases (the plan gate's, the landing cohort's two, the port's)
  # THE REVIEW LEDGER TOO (495 T85): the why.md of SPEC_LINTED_BEFORE_REVIEW names docs/records, where the ledger then stood, and the cases that
  # write one made it a real path, so the push refused 3 (check-3375); a file in it and in the ledger's folder today, as the references are read from git's files, not directories
  # THE NEW LAYOUT'S FOLDER TOO (498 T35): the recorded commands of SPEC_VERDICT_READ_ONCE name specs/open/features, which case_11m makes
  git init -q -b main "$d/seed"; ( cd "$d/seed" && mkdir -p scripts pool/x docs/settings docs/records .tooling/logs/review-ledger specs/open/features && : > docs/records/.gitkeep && : > .tooling/logs/review-ledger/.gitkeep && : > specs/open/features/.gitkeep && echo base > f && printf '.worktrees/\n.tooling/feature.json\n' > .gitignore && echo 'def a(): return 1' > pool/x/a.py && echo '{}' > docs/settings/switches.json && cp -r "$HERE/../../scripts/." scripts/ && { grep -E '"file": ?"scripts/' "$HERE/../../docs/settings/process-citation-baseline.jsonl" > docs/settings/process-citation-baseline.jsonl || true; } && cited_idents . && printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh" > scripts/gates/l7r-gate.sh && git add -A && git commit -qm base && git push -q "$d/github.git" HEAD:main )
  git clone -q "$d/github.git" "$d/main"
  git -C "$d/main" config receive.denyCurrentBranch updateInstead
  git -C "$d/main" worktree add -q --detach "$d/main/.worktrees/c" origin/main
  registry "$d"
  stamp_hooks "$d"
  # T109: the push's self-tests passed once here, as a real tree's are after its first push, so each copy keeps them (they are kept
  # against this tree's scripts/ and gate binary, which every case shares); each self-test is pinned by its own crate's tests
  ( cd "$d/main/.worktrees/c" && scripts/gates/l7r-gate.sh push-checks "$PWD" >/dev/null 2>&1 ) || true
  rm -f "$(gitdir "$d/main/.worktrees/c")/gate-green-"* "$d/main/.git/gate-green-"* "$d/main/.git/tool-usage.jsonl"
}
# the pool's registry in the common directory, naming the tree c under the reserved holder `coordinator` - the new shape's mark (463 D3)
registry() { printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' "$1/main/.worktrees/c" > "$1/main/.git/builder-pool.json"; }
gitdir() { git -C "$1" rev-parse --absolute-git-dir; }   # a tree's own git directory (its `.git` is a file)
common() { git -C "$1" rev-parse --path-format=absolute --git-common-dir; }   # the one store every tree shares
topology() { # $1 = name; copies the template to $T/$1/{github.git,seed,main,main/.worktrees/c}
  local d=$T/$1 r; rm -rf "$d"
  # THE OBJECTS HARDLINKED, THE REST COPIED (473 T08): the 51 copies are kept to the suite's end, and on the suites' tmpfs whole copies
  # held 172 MB at its peak (2026-12-01); a git object file is never written again once made (a repack unlinks, never rewrites), so
  # the copies share the template's, while each keeps its own refs, index, config and working files
  mkdir -p "$d" && tar -C "$TEMPLATE" --exclude=./github.git/objects --exclude=./seed/.git/objects --exclude=./main/.git/objects \
    -cf - . | tar -C "$d" -xf -
  for r in github.git seed/.git main/.git; do cp -al "$TEMPLATE/$r/objects" "$d/$r/objects"; done
  d=$(cd "$d" && pwd -P)
  # the copied tree's `.git` file and the checkout's entry for it name the template's paths: repaired to the copy's, the registry too
  git -C "$d/main" worktree repair "$d/main/.worktrees/c" 2>/dev/null
  registry "$d"
  git -C "$d/main" remote set-url origin "$d/github.git"
  echo "$d"
}
syncmain() { # $1 = topology dir, then args
  local d=$1; shift
  ( cd "$d/main/.worktrees/c" && CLONE_MAIN="$d/main" CLONE_GITHUB="$d/github.git" GITHUB_TOKEN=unused "$SYNC" "$@" 2>&1 )
}
stamp_hooks() { ( cd "$1/main/.worktrees/c" && scripts/gates/l7r-gate.sh stamp --write hooks >/dev/null && scripts/gates/l7r-gate.sh stamp --write diagram >/dev/null ); }

# GUARD_EDIT_OK: feature 321 - new cases for the backup step at the stop; nothing existing loosened. (Feature 375 amendment 4: the
# helpers they share are defined here, before the cases, so a case finds them whichever part runs it.)
yes_() { PASS=$((PASS+1)); }
no_() { echo "FAIL  $1"; FAIL=$((FAIL+1)); }
rref() { git -C "$1/github.git" rev-parse -q --verify "refs/heads/$2"; }
# T106: a case that holds the mirror lock in the background waits until it IS held, not a fixed 0.3 s (10 s at most)
lock_held() { local i; for i in $(seq 1 1000); do flock -n "$1" true 2>/dev/null || return 0; sleep 0.01; done; }
# feature 405 T32 (D4): only the task being worked holds a landing - the clone's active task (`make task-start`)
# feature 451 T254: a started task holds a push only by its files the delta carries - so a start here also files the task's Edit of
# each file of HEAD's commit on the feature's event log, half a second after it, as the writer would have
start() {
  local c="$1/main/.worktrees/c" task="${2:-T01}" feature="${3:-140-x}" t top g
  t=$(date -u -d "@$(git -C "$c" log -1 --format=%ct)" +%Y-%m-%dT%H:%M:%S).500Z; top=$(cd "$c" && pwd -P); g=$(common "$c")
  # the tree's own mark, as `make task-start` writes it (`features/marks.rs`: <common>/task-marks/<feature>/<task>/<tree key>.json); the
  # one-mark file of before (`active-task`) is the main worktree's alone, and c is a linked worktree
  rm -rf "$g/task-marks"; mkdir -p "$g/task-marks/$feature/$task"
  printf '{"feature": "%s", "task": "%s", "tree": "%s", "utc": "%s"}\n' "$feature" "$task" "$top" "$t" \
    > "$g/task-marks/$feature/$task/$(printf '%s' "$top" | sed 's/[^A-Za-z0-9._-]/_/g').json"
  mkdir -p "$g/l7r-events"
  git -C "$c" diff-tree --no-commit-id --name-only -r HEAD | while read -r f; do
    printf '{"ev":"PostToolUse","cat":"edit","task":"%s","t":"%s","path":"%s/%s"}\n' "$task" "$t" "$top" "$f"
  done >> "$g/l7r-events/$feature.jsonl"
}
in_progress() { # $1 = topology dir: a feature with an open task being worked plus an unrelated file, so a stop is refused
  ( cd "$1/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [ ] T01 open\n' > specs/open/features/140-x/tasks.md \
    && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/open/features/140-x/spec.md \
    && echo "${2:-docs}" > note.md && git add -A && git commit -qm "feature plus docs ${2:-}" )
  start "$1"
}

# the cases, by what they drive (split at the 1,000-line bar, 496 T28); a new one goes in its file and in CASES below
source "$HERE/sync-with-main-cases.land.sh"  # the push: its routes, its gates, the backup
source "$HERE/sync-with-main-cases.sync.sh"  # the sync-in: the mirror, the merges, the hooks

# GUARD_EDIT_OK: feature 375 amendment 4 (FR-022) - THE CASES RUN IN PARALLEL PARTS. This suite is held to the whole scripts
# tree (feature 172: its push path reaches scripts at run time), so every script change re-runs it, and at 202-230 s it was
# the long pole of a parallel hooks-test (F375/research.md R3). Each case builds its own fixture
# (checked when the cases became functions: no case reads a variable another sets), so they are dealt into SYNC_PARTS parts,
# longest first onto the lightest part (the times are the measured ones beside each case; a new case without one counts
# 10 s), each part a subshell with its own $T, HOME and guard log. Every check still runs and is counted; a part that ends
# before a case reports fails the suite and names the case. SYNC_PARTS=1 runs them one after another, as before.
CASES=(case_01 case_02 case_03 case_04 case_05 case_06 case_07 case_08 case_09 case_10 case_11 case_11b case_11c case_11d case_11m case_11s case_12 case_14 case_15 case_16 case_17 case_18 case_19 case_20 case_21 case_22 case_23 case_24 case_25 case_26 case_27 case_27b case_28 case_29 case_30 case_32 case_33 case_34 case_35 case_36 case_37 case_38 case_39 case_40 case_41 case_42 case_43 case_44 case_45 case_46 case_47 case_48 case_49)
declare -A WEIGHT=([case_01]=1 [case_02]=1 [case_03]=1 [case_04]=1 [case_05]=1 [case_06]=1 [case_07]=1 [case_08]=1 [case_09]=1 [case_10]=1 [case_11]=1 [case_11b]=1 [case_11c]=2 [case_11d]=3 [case_11m]=1 [case_11s]=1 [case_12]=1 [case_13]=1 [case_14]=1 [case_15]=2 [case_16]=1 [case_17]=2 [case_18]=1 [case_19]=1 [case_20]=1 [case_21]=2 [case_22]=1 [case_23]=1 [case_24]=1 [case_25]=1 [case_26]=1 [case_27]=1 [case_27b]=1 [case_28]=1 [case_29]=1 [case_30]=1 [case_32]=2 [case_33]=1 [case_34]=1 [case_38]=2 [case_39]=1 [case_40]=4)  # seconds, each case alone less the suite's start and template (about 0.85 s), measured 2026-11-19 (feature 449 T205; case_17 6.6 s before its lock holder was killed whole)
# SYNC_CASES="case_11 case_17" runs only those cases - to time one case where it lives (feature 383 amendment 3, plan D27); the
# runner itself is tests/hooks/parts.sh since amendment 4 (plan D28), shared by every split suite
[ -n "${SYNC_CASES:-}" ] && PARTS_CASES=$SYNC_CASES
SYNC_PARTS=${SYNC_PARTS:-8}  # 8, not 4: with the measured weights and case_11 split, 36.2 -> 17.9 s (6 parts: 24.3 s), 2026-10-17 at load 8
# THE TREE'S OWN GATE (464 T135, repair r76): take-tip runs `l7r-gate land --merge-archive` (464 T133) under L7R_GATE_STALE_OK=1, which
# runs whatever binary the target holds - run by itself, the suite met a build older than T133 (`land` printed its usage; case_36's five
# checks red). `make hooks-test` names the run's fresh build (L7R_GATE_FRESH); a suite run alone names this tree's the same way, built
# here where stale, and fails closed where it does not build
if [ -z "${L7R_GATE_FRESH:-}" ]; then
  L7R_GATE_FRESH=$(L7R_GATE_PRINT_FRESH=1 "$HERE/../../scripts/gates/l7r-gate.sh" </dev/null) \
    || { echo "FAIL  this tree's l7r-gate does not build, so take-tip's land --merge-archive cannot be tested"; exit 1; }
  export L7R_GATE_FRESH
fi
# the template every topology copies (T106), in the suite's own $T: each part reassigns T, so the path is fixed here, before them
TEMPLATE=$T/.template; template_build "$TEMPLATE"
# shellcheck source=/dev/null
source "$HERE/parts.sh"
run_parts "$SYNC_PARTS"

echo "-----"
if [ "$FAIL" -eq 0 ]; then echo "all sync-with-main tests passed ($PASS checks)"; exit 0; else echo "SOME TESTS FAILED ($FAIL)"; exit 1; fi
