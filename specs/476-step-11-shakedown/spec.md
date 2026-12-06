# Feature 476: step 11, the shakedown - feature 463's step 11 as its own feature, with a fresh small plan

**Feature Branch**: none (filed from the coordinator's tree, `/diagram/.worktrees/coordinator`)

**Created**: 2026-12-06

**Status**: Open - feature 463's step 11 (463 T034 and T94), filed at the GM's asking (2026-12-06); the shakedown's start waits on the GM's go, question 463#1, not answered at filing

**Affects**: tooling

**Approved**: the GM, 2026-12-06, "Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449. And that means we can make step 11 its own feature with a fresh... Small plan."

A feature he asked to be filed is approved by the asking (the GM 2026-10-18: "you should treat features that I have asked to be
filed as automatic approval, and therefore you should not ask in the future").

**Input**: `request.md` (the GM's words of 2026-12-06); feature 463's `tasks.md` (the two moved boxes), its `plan.md` (Step 11, the
source of this feature's plan; Steps 2 to 4, Step 12 and "FR-004's list", which it points to), its `migration.md` ("Step 11 is the
first shakedown run, on the GM's go"), its `gm-review.jsonl` (rows 463#0 to 463#2), and `docs/process-decisions.md` ("How a
shakedown run is measured").

## Why

Feature 463 (the develop branch layout) had grown large: at filing its live `tasks.md` was 39K and its `plan.md` 105K (the
session's measure, `request.md`). The GM asked which features to close out, since "oftentimes when a feature grows very large, then
some of its files get large enough that they end up being very token inefficient"; told that the reading cost sat in 463 and 449,
he answered: "I still like closing those things for tidiness, even if it does not end up saving tokens. ... Close out... 468 and
470 in addition to 463 and 449. And that means we can make step 11 its own feature with a fresh... Small plan." (2026-12-06,
`request.md`). His reason is tidiness; a token saving is not this feature's claim.

Step 11 of 463's migration removes the old shape's arms from the tools, now that steps 12 and 13 have parked and deleted the old
clone. It is also the first shakedown run, which the GM decided on 2026-12-05 and which has not started: a set of ordinary tasks
run through the system, in his words "to make sure that everything basically works", the set being 463 step 11 (463's
`migration.md`, "Step 11 is the first shakedown run, on the GM's go", whose wording this is but for his quoted words).

## Requirements

- **FR-001 What it holds.** Feature 463's two open step-11 tasks: T034 (write step 11's tasks, the units) and T94 (`claim.rs`'s
  "is the MIRROR" refusal, which names only the old layout's mirror). Which two they are is the question the GM answered (463#2,
  "File step 11 (463 T034, T94) as its own feature with a fresh plan"), the session's wording; his words say "step 11" alone.

- **FR-002 Each moves whole, its meaning unchanged.** Each box moves into this feature's `tasks.md` under an id `make task-add`
  gives (T01, T02 at filing), naming its 463 id first, `(463 T<n>)`, its text otherwise as filed. A bare `T<n>` or "plan.md
  Step <n>" in a moved line means 463's. Three changes: T034's `(waits: T193 lands)` clause
  is dropped, and a sentence saying why is added to T01's line, since 463 T193 is ticked (463's `tasks-done.md`, read 2026-12-06) and a bare T193 here would name no task of this
  feature, and the line says so in prose; T94's `(waits: T034 lands)` is restated as a wait on this feature's id for T034; and a
  sentence is added to T01's line saying how it files the units (FR-003's short section). No plan
  section moves: T034 had none and T94's was an unfilled stub (`make plan-section T=T034,T94 F=463`, 2026-12-06); `make task-add`
  writes each a fresh stub here. The first two changes are the drafter's choices, not the GM's words nor
  the dispatch's, which said to keep the waits between the two: T94's is kept; T034's names a task already ticked. The third is
  the session's ruling of 2026-12-06, not the GM's words.

- **FR-003 A fresh, small plan.** This feature's `plan.md` holds step 11 alone, restated from 463's Step 11 and not copied from
  463's plan: the precondition as it stands, the GM's conditions on the start, the unit families and R0 last, the
  `/diagram/.clones/` entries step 11 moves, the verification (the narrow census, its command quoted whole), the run's measures
  (a pointer to `docs/process-decisions.md`) and the rollback. For each unit's files it points to 463's plan (`make plan-section
  F=463 STEP=<n>`, Steps 2 to 4) and copies no roster. "Small" is the GM's word with no number; the bound the success criteria
  measure, under 12,000 bytes at filing, is a GUESS, the drafter's (about a ninth of 463's 105K). The plan grows when T01 files
  the units: each with `make task-add F=476 SECTION=<file>`, the file a short section of a few lines with `{T}` for the id, naming
  the unit and pointing to the plan's "The units T01 writes", not `make task-add`'s default stub of about 2.4K. About 68 units then
  add about 20K, not about 165K (the session's ruling and estimate, 2026-12-06, not the GM's words).

