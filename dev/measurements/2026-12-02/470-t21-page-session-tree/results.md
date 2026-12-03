# 470 T21: what a page session needs in a pool tree, how its marker would ride, where it runs

Measured 2026-12-02 by 470 T21's measurement builder in the pool tree `/diagram/.worktrees/b2` (develop's tip eaaeec5f1e).

Check first: not answered on develop. 463 D8 and T073 moved the page sessions' workspace to a fixed ROLE worktree,
`/diagram/.worktrees/pages` (`scripts/pages/page-session.sh`, the layout shape), which answers half of 455's question; no pool tree
and no confinement is built for a page session, and 455's spec named neither.

## M1 - what a page session needs in a tree that a builder does not

Method: the make targets of 201 page-session transcripts (below), then each outside-the-tree need run from the pool tree b2.

- The page sessions' top make targets (main and subagent calls): `record` 813, `record-owed` 711, `record-checked` 624,
  `check-bundle` 571, `question-sizes` 378, `archive-find` 317, `apply-edits` 312, `glossary` 275, `quote-verbatim` 260,
  `source-outcome` 243 (the rest: `t21-replay.txt`).
- The built record (`make record`, `research/site/`, gitignored, so absent in a fresh tree): from b2, cold, 5.90 s wall, 307 MB peak
  RSS, 4,426 pages, 4,433 files, 120 MB on disk; a second run 13.33 s. No tracked file changed (`git status` clean after). Removed
  after the measurement.
- The archive (`make archive-find`): from b2, `KEY=edo-enwiki` found its local copy; `TERMS=jinya` 8.84 s wall. It reads the
  mirror's `/diagram/.specify/source-archive` (13 GB, one copy, `rust/gate/crates/archive/src/store.rs`), never a tree's.
- The rest a page session uses outside its tree is shared by the layout and written only by make recipes, which builder-confine
  never sees: the research claims sheet (`l7r_shared::layout::claims_sheet`, `<checkout>/.worktrees/` in the new layout), the
  semantic index and model cache (the mirror's `.specify/`), the canon (`/host-l7r-repo`), the check bundles (`/tmp/l7r-check`).

Finding: a pool tree serves a page session as it is, with one `make record` (about 6 s) before its first record read.

## M2 - how its brief would carry the marker

Method: the first user row of each of the 201 main transcripts; the guard's reader (`builder_confine_hooks.rs`, `fn builder`).

- builder-confine judges only a payload with `agent_id` (a subagent) whose own transcript's first row holds `BUILDER-BRIEF`. A
  page session is a top-level `claude -p` (`rust/gate/crates/pages/src/runner.rs`): its 12,732 main tool calls carry no
  `agent_id` and pass before anything is read.
- Its first row is the runner's `PROMPT`, which names the brief's PATH, not its text: 0 of 201 first rows hold a marker.
- Its 1,883 subagent transcripts (11,412 calls) are its checks', each briefed by the check's own prompt, no marker.
- So a marker in the brief file reaches no reader. It would ride as a runner-set environment variable (the runner already sets
  `L7R_CONTINUE`) read by the guard for a payload with no `agent_id`, or as a line of `PROMPT` with the guard reading a main
  transcript's first row; either is a guard change and a runner change.

## M3 - what the confinement would catch (the replay)

Method: `t21-replay.py` over the transcripts `t21-find.py` found (first 20 kB holding the runner's PROMPT; `t21-sessions.tsv`):
every Edit/Write/NotebookEdit path, and a Bash write read crudely (a redirect, `tee`, `sed -i`, `cp`/`mv`/`install`'s last
argument; absolute paths only, a relative one landing in the session's cwd, its tree). Output: `t21-replay.txt`.

- 201 page sessions, 2026-11-03 to 2026-11-26 (none since): 168 in `/diagram/.clones/diagram-backlog`, 33 in
  `/diagram/.clones/diagram-research`, each the session's clone it was started from.
- 4,790 writes. In its own tree 2,786 (Edit 2,437, Write 332, Bash 17); `/dev` 149; `/tmp/l7r-check` 67; the scratchpad 2;
  other `/tmp` 1,575 (Bash 1,458, Write 117) in 196 of the 201 sessions; 209 "elsewhere" and 2 in the mirror.
- The 211 "elsewhere" and mirror hits, sampled (`t21-replay.txt`, the samples): every one a misread of the crude reader - a `sed`
  expression (`/[TAG]/g`), an HTML fragment (`</li>`), a URL, a relative path after a variable, or a grep's `.\{0,300\}` around a
  read of `/diagram/.specify/source-archive`. The two mirror paths were reads (`grep`, `git diff`).
- So: 0 writes a confinement exists to catch (a write landing in another tree), and 1,575 harmless `/tmp` writes that today's
  builder OPEN list (`/tmp/claude-`, `/tmp/l7r-check`, `/dev/`) would refuse. WHY none misplaced: a builder's shell is reset to the
  session's clone each call (470 T06's cause); a top-level session's cwd persists in its own tree.
- Beside it: of 547 `/tmp` top-level names written, 33 were written by more than one session (`/tmp/owed.txt` 16, `/tmp/pb-checks`
  12, `/tmp/owed2.txt` 10), 26 of them on the same day - harmless one after another, a clobber once page sessions run side by side.

## Levers priced

- Hold a page session in a pool tree and confine it (T21's build half): catches 0 of 4,790; refuses 1,575 unless `/tmp` is opened
  or the scratch moves; costs a guard change, a runner change and a builder slot per page session. **Left to the session** as 470
  T79 (build, or withdraw on this record).
- Page sessions' scratch in their scratchpad, not named `/tmp` paths: one line of `scripts/container/page-session-rules.md`, owed
  before 455 runs them side by side. **Filed** as 470 T80.

## Repeat

`python3 -I t21-find.py <out.json>` then `python3 -I t21-replay.py <out.json>` (reads `/home/agent/.claude/projects/*/*.jsonl`).
A first analysis, not a repeat; a second one becomes a `measure` subcommand.
