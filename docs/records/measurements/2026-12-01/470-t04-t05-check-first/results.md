# 470 T04 and T05, checked first: both overtaken by 451 T285 (pool trees), T05 also by builder-done's commit at hand-in

Load this file when: you are closing or reopening 470 T04 or T05, or weighing whether one task's staged or uncommitted files can
reach another task's commit or closing checks.

Checked 2026-12-01 at about 16:00Z by the 470 T04/T05 builder in `diagram-backlog-t270` (develop 333bda9f18), the same way 470
T01's builder checked T01 and T03 (`dev/measurements/2026-12-01/470-t01-t03-check-first/results.md`). Neither is built: both
shapes the lines describe need a builder's work sitting in the session's clone, and since T285 (7af8a39d52, 2026-11-26T15:19Z) no
code builder has worked there.

## T04: a builder's staged change swept into another task's commit - DONE by T285

The line asks first how often a builder ran `git add`, `git rm`, `git mv` or `git commit` in the clone. The event log does not
carry Bash command text, so this was measured on the transcripts instead: every Bash call in
`~/.claude/projects/-diagram*/**/*.jsonl` (8,325 files) since 2026-11-26T15:20Z, heredoc bodies and quoted strings stripped first
so a commit message or a verdict that mentions `git commit` is not counted, then `git ... add|rm|mv|commit` at a command's start,
its tree read from `-C <path>` or the last `cd` before it.

| where a subagent's git write ran | count |
|---|---|
| the session's clone (`diagram-backlog/`) | 174 |
| a pool tree (`-b1` 38, `-b2` 15, `-b3` 6, `-t269` 68, `-t270` 36, `-t271` 31) | 194 |

- **Of the 174 in the clone, 0 are a code builder's**: 155 spec-amend, 15 spec-cycle, 4 a general-purpose agent drafting 463's
  amendment (spec-amend's job). Every add names a `specs/` or `dev/` path
  (`clone-git-writes-by-agent.tsv`: time, op, agent type and description, agent id, tree, command).
- **None swept another's files**: the 86 commit results those agents printed (85 distinct commits) each carry only `specs/` and
  `dev/` paths - 0 with any other path - and each commit's feature directories are the ones its subject names
  (`spec-agent-commits.tsv`). Three pairs of spec agents' git windows overlapped (2026-12-01 08:54Z, 09:03Z, 09:17Z, the 346
  and 358 drafters side by side); their six commits each held one file of their own feature.
- **The session's clone has no builder files to sweep**: `git status --short` in it is empty at this check; 470 T01's record
  measured 0 builder Rust edits there since T285 (251 edits, every one a spec drafter's under `specs/`). Builders commit only
  through `make builder-done` in their own held tree, and the brief forbids a hand `git commit` in a pool tree.
- **What would reopen it**: a code builder working in the session's clone again, or two spec drafters each staging before either
  commits - spec-amend commits with a plain `git commit` after `git add specs/<its feature>/`, not `git commit -- <paths>`, so two
  of them interleaving add and commit could carry each other's spec files. Measured: 0 such commits in 85, through three
  overlaps; not filed, as no wrong outcome has occurred (constitution XIV).

## T05: a CLEAR plan verdict commits the task's files, so closing checks judge only open work - DONE by T285 and builder-done

- **Why, in the code**: the uncommitted pile the line measured (434 files in the shared clone, 63 red closing runs) was CLEAR tasks'
  files waiting there for one batch landing. Now each task's files are committed at its hand-in, in its own tree:
  `commit` in `rust/gate/crates/task/src/builder_done.rs` runs `git add -A` and `git commit` in the pool tree the task holds
  alone, so nothing of a finished task waits uncommitted anywhere a later builder's checks look. And under 464's review-tier
  develop-to-main there is no plan verdict at the builder tier to hang the commit on (the brief's STOP POINT: "No plan section,
  `make decide`, plan review or claims step").
- **Measured**: closing-checks runs since T285 - 0 in the session's clone (its last, `.git/closing-checks/20261126T031319Z-2443228`,
  is before T285), 9 in pool trees (`.git/worktrees/<tree>/closing-checks/`): 4 in t269 and 4 in t271 on 2026-11-26, 1 in t270
  on 2026-11-30. 3 were red (static), and in each red run every uncommitted file was the caller's (`others` empty; 18, 12 and 18
  caller files). The two runs with another task's files listed (t269 155434Z, 13 files; t271 155737Z, 6 files; both within 40
  minutes of T285's landing, with 0 caller files) were green on all three checks.
- **What would reopen it**: a batch landing that leaves handed-in work uncommitted in a shared tree; today a hand-in is a commit on
  a done ref.
