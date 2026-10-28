# Feature 405 - the engine and record findings moved from 385

**Feature Branch**: none (worked on `main` in a session clone)

**Created**: 2026-10-19

**Status**: In progress - started 2026-10-20 on the GM's word ("test the current state of things by starting feature 405 and fixing 1 claim"); ON HOLD from 2026-10-24 until feature 417 (all seeds pass) closes - the GM: "we might want to put our claims work on hold"

**Approved**: the GM, 2026-10-19, "Let's keep the current round of process tasks such that all open process tasks stay in 385 and everything else moves into a new feature.  Then we can finish and land our process tasks and then start the new feature after that ends up in main."

**Affects**: hamlet, research record

## The request

The GM, 2026-10-19, verbatim:

> Let's keep the current round of process tasks such that all open process tasks stay in 385 and everything else moves into a new feature.  Then we can finish and land our process tasks and then start the new feature after that ends up in main.

> But don't you start the new feature, just file it.

The GM, 2026-10-20, starting it:

> Done.  Now I think it would be good to test the current state of things by starting feature 405 and fixing 1 claim.  We'll then see how long that takes, how well it goes, how the time breaks down, etc.  This seems like a good way to evaluate the current state of our proceses and tooling.  When we're done we can look at the numbers and take stock of what to do next.

## What it holds

Every open task of feature 385 that was not process work, moved verbatim to `tasks.md` on 2026-10-19, each keeping its 385 id:

- the six remaining ranking rows of 385's FR-020 (385 T35-T40) and the one replacing T32's dead row (385 T144): seven claims on
  328's ranking, read as the round arbiter ruled on ask:t33-ranking-pick (live rows only; a kind not yet tried where one is left);
  released by amendment 10 (2026-10-23), not worked here;
- D17's side-by-side merge carried from 385 T03 (385 T12);
- the findings the claims and record checks of 385's tasks raised on code and pages those tasks did not change (385 T111-T147):
  lane ends and their trims, the bund and the field reach, the fixture seats, the track's fallbacks, and three record wordings.

## Requirements

- **FR-001 (each moved task)**: each task is worked as 385 worked its tasks - the checklist's part A answered, its decisions
  reviewed (or declared wording only), its checks run and recorded, a retro row - and lands by the route its change owes.
- **FR-002 (found work stays here)**: a finding a task's checks raise on code it did not change is filed as a new task of this
  feature (the GM, 2026-10-19, on 385: "Yes we should keep findings on code a task didn't change as new tasks in 385." - carried
  here with the work it governed) - except a finding the claims report holds, which is worked from the report (amendment 12):
  the new-task rule covers findings the report does not hold (record checks, tooling). The carry-filed tasks already open
  (T127, T137, T139, T140) stay and are worked.

- **FR-003 (the ranking rows)**: the seven ranking rows (385 T35-T40, T144) are taken from 328's ranking as the round arbiter
  read 385's amendment 7 on ask:t33-ranking-pick - live rows only, a kind not yet tried where one is left, else the top-ranked
  live row, said so in the task's Approach - each marked with its wave in 328's `audit/waves.json`.
  *Released by amendment 10 (the GM, 2026-10-23: "Sure go with option 2"):* the seven rows are not worked in this feature; their
  tasks (T01-T06, T24) close as released, and the rows stay open in 328's ranking for a feature the GM chooses to file. Every
  live open row was E3 or E4 (a form or several places, or research first) when released.
- **FR-003a (the close order)**: the knots family (T07, T26, T101, T104, T106) is solved in this feature (amendment 10), and T127
  (the claims carried from code a task left unchanged) is worked last, after every task whose landing could carry more into it.

- **FR-004 (the first round: one claim, then the numbers)**: the GM's 2026-10-20 start is one claim worked through FR-001's
  whole route, landing included; its time and where the time went are reported to the GM (`make where-time`, the feature
  report); no second task starts until the GM has looked at those numbers; a finding the round raises is filed under FR-002,
  not worked. The spec does not choose the claim; the session chose it at the start (T12, in `plan.md`).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-003): every task in `tasks.md` ticked with its retro row (a withdrawn one closed with its
  evidence), the ranking rows released unworked (amendment 10), and the GM's review box; and **`make claims-report` lists no open
  finding** - every finding it lists (drifted, needs research, mislabeled, unclaimed, undecided, cannot-tell) fixed and re-checked
  clean, or named by another open feature's task as the place it is fixed (that feature owns it); a known drift the round
  arbiter accepted for a landing stays DRIFTED and is fixed here. The DEFERRED findings the report counts and does not list stay
  deferred, and its UNRESEARCHED claims (the open research) are not findings to close. The report is the list worked: a
  finding is not copied into a task of its own here (amendment 12, the GM's question, 2026-10-28: "Do we really need to be marking individual claims in 405, given that 405 is the 'resolve all open claims in the claims report' feature?").
- **SC-002** (FR-004): the first round's one claim landed, and its time and breakdown reported to the GM before a second task
  starts.
- **SC-003** (FR-003a): T127 is the last task ticked, after the knots family (T07, T26, T101, T104, T106), each of which landed
  here or closed with its evidence.

## Review history

- **spec-fidelity round 1 (2026-10-20): CHANGES REQUIRED, 3 items.** Today's scope (one claim, then the numbers) carried by
  no requirement - FR-004 and SC-002 added, the 2026-10-20 words quoted; "ten claims" -> seven; 385's found.jsonl rows never
  filed - T28 maps all 63. The aside (a `**Lands open**:` line) taken.
- **spec-fidelity round 2 (2026-10-20, verify): FAITHFUL.** All three resolved; the report is to say how the round went, not
  only its numbers (aside, taken).
- 2026-10-28, amendment 12 (the GM's question on per-claim tasks): SC-001 closes the feature on `make claims-report`, the
  findings another feature's task owns left with it, the DEFERRED ones deferred, an arbiter-accepted known drift fixed here;
  FR-002's new-task rule kept for findings the report does not hold; the 24 per-folder
  buckets (T141-T164, a 2026-10-26 snapshot) and T166 withdrawn. Round 1 (spec-fidelity-verify): CHANGES REQUIRED, 3 items - the arbiter-accept route removed, FR-002 reconciled,
  the GM's words added to request.md.
