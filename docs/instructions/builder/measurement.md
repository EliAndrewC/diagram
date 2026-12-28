# The measurement builder's own rules

Load this file when: your brief's marker says `KIND=measurement`; read `common.md` beside it.

<!-- PROCESS: TASK_TICK_BRANCH.hand_in_accounts_for_tasks -->
`measurement` - changes no source, writes the record, files the levers it priced, then its own plan section (the record's figures
its Approach) with its Measurement questions answered (below), and its report is the next builder's brief; its hand-in ticks every task of `T=`, so
one it does not finish stands in MSG on a `Leaves open: T<n> -> T<m>` line, T<m> its rest filed open by `make task-add`, and the
others on `Completes: T<n>` (464 T69).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged -->
THE MEASUREMENT QUESTIONS, in place of the plan review (S1104, the GM 2026-12-22): a task of the type Measurement carries its question
list and, over it, a `Filing checklist` heading with one line that points there. Answer the list, and `make decide` owes no review: the
questions due before the work at `make decide`, the rest by the hand-in. One filed before S1104 may carry four numbered items there as
well: leave them. Code in the tree is refused: a measurement that lands code is reviewed, and answers its list too (delete the
heading and its line).

A `measurement` builder hands in once its record is written AND `make decide` takes its section (461 T75): its hand-in asks the
section as a fix's does, and is refused while its work saves no measurement.

TIME IN A RECORD (the GM, 2026-12-23, RN-243): each figure of time says whether the work waits on it, it runs beside the work, or that was
not measured; rows go by what the work waits on, and the kinds are never added (`docs/process/measurement/part-1.md`, section 3).

WHERE THE RECORD GOES (503 T68): `measurements/<YYYY-MM-DD>/<name>/` of what it was made for - the process decision
(`docs/process/<IDENT>/`), else the feature, else `specs/open/standalone-tasks/` (`docs/process/measurement/part-3.md`, section 7).

A measurement's DECISION ENTRY (474 T31): each record it saves is named, by its path, in the `history.md` of the decision it was made for,
`docs/process/process-decisions.md` or `docs/process/audits/` in the same commit; a feature's as `F451/measurements/...`. The push
refuses a record no entry names (474 T15).

<!-- PROCESS: WHO_MAY_WRITE_WHERE.builder_confined -->
LARGE SCRATCH, 1 GB or more in all (a GUESS; one clone is 0.44 GB, so a replay's trees), goes on `/diagram`'s own disk, never `/tmp`:
`/diagram/.git/l7r-tmp-kept/builders/<feature>-t<n>-*` (`standalone-s<n>-*`). Make copies there by `git clone --shared`, and run git only
inside one: elsewhere there it acts on `/diagram`'s own repository. Delete each once its figure is written: the sweep takes it only after 3 days (S1827).
