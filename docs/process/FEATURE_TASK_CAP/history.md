## A feature's size capped (2026-12-16, 489 T02)

- **Weighed**: features left to grow, their large files split or archived; or a cap on a feature's tasks until the process reviewer
  has looked (RN-199). The GM's words are in 489 request.md, "2026-12-16: close out a long-lived feature, a 100-task cap until the
  process reviewer looks".
- **Rejected**: splitting and archiving alone: the files stay in the feature's directory, where an agent may still load them.
- **Taken**: `task_cap`, at the GM's 100, with the count as 489's spec has it (FR-001). Answers RN-018 with `task_cap`.
  Answers RN-052 with `task_cap`. Answers RN-176 with `task_cap`. Answers RN-179 with `task_cap`. Answers RN-181 with `task_cap`.
- **Reopens**: the process reviewer's ruling on RN-199; or, of the last 500 landed tasks, more than 20% filed in features that filled
  while under 200 KB, or more than 5% whose filing needed a successor's claim of over 30 minutes of session time. Every figure is a
  GUESS, the 200 KB and the 30 minutes those of `docs/process/audits/feature-task-cap.md`.

## A closed feature refuses a task (2026-12-16, 489 T02, 489 D2)

- **Weighed**: a filing into a closed feature kept, with a word said of it, as 470 T153 had it; or refused.
- **Rejected**: kept with a word: the box would sit open where no live work looks.
- **Taken**: `closed_takes_none`, whatever the feature's count.
- **Reopens**: live work that reads a closed feature's directory again.

## The move of a closing feature's tasks (2026-12-16, 489 T04, 489 T05)

- **Weighed**: a moved task keeping its number, or taking its successor's next one (489 D4).
- **Rejected**: keeping it: 477's open ids ran to T644, so the successor's own ids would have jumped past them.
- **Taken**: `moved_only_at_close`, with `old_reference_followed` for the ids left behind, and `successor_part_filled` at 50, a GUESS of
  489's spec (FR-011).
- **Reopens**: an old reference that a reader does not follow, or a further close-out with a successor that reaches the cap within
  the next 200 landed tasks after the move (a GUESS).

## A full feature left open (2026-12-19, 494 T99)

- **Weighed**: a full feature closed and its open tasks moved, which 489's spec preferred until then (FR-013); or left open, its new tasks
  going to a successor. The GM's words are in 494's request (`request/03-2026-12-17-a-hook-never-compiles-the.md`), "2026-12-19: a feature
  at its task cap is left open, not closed".
- **Rejected**: closing it: the GM found that "unnecessarily complicated", and had meant the one large close-out to happen once.
- **Taken**: `full_left_open`, and `moved_only_at_close` kept for a feature he asks to close.
- **Reopens**: the GM's word.

## An ident of its own (2026-12-25, 528 T21)

- **Weighed**: which decision owns the cap, which cited a GUESS: `FEATURE_FILED_WITH_GM_APPROVAL`, `FEATURE_CLOSES_WITH_REPORT`,
  `MARKDOWN_SIZE_CAPPED`, `PLAN_READ_BY_SECTION`, or an ident of its own.
- **Rejected**: `FEATURE_FILED_WITH_GM_APPROVAL`: it asks whose approval a new feature has. Its `overflow_line` reads this cap, but
  another cap would not reopen who approves.
- **Rejected**: `FEATURE_CLOSES_WITH_REPORT`: it says what a close must carry, and a full feature is not closed.
- **Rejected**: `MARKDOWN_SIZE_CAPPED` and `PLAN_READ_BY_SECTION`: they bound one file and one read, whatever the feature's size, and the
  cap was set because the GM did not hold that to be enough.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-32-40Z/` - of the features filed since the cap, 20 hold 90 to 99 tasks and none more. Their
    directories hold 0.34 MB at the smallest, 0.68 at the median and 2.25 at the largest, so none is under the 200 KB. What claiming
    a successor costs was not timed.
- **Reopens**: a rule about how many tasks a feature holds, or where its tasks go, found in the code that this card does not hold.

## The general features' tasks made standalone (2026-12-25, 498 T12)

- **Weighed**: the open tasks of the follow-up and procedure features left in them at the move of `specs/`, or made standalone tasks, which
  498's spec asks (FR-008), the GM wanting them in a backlog of single files.
- **Rejected**: leaving them: each such feature reaches its cap and needs a successor, though nothing but the filing joins its tasks.
- **Taken**: `general_to_standalone`, its two names 498 T12's plan section's, a held task left in place by 498's
  FR-010. `moved_only_at_close` stands for a move into a successor.
- **Reopens**: a general feature filed again after the move.

## One task moved by itself (2026-12-25, S1522)

- **Weighed**: a command of its own, or the closing move given one task's name.
- **Rejected**: a command of its own: it would carry the same file, reviews, holds and queue place by a second copy of the code.
- **Taken**: `one_task_moved`, for the reason in `why.md`. `old_reference_followed` now holds for a standalone task moved into a feature
  too, which its readers had not followed.
- **Reopens**: a task that must be moved while its builder works on it.

## The last task moved away closes its feature (2026-12-25, S1537)

- **Weighed**: one task's move closing nothing, against closing the feature whose last open task it takes.
- **Rejected**: closing nothing: no tick and no hand-in follows, so a finished feature would stand open with nobody told.
- **Taken**: `one_task_moved`, the close itself being `FEATURE_CLOSES_WITH_REPORT.last_task_moved_away`.
- **Reopens**: a feature closed so that still had work to be filed in it.

## Tasks moved one by one (2026-12-26, S1872)

- **Weighed**: a group of tasks moved whole, against each task by itself.
- **Rejected**: the group: only a line of a feature's `queue.txt` made one, and no code reads that file any more.
- **Taken**: `successor_part_filled`: a successor is filled task by task, in the lane's order.
- **Reopens**: two tasks that one builder must take together, split between two features by a move.

## The standalone filing printed at the cap (2026-12-26, S21)

- **Weighed**: the refusal naming a successor alone, against printing the standalone command beside it.
- **Rejected**: the successor alone: six builders in one day could claim none, and left what they found unfiled.
- **Taken**: `standalone_named`, for a full feature and a closed one alike, since both leave a builder nothing to run.
- **Reopens**: work that belongs to a feature's goal filed as standalone tasks because the command stands ready.

## 2026-12-27: what a task costs by its feature's size (S2167)

- **Weighed**: tokens a task in features of 100 tasks or more against smaller ones, on the same days (RN-137, RN-176).
- **Taken**: `task_cap` unchanged, its ruling still the process reviewer's. No effect of size is shown: 1.06 times the tokens, 0.83 to 1.33.
  A feature handing in over five days or more costs 1.19 times a shorter one's (1.05 to 1.35), its cause not found.
  Answers RN-137 with `task_cap`.
- **Rejected**: reading the cap as proved or as needless: a third more is not ruled out, and only two features passed 100.
- **Reopens**: as RN-199's ruling; these figures are for it.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 3.
