# Feature 477: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-06

**Status**: Done 2026-12-18 - closed at the GM's asking (489's `request.md`, 2026-12-16: "I think that we should close out the feature entirely as a preference"); its 147 open tasks moved to 489, 492, 493 and 494 (489 T07, `specs/task-map.tsv`). Was: Open - the follow-ups of features 468 and 470, filed at the GM's asking (2026-12-06)

**Successors**: 489, 492, 493, 494

**Affects**: tooling

**Approved**: the GM, 2026-12-06, "Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449."

A feature he asked to be filed is approved by the asking (the GM 2026-10-18: "you should treat features that I have asked to be
filed as automatic approval, and therefore you should not ask in the future").

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks
come from.

## Why

The GM, 2026-12-06 (`request.md`), asked which features "we should make sure to close out now", because "when a feature grows very
large, then some of its files get large enough that they end up being very token inefficient", and named 468. The session's answer
(`request.md`, its measure of 2026-12-06): 468 stood at 278/281 tasks (live `tasks.md` 4.6K, `plan.md` 15.5K), 470 at 165/167
(2K, 6K); builders are refused the archives and get one plan section at a time, while plan reviews and spec-fidelity read a live
`plan.md` whole, so the reading cost sits in 463 and 449 (105K and 113K), not in these two. He answered: "I think I still like closing those things for tidiness, even
if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449."
This feature is where 468's and 470's open work and later findings go so that both can close. (463 and 449 are features 476 and
478's, not this one's.)

He also asked, the same message: "does that mean that we have a tooling deficiency in which features are not getting closed out
when their tasks are all done? Or I guess even looked at to see if their tasks are all done? ... if the last task is clicked and
checked off or whatever, then that automatically causes someone to look at it and see whether that means that the feature is done,
and then close it out if it is." **The answer from the record, the session's reading:**

- **Features with all their work done do sit open: measured, the session puts the answer to him.** A feature closes when every task is ticked, or
  when its status line opens `Done`, `Superseded by NNN` or `Withdrawn` (`docs/spec-kit-and-reviews.md`); a tick that would tick a
  feature's last open boxes runs the closing check first (`rust/gate/crates/task/src/tick.rs`, feature 375 FR-009/FR-014), which
  owes the feature's `report.md`. A feature's GM review box (`[lands-open]`) is the GM's to tick, so a feature whose other boxes
  are all ticked stays open until it is ticked or its status line is set. Observed 2026-12-06, method: a grep for `^- \[ \]` in
  each feature's `tasks.md`, each one's status line, and `make speckit-todo`: at least five features, 385, 413, 431, 450 and 453,
  have every task ticked but the GM review box, each has a `report.md`, each status line reads `Draft` or `In progress`, and
  `make speckit-todo` lists them under `IN PROGRESS`, while its `DONE - GM REVIEW PENDING` group lists only 468 (280/281). These
  five are likely most of the "six features with no open tasks" the session mentioned; not every open feature was swept, and why
  the five are listed under `IN PROGRESS` and not with 468 was not established. So the answer to "is that something that we are
  missing that we need?" is not that no gap exists: features with no open work but the GM's review are not closed or flagged as
  such. Whether to close them, or have the tooling close or flag such a feature on its last tick, is the GM's to decide; the
  session puts this measured answer to him in its own message (its ruling, 2026-12-06).
- **A feature with nothing left for the GM to review reads closed (T04).** The GM, 2026-12-06 14:51 UTC (verbatim, the
  coordinating session's transcript, kept in `request.md`), on the five: "Do those five features have actual questions which are
  waiting for my review? Or is it just that there was, at some point, something escalated as needing my review, but when you look
  at it now, it seems obvious that I don't actually need to be asked?" None had a row waiting (431, 450 and 453 none filed; 385's
  108 and 413's 2 all reviewed). The session answered him that a feature whose only open box is the GM review, with no
  gm-review.jsonl row left unreviewed, would close itself, and a feature with unreviewed rows stays listed for him; he did not
  object. The GM's words are a question, not a ruling in those terms: reading them with his "close it out if it is" (above) as
  leave to close such a feature is the session's. The close is a reading of the state (`make speckit-todo`, the feature-approval
  guard), never a tick of the box; ticking the box (T08) and asking the close check first (T07) are tasks here. Closing a feature
  on its last tick in any other case is not.
- **Whether a large or long-running feature is a problem is an open question, gone to the process reviewer.** The session had
  proposed a tooling task here to flag large or growing features; the GM, 2026-12-06 (verbatim, as kept in
  `F449/port-talk-gm-goal.md`): "I think that rather than just presuming that we should do this in a tooling
  task in 477, uh, let's actually just pass that question off to the process reviewer, because I genuinely do not know whether it
  is a problem for things to grow this large. ... in the meantime, I don't want to spend time implementing a fix for something that
  might not be a problem. ... that's why I would prefer to not have an open task for it now." The question is in the process
  reviewer's notes, that file, under 2026-12-06. This feature files no task for it: T03, filed for it, is withdrawn.

## Requirements

- **FR-001 What it holds.** 470's open T86 (here T01); whatever of 468 is still open when 468 closes (FR-005; none was); the review findings
  on 468's and 470's changes filed from 2026-12-06 on (FR-006); and one task of its own, T02 (FR-007). (T03, filed for flagging
  large or growing features, is withdrawn: Why.) `request.md`: "477 receives feature 470's open T86 and whatever of feature 468 is
  open when it closes ..., each with its plan section and a pointer from its old box, none dropped; review findings on 468's and
  470's changes from then on are filed here"; FR-006 reads that "then" by the session's later words.

- **FR-002 A moved task moves whole, its meaning unchanged.** Its box, its continuation lines and its plan section (`### T<n>` and
  `### T<n> Approach`) move here under the id `make task-add F=477` gives it, its old id named first, `(470 T86)`. A bare `T<n>` in a
  moved line or section means the task of that number in the feature it came from. The line's text is otherwise unchanged but where
  the scheduler would read a box of this feature: `after T<n>` is qualified to the task it meant (T01: `after 470 T59`). The plan
  section moves whole with only its headings renumbered (470 T86's was an unfilled stub at the move). These are the session's rules,
  after 475's move from 463, not the GM's words.

- **FR-003 No box dropped.** Each moved box in its old feature is closed with the pointer `moved to 477 T<n>`, the task as filed
  kept on that line. 470 T86's was closed by `make task-withdraw` (`Withdrawn 2026-12-06: moved to 477 T01 ...`), which also
  removed its unfilled plan stub from 470's `plan.md`; where a withdraw is refused (a filled section, the feature's last open box),
  `make tick F=<feature> T=<id> NOTE="moved to 477 T<n>"` closes it instead. The choice of the withdraw is the session's.

- **FR-004 470 closes now.** Its spec's status line opens `Done 2026-12-06`, naming the move and the GM's words, as 475's reads. Its
  GM review box stays in 470 and stays open: it is the GM's review of 470's own work, not open work to carry (the session's choice;
  the GM did not say). Its `report.md` is owed by the closing check (feature 375 FR-009) and is written with `make feature-report
  F=470 WRITE=1`.

- **FR-005 468 closes once its last box lands, not before.** Its open tasks at this feature's filing, T279 and T280, landed in
  468 (`make land`, ticked by 1f6fc0a44b and da7b6d1cc4, 2026-12-06; T280 in batch lane-235), leaving only its GM review box open.
  Its status line opens `Done 2026-12-06` the same way as 470's (FR-004), its GM review box stays in 468 and stays open, and its
  `report.md` is written with `make feature-report F=468 WRITE=1`. No task of 468 was open when it closed, so none moved here
  (FR-002 and FR-003 would have moved one, none dropped). The order (land first, close after) is the session's, after the GM's
  "Close out... 468 and 470".

- **FR-006 Findings on 468's and 470's changes are filed here.** From this feature's filing on (2026-12-06), a review finding on a
  change of 468 or 470 (a tier review's carried finding, a fix-up check's finding, a task filed by hand) is filed into 477, not into
  468 or 470, so 468's open tasks are those open at this filing and do not grow before it closes (FR-005). The session's words,
  2026-12-06: "468 closes once its last box lands (T280 is handed in), and later findings are routed here"; reading "later" as from
  this filing, not from 468's close, is the session's choice, not the GM's words. Until T02 lands, the tooling files such a finding
  under its change's feature, 468 or 470, both closed (FR-004, FR-005, FR-007): the session moves each one here by FR-002
  and FR-003 when the filing names it. That interim is the session's, not the GM's words.

- **FR-007 T02: the tooling files 468's and 470's findings into 477.** Observed 2026-12-06, method: reading the code. `make
  tier-review`'s record and its `DO=fixed` carry file each carried finding under its change's own feature, else `HOME`, feature 464
  (`rust/gate/crates/lane/src/review.rs`, `home` and `carry`; `HOME` = "464", closed 2026-12-01); `make task-add` keeps a filing into
  a closed feature and says no walk of the scheduling policy offers it (`rust/gate/crates/task/src/task_add.rs`, `closed`, 470
  T153). So 468's and 470's findings would still land in 468 and 470, unoffered now that both are closed. T02 files a finding on a
  change of 468 or 470 into 477. How the tooling learns that is T02's plan to choose, the simpler route first.

- **FR-009 Scheduling: ordinary tasks.** The GM said nothing about when these tasks are worked. They rank as ordinary tasks: no tag,
  `[benefit: ...]` or `(waits: ...)` beyond what a moved line carried, and no line of this feature's in `dev/builder-policy.txt`.
  The session's choice, as 475's FR-006.

- **FR-010 Done.** The feature closes when every task in its `tasks.md` is ticked or withdrawn. That trigger is the session's.

## Out of scope

Closing 463 and 449, and step 11 as its own feature (features 476 and 478). Any design of a moved task's own: each carries its own
plan section. 468's open tasks while they were open in 468 (none was open at its close, FR-005). Flagging a large or growing feature: the question is the
process reviewer's (Why), and no task here holds it. Closing a feature automatically in any case but one whose only open box is
its GM review with no row left for him (T04, T07, T08, read from the GM's question of 2026-12-06 14:51 UTC, Why): the GM's to
decide on the measured answer the session puts to him (Why), and no task here holds it. Routing the findings on any
closed feature but 468 and 470 (another feature's to its follow-ups feature, or a closed feature with none to a fallback): not
asked for, and T02 does not reach it without the GM's approval.

## Success criteria

- **SC-001** (FR-001, FR-002): 477's `tasks.md` holds T01 naming `(470 T86)` and `after 470 T59`, and 477's `plan.md` its section under
  T01; 470's `plan.md` holds no `### T86` section.

- **SC-002** (FR-003): 470's `tasks.md` shows T86 closed with the pointer `moved to 477 T01` and the task as filed.

- **SC-003** (FR-004): 470's spec's status line opens `Done`; 470 has a `report.md`; `make speckit-todo` no longer lists 470 among
  the open features.

- **SC-004** (FR-005): 468's status line opens `Done`; 468 has a `report.md`; every task of 468 but the GM review is ticked,
  withdrawn or closed with `moved to 477 T<n>`.

- **SC-005** (FR-006, FR-007): with T02 landed, a tier review finding recorded on a change of 468 or 470 is filed as a task of 477.

- **SC-007** (FR-009): no line of this feature's `tasks.md` carries a tag, a `[benefit: ...]` or a `(waits: ...)` a moved line did
  not carry, and this feature writes no line into `dev/builder-policy.txt`.

- **SC-008** (FR-010): this feature's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 477.

## Review history

- 2026-12-06, round 1: CHANGES REQUIRED, 3 items (Why's closing answer measured again; automatic closing removed from reviewer; T02 narrowed to 468 470), applied.
- 2026-12-06, round 2: FAITHFUL.
- 2026-12-14, round 1 (477 T515's plan amendment, 43d587bcad): CHANGES REQUIRED, 2 items (T515 section restored from parked; deferral repointed to T537), applied.
- 2026-12-14, round 2: CHANGES REQUIRED, 1 item (found-and-left and green-after reworded to record), applied.
- 2026-12-14, round 3: FAITHFUL.
- 2026-12-17, round 1 (the Successors line, 489 D3, 8daf326e76): FAITHFUL.
