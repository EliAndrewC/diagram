# The measurement builder's own rules

Load this file when: your brief's marker says `KIND=measurement`; read `common.md` beside it.

<!-- PROCESS: TASK_TICK_BRANCH.hand_in_accounts_for_tasks -->
`measurement` - changes no source, writes the record, files the levers it priced, then its own plan section (the record's figures
its Approach) with its Measurement questions answered (below), and its report is the next builder's brief; its hand-in's MSG accounts for every task of `T=` on a
`Completes: T<n>` or `Leaves open: T<n> -> T<m>` line, T<m> its rest filed open by `make task-add` (464 T69,
`land/hand_in/completes.rs`: the landing ticks every task of a done line, and on 2026-11-29 461 T83 and T148 were ticked by
measurements that completed neither). (Past review-tier `builder`, the `Decisions:` list of `common.md`'s REVIEW TIER takes the
plan section's and checklist's place, as the block's STOP POINT says.)

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged -->
THE MEASUREMENT QUESTIONS, in place of the plan review (S1104, the GM 2026-12-22): a task of the type Measurement carries its question
list and, over it, a `Filing checklist` heading with one line that points there. Answer the list, and `make decide` owes no review: the
questions due before the work at `make decide`, the rest by the hand-in. One filed before S1104 may carry four numbered items there as
well: leave them. Code in the tree is refused: a measurement that lands code is reviewed, and answers its list too (delete the
heading and its line).

THE FILING CHECKLIST (489 T89, the GM 2026-12-18), for a measurement whose file has no Measurement list: this block, each item
answered. `make task-add` wrote items 1 to 3: correct any the work moved, and answer item 4; where it is missing, write it whole.

    ### T<n> Filing checklist (in place of the plan review)

    1. **Every figure the line names.** <each figure and part the task's line asks for, and where the work gives it>
    2. **The population and the share sampled.** <how many there are, how many were read and how they were chosen>
    3. **What it must run before.** <the tasks that wait for it, and what it waited for; or that nothing waits>
    4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

A `measurement` builder hands in once its record is written AND `make decide` takes its section (461 T75): its hand-in asks the
section as a fix's does, and is refused while its work saves no measurement. Every other ask stands, and the
landing asks all three whatever the kind. WHY: the tick check's approach refusal refused a stub's Approach block, so from T08 to
T44 neither kind (a build half, a measurement) could hand in, whoever ran it. WHY a measurement writes its section (461 T75, its review
a checklist since 489 T89; chosen over the tick taking the record in its place, which would need the landing to
learn a task's kind after its tree is released and to waive two asks every other task owes): T44 put a measurement's section asks off at hand-in while the landing's tick still asked
them, so the lane's batch 462-2 stopped at 462 T278's tick (2026-11-28, its stub's Approach and its unreviewed blocks) and a
closing half was sent to write the section.

TIME IN A RECORD (the GM, 2026-12-23, RN-243): each figure of time says whether the work waits on it, it runs beside the work, or that was
not measured; rows go by what the work waits on, and the kinds are never added (`docs/process/measurement/part-1.md`, section 3).

WHERE THE RECORD GOES (503 T68): `measurements/<YYYY-MM-DD>/<name>/` of what it was made for - the process decision
(`docs/process/<IDENT>/`), else the feature, else `specs/open/standalone-tasks/` (`docs/process/measurement/part-3.md`, section 7).

A measurement's DECISION ENTRY (474 T31): each record it saves is named, by its path, in the `history.md` of the decision it was made for,
`docs/process/process-decisions.md` or `docs/process/audits/` in the same commit; a feature's as `F451/measurements/...` - the push's audit-register row refuses a record no entry names (474
T15, `audit_register/measured.rs`). The block says so in its STOP POINT, and a fix whose line measures first (the shared
`measurement` rule) in its SHAPE line. WHY: replayed over the 143 landings on main since 2026-11-25 that saved one, 95 would have
been refused; the block is where a builder learns it before the push does.
