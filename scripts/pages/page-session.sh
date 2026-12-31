#!/bin/bash
# page-session.sh "<brief> [<brief> ...]" [name] [model] - a research page's work in FRESH headless sessions (feature 250 D7).
#
# WHY. On feature 250's measured slice (research R1) the main session was 87% of every token spent: 92
# turns at a mean context of 202,000, because everything that enters a session - a file, a report, a
# tool result - is paid for again on every later turn, and one session carried the whole slice. A
# session that does ONE page and ends never grows that far; the first page session then showed the
# applying turns at the END of a session that had read every source were a third of it (research R2), so
# a page is now two briefs - write, then check-and-apply - run one after another, each in a fresh session.
# The briefs and the handoff between them, not the context, carry the state.
#
# WHAT IT DOES. Starts `claude -p` in a pages tree of the queue's own (501 T97) once per brief, in order, each named like that tree (so the
# clone-sync hooks route it there), with the project's appended system prompt (the review agents' standing
# authorization, as the `claude()` wrapper in ~/.bashrc adds it, then the slim page-session rules), and a session id chosen here so every
# transcript is known before it starts. The runner is DETACHED and this returns at once, printing each id,
# transcript and log directory; `<log>/result.json` is written when that session ends, and the next begins.
#
# The sessions commit in the pages tree and do NOT push; the queue's end files those commits onto staging and syncs the tree to its tip
# (`karo-gate land --file-own`, 477 T88), its line in the run log before ALL DONE, whose own line says NOT FILED and why where they were not. Do not edit that tree while they run.
#
# DETACHED BY THE RUNNER (`karo-gate page-session`, the Rust port of page_session_runner.py since feature 449 T137),
# in a session of its own and holding none of the caller's descriptors, not `setsid nohup ... &`: the shell form
# hands the child every descriptor the caller holds open, and a caller reading this script through a pipe then
# waits for the CHILD to end - measured on the first run (feature 250 T18), which held its `make` for the whole
# session.
set -uo pipefail
ROOT=$(git rev-parse --show-toplevel)
# THE TREE THE SESSIONS RUN IN (feature 463 T073, plan D8; 476 T58; one a queue since 501 T97): a pages tree of its own, `pages`, `pages2`
# or `pages3` under `/diagram/.worktrees/`, taken here from the gate (`page-session --take`, rust/gate/crates/pages/src/trees.rs: made as
# it is first needed, refused past the knob `research-trees`) and given back as the queue ends, its sessions named like that tree for
# the clone-sync hooks' routing. The briefs are named by absolute path (the target's rule).
#
# ONE START AT A TIME: the lock stands from the choice of the tree until the queue is marked running in it, so two starts at once take two
# trees. This shell alone holds it (`9>&-` on what it runs): a tool build left behind by a call would hold it for minutes.
#
# THE TASKS THE SESSIONS WORK ON are claimed for the tree by the same take (rust/guard/shared/lane/src/tasks_taken.rs), which refuses a start
# that does not say and one naming a task that another live tree has.
# THE TOOLS ARE KARO'S (S3176): this project's tree holds none. KARO_SCRIPTS names them, else the running build's.
TOOLS="${KARO_SCRIPTS:-$HOME/.cache/l7r-tools/running/scripts}"
GATE="$TOOLS/gates/karo-gate.sh"
[ -x "$GATE" ] || { echo "page-session: the tools are not at $TOOLS (gates/karo-gate.sh), so nothing started: \`make running-build\` in karo" >&2; exit 2; }
export KARO_PROJECT_TREE="$ROOT"
BRIEFS=${1:-}; NAME=${2:-}; MODEL=${3:-}; EFFORT=${4:-}; AGENTS=${5:-}; TREE=${6:-}; TASKS=${7:-}
[ -n "$BRIEFS" ] || { echo "page-session: BRIEF=<file> (or several, space-separated, run one after another) is required" >&2; exit 2; }
for b in $BRIEFS; do f=${b#then:}; case $f in resume:*) f=${f#resume:*:};; esac; [ -f "$f" ] || { echo "page-session: no brief or step at $f" >&2; exit 2; }; done
# a page session waits long between calls, so its cache is kept an hour, whichever agent's shell starts it
unset FORCE_PROMPT_CACHING_5M
command -v claude >/dev/null || { echo "page-session: no claude on PATH" >&2; exit 2; }
[ -z "$AGENTS" ] || [ -f "$AGENTS" ] || { echo "page-session: no agents file at $AGENTS" >&2; exit 2; }
LOCK=$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)/l7r-pages.lock
# PROCESS: GUESS - ten minutes, past a start's own tool build
{ exec 9> "$LOCK" && flock -w 600 9; } || { echo "page-session: another start has held $LOCK for 10 minutes - run this again once it has ended" >&2; exit 2; }
# shellcheck disable=SC2086 # BRIEFS is a space-separated list on purpose
ROOT=$(cd "$ROOT" && "$GATE" page-session --take ${TASKS:+--tasks "$TASKS"} ${TREE:+--tree "$TREE"} $BRIEFS 9>&-) && [ -n "$ROOT" ] || { echo "page-session: no tree was taken, so nothing started" >&2; exit 2; }
export KARO_PROJECT_TREE="$ROOT"  # the pages tree now, which the runner and its sessions work
NAME=${NAME:-$(basename "$ROOT")}
# The appended system prompt - the standing authorization, then the slim rules file in place of the root CLAUDE.md
# (feature 274 D6) - is added by the runner's floor_flags (rust/gate/crates/pages/src/runner.rs), where its test reads it.
# EFFORT and AGENTS (feature 293): the effort level for every session, and a JSON file of session-scoped agents passed as
# --agents - the effort experiment pins its ad-hoc judge this way (research R1 D2). Unset, the command line is unchanged.
EXTRA=(); [ -n "$MODEL" ] && EXTRA+=(--model "$MODEL")
[ -n "$EFFORT" ] && EXTRA+=(--effort "$EFFORT")
[ -n "$AGENTS" ] && EXTRA+=(--agents "$(cat "$AGENTS")")
# A BRIEF FILED ON STAGING OR DEVELOP IS TAKEN INTO THE PAGES TREE (477 T144): the pages tree synced from main alone then, so a brief a
# builder hands in (454 T20's c8-check.md, f7e776d086) reached staging but never it, and C8 started only after a hand sync-in and
# `git cherry-pick -x` there. A tree is brought to staging's tip as it is taken since 501 T97, but for one holding unfiled
# work. A brief (or `then:` step) named in another tree of this repository at a path the pages tree lacks is taken in here: the newest commit adding that path on staging, else develop, cherry-picked with -x (its other files, a checks stub,
# come with it), and the session reads the pages tree's copy, as it does wherever that copy matches the named one (else the named path,
# with a note). The pick is refused on uncommitted work there (a session may be running)
# and undone on a conflict, both exit 2 before any session. A path on neither branch is passed on as named, with a note.
take_in() { # <file> -> the path the session reads, on stdout
  local f=$1 d top rel ref c=""
  d=$(dirname "$f")
  top=$(git -C "$d" rev-parse --show-toplevel 2>/dev/null) \
    && [ "$(git -C "$d" rev-parse --path-format=absolute --git-common-dir)" = "$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)" ] \
    && [ "$(cd "$top" && pwd -P)" != "$(cd "$ROOT" && pwd -P)" ] || { printf '%s\n' "$f"; return 0; }
  rel="$(git -C "$d" rev-parse --show-prefix)$(basename "$f")"
  [ -e "$ROOT/$rel" ] && { differs "$f" "$rel"; return 0; }
  for ref in staging develop; do
    c=$(git -C "$ROOT" log -1 --diff-filter=A --format=%h "refs/heads/$ref" -- "$rel" 2>/dev/null) && [ -n "$c" ] && break
  done
  [ -n "$c" ] || { echo "page-session: NOTE - $rel is not in the pages tree $ROOT nor added on staging or develop, so its session reads $f" >&2; printf '%s\n' "$f"; return 0; }
  [ -z "$(git -C "$ROOT" status --porcelain --untracked-files=no)" ] \
    || { echo "page-session: the pages tree $ROOT holds uncommitted changes, so $c (which adds $rel on $ref) was not taken in - a page session may be running there; let it end or commit that work, then run this again" >&2; return 2; }
  git -C "$ROOT" cherry-pick -x "$c" >&2 9>&- || {
    git -C "$ROOT" cherry-pick --abort >&2 2>/dev/null
    echo "page-session: the pages tree $ROOT did not take $c (above), which adds $rel on $ref - the pick is undone; take it by hand there (git -C $ROOT cherry-pick -x $c, resolved), then run this again" >&2; return 2; }
  echo "page-session: took $c into the pages tree $ROOT - its brief $rel was on $ref, not there" >&2
  differs "$f" "$rel"
}
# <file> <rel> -> the pages tree's copy where it matches the named file byte for byte, else the named path with a note (477 T150:
# the pick takes the commit that ADDED the path, so a brief edited since on staging or develop left the session the stale copy)
differs() {
  cmp -s "$1" "$ROOT/$2" && { printf '%s\n' "$ROOT/$2"; return 0; }
  echo "page-session: NOTE - the pages tree's $2 differs from $1, so its session reads $1 as named" >&2; printf '%s\n' "$1"
}
TAKEN=""
for b in $BRIEFS; do
  f=${b#then:}; case $f in resume:*) f=${f#resume:*:};; esac
  t=$(take_in "$f") || exit 2; TAKEN="$TAKEN${TAKEN:+ }${b%"$f"}$t"
done
BRIEFS=$TAKEN
MANGLED=$(printf '%s' "$ROOT" | sed 's#[/.]#-#g')
# shellcheck disable=SC2086 # BRIEFS is a space-separated list on purpose
"$GATE" page-session "$ROOT" "$NAME" "$HOME/.claude/projects/$MANGLED" "${EXTRA[@]}" -- $BRIEFS 9>&-
