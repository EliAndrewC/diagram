# 497 T17: rows D and E of 489 T62 counted again, a day after 489 T65 and T66 reached develop

The question (`specs/497-lane-builder-followups-6/tasks/02-t16-to-t18.md`, T17, on ruling `ask:t65-t66-kept-tool-build`): count 489 T62's
rows D and E again a day after 489 T66 and T65 reached develop, together with the promotion reds that the kept tool build caused. Where
those reds cost more than the builds saved, 451 T41's rule (a verdict comes from the code it judges) stands again.

Measured 2026-12-21 (UTC) by 497 T17 in a light tree. No source was changed. Seconds are summed over builders that ran side by side, so
they are not wall time.

## The short answer

- **The rule stays.** None of the window's 7 promotion reds (the check tier's `fix red` repairs) came from a builder tree that ran a
  kept build. Nor did the next one, after the window. The reds cost 0 minutes against at least 45 builds saved (5,193 s, priced below).
- **Row D** (a paperwork command, only a crate it builds on edited): 11 builds, 1,942 s building and 625 s of slot wait in 24 h.
  On T62's window the same reading gives 25 builds, 2,457 s and 739 s in 18.3 h, or 32.8 builds, 3,222 s and 969 s a day.
- **Row E** (`l7r-rust`, only a crate it builds on edited): 21 builds, 2,475 s and 1,678 s in 24 h. On T62's window: 53 builds,
  2,679 s and 2,348 s in 18.3 h, or 69.5 builds, 3,513 s and 3,079 s a day.
- **The kept builds served** 144 make calls (88 `l7r-rust`, 56 paperwork `l7r-gate`) in 23 tasks. Those are 45 separate
  (task, rule, kept build) episodes, 17 for T66 and 28 for T65.
- **Why the 29 builds left with a known HEAD still built** (D and E together):
  - 16 (2,513 s, 1,062 s waiting): no kept build ever held their HEAD's tool sources.
  - 10 (1,171 s, 857 s waiting): HEAD's kept build finished 64 to 1,272 s after the build began.
  - 3 (316 s): a kept build of HEAD stood. These are unexplained, as T62's 7 were.
  - The first 26 are the lever filed below.

## Method

Every input is copied first to `/tmp/497-t17-logs/` (`/diagram/.git/l7r-events/*.jsonl`, `/diagram/.git/l7r-lane/lane.jsonl` and
`repairs.jsonl`). The scripts beside this file read those copies. `output.txt` is their run; `before.tsv` and `after.tsv` hold one row
per build of rows D and E.

- **The windows.** T66 reached develop at 2026-12-19T20:43:20Z (`8ce66aa7c5`, the first develop first-parent commit holding
  `cc2dd0bb05`) and T65 at 22:29:01Z (`dbf97c3147`, holding `b6d73c596f`). The day measured runs from 2026-12-19T22:29:01Z to
  2026-12-20T22:29:01Z. For a like-for-like comparison, T62's window (2026-12-17T21:00Z to 12-18T15:16Z) is read again by the same
  scripts.
- **The builds** (`count.py <from> <to> <out.json>`): every `Phase` line of step `tool-build` in a builder tree
  (`/diagram/.worktrees/b*`) starting in the window, de-duplicated by tree, start and binary. The slot wait is the same tree's
  `slot-wait` line that ends 1.5 s before to 5 s after the build's start. On T62's window this gives 253 builds (T62: 251), 99 of them
  `l7r-gate` (98) and 132 `l7r-rust` (132).
- **Rows D and E** (`classify.py <in.json> <out.tsv>`):
  - D is `l7r-gate` built by one of T65's seven commands. `tiers` and `help` run unbuilt since 470 T83, so they are left out on both
    sides.
  - E is every `l7r-rust` build.
  - A build is "only a crate it builds on edited" in four steps:
    1. It ran 1 s or more.
    2. The tree's HEAD at the time (its `worktrees/b<N>/logs/HEAD` reflog) is a develop commit.
    3. The task's own commits (subject `<feature> T<n>`, first-parent diff) change a tool source.
    4. None of those sources is in the command's own crates. These are, for E, `core`, `tree` and `rustc`. For D, they are the
       crates `tools_paperwork` names and the dispatch (`rust/gate/src`). The workspace files count as own for both.
  - Tests and `.md` files are not sources.
  - The task's whole diff is an upper bound on what one build carried. A build early in a task may be called "own crate edited" for
    an edit made later.
  - This reading is cruder than T62's, which read the edits from the transcripts. On T62's window it gives D 25 builds and 2,457 s
    (T62: 33 and 2,879 s) and E 53 and 2,679 s (T62: 56 and 2,871 s). Each side is compared only with the same reading.
- **The kept-build runs** (`kept.py`):
  - Source: every transcript under `~/.claude/projects` changed since 2026-12-19T20:00Z, 684 files.
  - Counted: a tool result carrying the launcher's line `l7r-gate: (l7r-rust is|this command runs) develop's kept build, <sha>,
    without this tree's edits of ...; ... (489 T6[56])`, inside the window. That gives 162 results, of which 144 are a `make` of the
    named commands. The other 18 are suites, an arbiter ask and greps.
  - An episode is one task, one rule and one kept build. Each would have cost at least one build.
  - The price of an episode is the mean of the T62-window builds of its row: D 98.3 s building and 29.5 s waiting, E 50.5 s and
    44.3 s. For 28 D and 17 E episodes this is 5,193 s, a lower bound: an edit between two calls rebuilds again.
