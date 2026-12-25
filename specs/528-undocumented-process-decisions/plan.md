# Plan - feature 528: the process decisions made since the idents were assigned

Each task documents one group of the survey's findings, by `findings/how.md`.

<!-- plan-archive: T03 to T12 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T12 Approach (checklist part A)

1. **The goal, in the world.** Someone changing how a conversion is closed out reads one card that says what was chosen and why, and finds
   it from the script, the agents and the hand-in's code.
2. **The constraints.** `findings/how.md`; `docs/process/process-format.md`'s rules; no tool's behavior changed; a light tree, where
   nothing compiles.
3. **Where each comes from.** G: the GM, 2026-12-24, this feature's `request.md`: "Document the current state of it, and then do the
   annotation in the code and in the documentation". O: `how.md` and the light tree's limit.
4. **Do they describe the world here?** Yes: each site was opened. A rule's reason is from its task's line, the GM's words in the
   feature's request, the audit entry or the site's own comment, whichever states it; not every task's plan section was read.
5. **The order.** The rules placed, then cited, then the files written, then `refs.json`.
6. **The exits.** Green: the ident check and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One commit.
9. **Done, measured.** `check process-idents --of CLOSE_OUT_RUN_BY_SCRIPT` finds no problem (observed 2026-12-25), and all 13 lines of the group
   file hold an outcome.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.