- **FR-004 The start waits on the GM's go.** The GM, 2026-12-05 (463's `migration.md`): step 11 starts only after the lint changes
  land, and then he will "explicitly give the go-ahead rather than just having you start this on your own"; the same evening he
  widened the precondition to every tooling change already known ("I'd like to knock out these tooling changes that we already know
  about before we start"). Neither this spec nor its plan starts the run or says the go is given. T01 (463 T034) is held by a line
  of this feature's `queue.txt`, `waits=GM:463#1`, the open question "Start the 463 step 11 shakedown once 468 T278 reaches main?",
  in place of 463's line `waits=GM:463#0` (the earlier form of the same go). Naming 463#1 is the session's, from its dispatch, not
  the GM's words. T02 waits on T01 by its clause.

- **FR-005 No box dropped.** 463's T034 and T94 boxes are closed at the move with the pointer `moved to 476 T<n>`, the task as
  filed kept on the line (withdrawn by `make task-withdraw`, or ticked by `make tick` where withdrawal refuses), and 463's
  `tasks.md` says in one paragraph what moved; 463's `queue.txt` line for T034 goes with it. The pointer, the paragraph and the
  no-drop rule are the session's, after feature 475's move, not the GM's words.

- **FR-006 463 closes.** The GM: "Close out ... 463". The question he answered (463#2) asked to "close 463 when the
  shakedown starts"; closing it now, at the move, is the session's, from its dispatch, not his words. 463's `spec.md` Status line reads `Done 2026-12-06 - every task ticked or
  moved (step 11 to 476)`, then what stays open, then `it was: <the old status>`, as 475's reads. **An exception, for spec-fidelity
  to rule on**: 463's `GM review` box stays open, since its rows 463#0 and 463#1 (the shakedown's go) are kept, not answered, and
  T01's hold reads 463#1; the Status line names that box rather than tick it. The session accepted the exception on 2026-12-06
  (its ruling, not the GM's words): the box is the GM's own step, `make gm-reviewed F=463`, and the Status line reads `every task
  ticked or moved (step 11 to 476); its GM review box open, 463#0 and 463#1 unanswered`.

- **FR-007 Scheduling: the go, then 463's rank.** No tag and no `[benefit: ...]`. Past the GM's go, this feature's tasks rank
  first, as 463's did (463's plan, D9, "463 first, as far as the record ranks it"): the GM, 2026-12-01, "I do think that that one
  is a higher priority than the rest" (463's `request.md`), words that ranked the develop branch migration, of which step 11 is a
  step. Carrying the rank to 476 is the session's ruling of 2026-12-06, not the GM's words. 463's Q3 is carried with it and stays
  his: whether the rank stands above the `class perf` and `class bugfix` lines of `dev/builder-policy.txt`, which today outrank
  every feature's tasks. 463 held its place by the features' name order, with no line of that file; 476 sorts after 467 to 475, so
  name order alone does not rank it first, and that file's lines are set only by the GM's words, so this feature writes none.

- **FR-008 Done.** The feature closes when every box in its `tasks.md` is ticked or withdrawn and the run's report is written: the
  measures of a shakedown, taken against a recorded start time (`docs/process-decisions.md`, "How a shakedown run is measured",
  the record of the GM's words of 2026-12-05), which "the report compares ... to the run's start" (463's `migration.md`, the
  record's wording, not quoted as his). The trigger, and the report as this feature's `report.md`, are the drafter's.

## Out of scope

Writing step 11's units (T01's job, after the go). Starting the run. Closing 449, 468 and 470, which the same words ask for and
other dispatches do. 463's records other than its `tasks.md`, `queue.txt` and Status line: its `plan.md`, `migration.md` and
`gm-review.jsonl` stay as they are.

## Success criteria

- **SC-001** (FR-001, FR-002): this feature's `tasks.md` holds two open boxes, the first naming `(463 T034)` with no `(waits: ...)`
  clause, the second naming `(463 T94)` and waiting on the first by its id.

- **SC-002** (FR-003): `plan.md` has no `### Step` section of 463's copied into it, names the unit families R-G, R-H, R-T, R-S,
  R-X and R0 last, quotes the narrow census command, and is under 12,000 bytes at filing (`wc -c`; the bound a GUESS).

- **SC-003** (FR-004): `make queue F=476` lists T01 as waiting on GM:463#1, not READY, after 463's Status reads Done; nothing in
  `spec.md` or `plan.md` says the go is given.

- **SC-004** (FR-005): each of 463's two boxes is closed with `moved to 476 T<n>` and its text as filed, 463's `tasks.md` holds the
  move's paragraph, and 463's `queue.txt` names no T034.

- **SC-005** (FR-006): 463's `spec.md` Status opens `Done 2026-12-06`, names its open GM review box and ends with the old status.

- **SC-006** (FR-008): this feature's `tasks.md` holds no open box, its `report.md` compares the run's measures to its start, and
  `make speckit-todo` no longer lists 476.

- **SC-007** (FR-007): no box of this feature's `tasks.md` carries a tag or a `[benefit: ...]`; `spec.md` states the rank with
  its source and 463's Q3 open; this feature writes no line into `dev/builder-policy.txt`.

## Review history
- 2026-12-06, round 1: FAITHFUL.