- **The promotion reds:**
  - The red repairs of `repairs.jsonl` (`why: red`, batch `check-<n>`, the check tier that promotes staging to develop) dated in the
    window, plus the next one.
  - For each, the task's builder trees and span come from its own Phase lines. Then kept-build runs are looked for in those trees
    within that span.
- **Why a leftover build built:** the kept builds of `~/.cache/l7r-tools/build.log` (771 `is the tools' build` lines). A kept
  build "holds HEAD" where its commit's tree ids of the binary's tool sources equal HEAD's. That is `tools_beside`'s `git diff
  --quiet <kept> HEAD` over its own and built-on paths.

## The day's figures

472 tool builds in builder trees (77,701 s, 35,312 s waiting), against 253 (16,382 s, 10,196 s) in T62's 18.3 h. The day built more:
`l7r-gate` 220 builds (47,937 s), `l7r-rust` 140 (9,717 s), `l7r-guard` 72 (14,786 s).

| row | reading | T62's window, 18.3 h | the same, a day | the day after T65 and T66, 24 h |
|---|---|---|---|---|
| D | builds | 25 | 32.8 | 11 |
| D | building s | 2,457 | 3,222 | 1,942 |
| D | slot wait s | 739 | 969 | 625 |
| E | builds | 53 | 69.5 | 21 |
| E | building s | 2,679 | 3,513 | 2,475 |
| E | slot wait s | 2,348 | 3,079 | 1,678 |

As a share of all builder-tree tool builds, D fell from 9.9% to 2.3%, and E from 20.9% to 4.4%.

The candidates' other classes on the day are in `output.txt`. In D, 33 builds had their own crate edited (6,279 s), 4 had no tool
source in the task's commits, 4 belonged to tasks with no commit and 1 compiled nothing. In E, 86 had their own crate edited (5,757 s),
13 compiled nothing, 19 belonged to tasks with no commit and 1 had no tool source. T62's window had 1 such E build. On the day,
`core` and `rustc` were edited by many tasks: 489 T65 moved `own_tool` into `core`, and 495 T71 and 497 T09 edited both. That is
counted, not checked task by task.

### The builds the rule left

| why | D builds | D s | D wait s | E builds | E s | E wait s |
|---|---|---|---|---|---|---|
| no kept build ever held HEAD's tool sources | 6 | 1,207 | 486 | 10 | 1,306 | 576 |
| HEAD's kept build made 64 to 1,272 s after the build began | 3 | 322 | 69 | 7 | 849 | 788 |
| a kept build of HEAD stood (unexplained) | 0 | 0 | 0 | 3 | 316 | 309 |
| the tree's reflog gives no HEAD (b4 before its re-creation) | 2 | 413 | 70 | 1 | 4 | 5 |

- `tools_beside` asks for a kept build that equals HEAD over the own *and* the built-on paths. A tree that stands on a develop commit
  the shared build skipped, because develop moved on first, is never served.
- The builder's own edits of the built-on crates already differ from any kept build. So a kept build whose own paths equal HEAD's,
  from an older develop commit, judges the same own code. That is the lever below.
- Waiting for HEAD's own kept build would not pay: the 10 builds took 62 to 236 s, and the waits would have been 64 to 1,272 s.

## The promotion reds

| repair | batch | task | what failed | kept-build runs in its tree and span |
|---|---|---|---|---|
| r652 | check-3339 | 494 T67 | `checks` test `file_scale::...the_repository_itself_is_under_the_bar` | none |
| r654 | check-3342 | 497 T12 | `rustc` test `alone_units::a_lane_build_starts_on_a_token...` | none |
| r655 | check-3343 | 497 T29 | `run_state` test `scratch_sweep_hooks::sweep::dead::...` | none |
| r658 | check-3354 | 497 T38 | `lane` test `flow::tests::last_check::...` | none |
| r661 | check-3359 | 497 T09 | `task` test `builder_brief::tests::light::...`; hooks suite `l7r-gate.sh` | none of T09's own (10 in its trees were T31's, T40's and 495 T56's) |
| r663 | check-3375 | 495 T77 | hooks suite `sync-with-main.sh` | no builder Phase line; T77 in no kept-run transcript |
| r667 | check-3378 | 496 T20 | hooks suite `sync-with-main.sh` | none |
| r673 (after the window) | check-3429 | 497 T26 | `checks` test `measurement_doc::...`; `rustc` test; hooks `l7r-gate.sh` | none |

- Every red is a cargo test or a hook suite. Those run the tree's own code whichever launcher build started them. None of the red
  tasks' builders ran a kept build.
- The lane's fix-up batches (lint, coverage) are the landing tier, not the promotion. A builder runs neither, so no kept build bears
  on them.

## Decided

- The promotion reds the kept build caused cost 0 minutes in the day, against at least 5,193 s of builds saved.
- 451 T41's rule does not stand again: 489 T65 and T66 stay as adopted.
- Recorded in `docs/process/audits/build-slot/part-3.md`, "The kept tool build after a day (497 T17)".
