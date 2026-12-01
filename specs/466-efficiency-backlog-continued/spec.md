# Feature 466: the efficiency backlog, continued - feature 462's open tasks, carried on after it closes

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-01

**Status**: Superseded by 467-474 - the GM 2026-12-01 split 462's open tasks into eight features by category ("split out 466 into 8 different features, one for each of those categories"); nothing was moved here

**Affects**: tooling

**Approved**: the GM, 2026-12-01, "it sounds like there's enough tasks there that we should probably do the thing where we pull those tasks into a new feature and then close out the existing one for efficiency"

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md`, `plan.md` and `queue.txt`, which the moved tasks
come from.

## Why

Feature 462 (the efficiency backlog) has grown past the size where its files cost every reader: 124 open boxes in its `tasks.md`
(observed 2026-12-01, method: counting `- [ ]` lines). The GM, 2026-12-01: "it sounds like there's enough tasks there that we should
probably do the thing where we pull those tasks into a new feature and then close out the existing one for efficiency", and "I don't
think we should work them right now because I want to do The develop branch layout thing first". On what runs beside that layout
(feature 463), the same day: "let's definitely do the develop branch layout, with the ten open bug fixes interleaved beside it".

## Requirements

- **FR-001 What moves, and when.** The GM's order is pull, then close. At the move, every box open in 462's `tasks.md` moves here,
  except the ten open bug fixes he named, 462 T607, T630, T631 and T635-T641 (the ten boxes tagged `[bugfix]`). Those ten stay in
  462 to be built beside feature 463. **Exception, for spec-fidelity to rule on:** the ten are excepted from the move. That they
  stay in 462 rather than move here open is the session's choice, so that 462 closes as they land (FR-004). The rule is the set, not a count: 114 boxes would move, by the 124 open less the ten
  (observed 2026-12-01, by the method in Why). 462 took a filing that day (T642), so the count at the move may differ. Each moved box
  keeps its 462 id as its own id here and names it in its line, `(462 T<n>)`. Its plan section, and its `queue.txt` line if it has
  one, move with it. A bare `T<n>` in a moved line or section keeps the meaning it had in 462 (462's `tasks.md`: in a line moved
  there from 451, it is 451's task). Each 462 box is closed at the move with a pointer to its line here. No task is dropped, and none
  changes its meaning in the move. The pointer and the no-drop rule are the session's words, after 462 FR-002 and 465 FR-001, not
  his.
- **FR-002 The scheduling rules come with the tasks.** A moved line keeps its tags, its `[benefit: ...]` estimate and its
  `(waits: ...)` unchanged, and the scheduling policy, `dev/builder-policy.txt`, ranks them here as it ranked them in 462. 462's
  `tasks.md` rules for its tasks apply here as written: `research: rendering`, the HELD-file note and `make guard-edit`, American
  spellings, hyphens only.
- **FR-003 Held until 463 is done.** No task of this feature is started while feature 463 (the develop branch layout) is open,
  except a task the GM names. Two parts of this are the session's words, not his: the reading of his "I don't think we should
  work them right now ... I want to do The develop branch layout thing first" as "until 463 is done", with "done" read as
  `make speckit-todo` listing 463 as closed.
  **Exception, for spec-fidelity to rule on:** a task the GM names is started despite the hold. This is the session's words, not
  his. None is named today: the ten bug fixes he named stay in 462 (FR-001).
  **Exception, for spec-fidelity to rule on:** while the hold lasts, it overrides the policy's class perf for this feature's tasks.
  That class ranks performance work first "regardless of what feature they are attached to" (the GM 2026-11-28; "can we in general
  priotitize performance improvements going forward?", 2026-11-20). His later words of 2026-12-01 hold this feature back. The policy
  has no form today that holds a feature back (its forms: class, benefit, all, floor, share). This spec does not settle how the hold
  is kept.
- **FR-004 462 closes once the ten land.** When 462 T607, T630, T631 and T635-T641 have landed and 462 has no open box, 462 is closed
  (the GM's "and then close out the existing one"; the trigger is the session's).
- **FR-005 New filings.** From the move on, a task that would have been filed in 462 is filed here (`make task-add F=466`). This
  includes the long-running measurements feature 465 FR-002 sent to 462. **Exception, for spec-fidelity to rule on:** a defect
  that blocks one of the ten from landing is filed in 462. This is the session's choice, the simpler route once 462 is closing, after 462 FR-001's rule for
  451. The GM did not say where new filings go.
- **FR-006 Done.** Every task moved or filed here is built and landed; then this feature closes.

## Out of scope

Any design of its own: each task carries its own plan section. Feature 463's layout. The ten bug fixes, which stay in 462. The GM
also asked, in the same message, for the session to "characterize the types of efficiency improvements that are in there". That is
the session's answer to him, not this feature's record. This is the session's choice.

## Success criteria

- **SC-001** (FR-001, FR-002): after the move, every box that was open in 462 is open in 462 as one of the ten, or closed there with
  a pointer to a line here that keeps its 462 id and its tags. No box is dropped, and none changes its meaning.
- **SC-002** (FR-004): once the ten have landed, 462's `tasks.md` holds no open box and `make speckit-todo` lists 462 as closed.
- **SC-003** (FR-003): from the move until 463 is closed, no task of this feature is started unless the GM named it.
- **SC-004** (FR-006): this feature's `tasks.md` holds no open box and `make speckit-todo` lists 466 as closed.

## Review history
