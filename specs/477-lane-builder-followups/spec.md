# Feature 477: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-06

**Status**: Open - the follow-ups of features 468 and 470, filed at the GM's asking (2026-12-06)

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

- **Closing on the last tick exists.** A feature closes when every task is ticked, or when its status line opens `Done`,
  `Superseded by NNN` or `Withdrawn` (`docs/spec-kit-and-reviews.md`): nobody has to close it by hand. A tick that would tick a
  feature's last open boxes runs the closing check first (`rust/gate/crates/task/src/tick.rs`, feature 375 FR-009/FR-014), which
  owes the feature's `report.md`. `make speckit-todo` lists the features not closed by stage, and a feature whose only open box is
  its GM review under `DONE - GM REVIEW PENDING`; on 2026-12-06 that group held 0 and the closed list 364 (observed 2026-12-06,
  method: `make speckit-todo ALL=1`). The "six features with no open tasks" the session mentioned are not measured again here.
- **The gap is real in another form: features that never drain.** 468 and 470 kept being given new work while they finished the
  old: review findings on their changes and follow-ups were filed into them (468's two open tasks today are both such findings, of
  batch lane-233), so their last box was not reached and the closing at the last tick did not run. What is missing is a tool that notices such a feature and proposes closing it and carrying its open work
  into a follow-ups feature, as this feature does by hand for 468 and 470 (FR-008). That this is the gap is the session's reading of
  his question, not his words; `spec-fidelity` is asked to rule on whether it answers him.

## Requirements

- **FR-001 What it holds.** 470's open T86 (here T01); whatever of 468 is still open when 468 closes (FR-005); the review findings
  on 468's and 470's changes filed from their close on (FR-006); and two tasks of its own, T02 (FR-007) and T03 (FR-008).
  `request.md`: "477 receives feature 470's open T86 and whatever of feature 468 is open when it closes ..., each with its plan
  section and a pointer from its old box, none dropped; review findings on 468's and 470's changes from then on are filed here".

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

- **FR-005 468 closes once its last box lands, not before.** Its open tasks (T279 and T280 at this writing; T280 being built) land
  in 468. Once its last open box but the GM review lands, its status line is set to `Done` the same way as 470's (FR-004). A task of
  468 still open at the moment it is closed moves here by FR-002 and FR-003, none dropped. The order (land first, close after) is
  the session's, after the GM's "Close out... 468 and 470".

- **FR-006 Findings on 468's and 470's changes are filed here.** From each feature's close on, a review finding on a change of 468
  or 470 (a tier review's carried finding, a fix-up check's finding, a task filed by hand) is filed into 477 (`request.md`). Until
  T02 lands, the tooling files such a finding under the closed feature (FR-007): the session moves each one here by FR-002 and
  FR-003 when the filing names it. That interim is the session's, not the GM's words.

- **FR-007 T02: the tooling routes a closed feature's findings.** Observed 2026-12-06, method: reading the code. `make tier-review`'s
  record and its `DO=fixed` carry file each carried finding under its change's own feature, else `HOME`, feature 464
  (`rust/gate/crates/lane/src/review.rs`, `home` and `carry`; `HOME` = "464", closed 2026-12-01); `make task-add` keeps a filing into
  a closed feature and says no walk of the scheduling policy offers it (`rust/gate/crates/task/src/task_add.rs`, `closed`, 470
  T153). So 468's and 470's findings, and the fallback's, would still land in closed features, unoffered. T02 files such a finding
  into the open feature that receives that closed feature's follow-ups (468 and 470: 477). How the tooling learns which feature that
  is, and what it does for a closed feature with no follow-ups feature, is T02's plan to choose, the simpler route first.

- **FR-008 T03: a feature that does not drain is flagged, and the close-and-carry proposed.** The tooling flags a feature whose live
  `tasks.md` or `plan.md` passes a size, or whose open task count keeps growing, and proposes to the session closing it and carrying
  its open tasks into a follow-ups feature, at `make speckit-todo` and at the session's start notice. It proposes; it does not close
  or move anything. Both bounds are knobs, labeled GUESS, not researched figures: the size (bytes of the live file) and "keeps
  growing" (the open count grown over a span T03's plan names). The task is the session's answer to the GM's question (Why), not his
  words.

- **FR-009 Scheduling: ordinary tasks.** The GM said nothing about when these tasks are worked. They rank as ordinary tasks: no tag,
  `[benefit: ...]` or `(waits: ...)` beyond what a moved line carried, and no line of this feature's in `dev/builder-policy.txt`.
  The session's choice, as 475's FR-006.

- **FR-010 Done.** The feature closes when every task in its `tasks.md` is ticked or withdrawn. That trigger is the session's.

## Out of scope

Closing 463 and 449, and step 11 as its own feature (features 476 and 478). Any design of a moved task's own: each carries its own
plan section. 468's open tasks while they are open in 468. Closing a feature automatically: T03 proposes, the session and the GM
decide.

## Success criteria

- **SC-001** (FR-001, FR-002): 477's `tasks.md` holds T01 naming `(470 T86)` and `after 470 T59`, and 477's `plan.md` its section under
  T01; 470's `plan.md` holds no `### T86` section.

- **SC-002** (FR-003): 470's `tasks.md` shows T86 closed with the pointer `moved to 477 T01` and the task as filed.

- **SC-003** (FR-004): 470's spec's status line opens `Done`; 470 has a `report.md`; `make speckit-todo` no longer lists 470 among
  the open features.

- **SC-004** (FR-005): once 468's last task but the GM review lands, its status line opens `Done`, and every task of 468 is ticked,
  withdrawn or closed with `moved to 477 T<n>`.

- **SC-005** (FR-006, FR-007): with T02 landed, a tier review finding recorded on a change of 468 or 470 is filed as a task of 477;
  and a finding on a closed feature with no follow-ups feature is filed where T02's plan says, never unoffered in silence.

- **SC-006** (FR-008): with T03 landed, `make speckit-todo` and the session's start notice name a feature past either bound, with the
  close-and-carry proposal, and name none under both; each bound is a knob labeled GUESS.

- **SC-007** (FR-009): no line of this feature's `tasks.md` carries a tag, a `[benefit: ...]` or a `(waits: ...)` a moved line did
  not carry, and this feature writes no line into `dev/builder-policy.txt`.

- **SC-008** (FR-010): this feature's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 477.

## Review history
