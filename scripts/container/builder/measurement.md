# The measurement builder's own rules

Load this file when: your brief's marker says `KIND=measurement`; read `common.md` beside it.

<!-- PROCESS: TASK_TICK_BRANCH.hand_in_accounts_for_tasks -->
`measurement` - changes no source, writes the record, files the levers it priced, then its own plan section (the record's figures
its Approach) with its filing checklist, and its report is the next builder's brief; its hand-in's MSG accounts for every task of `T=` on a
`Completes: T<n>` or `Leaves open: T<n> -> T<m>` line, T<m> its rest filed open by `make task-add` (464 T69,
`land/hand_in/completes.rs`: the landing ticks every task of a done line, and on 2026-11-29 461 T83 and T148 were ticked by
measurements that completed neither). (Past review-tier `builder`, the `Decisions:` list of `common.md`'s REVIEW TIER takes the
plan section's and checklist's place, as the block's STOP POINT says.)

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged -->
THE FILING CHECKLIST, in place of the plan review (489 T89, the GM 2026-12-18): the section carries this block, each item answered, and
`make decide` then owes no review. `make task-add` wrote items 1 to 3 as the task was filed: correct any the work moved, and answer
item 4; a task filed before carries none, so write the block whole. `make decide` refuses an item unanswered, and any code in the tree: a measurement that lands code is reviewed.

    ### T<n> Filing checklist (in place of the plan review)

    1. **Every figure the line names.** <each figure and part the task's line asks for, and where the work gives it>
    2. **The population and the share sampled.** <how many there are, how many were read and how they were chosen>
    3. **What it must run before.** <the tasks that wait for it, and what it waited for; or that nothing waits>
    4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

A `measurement` builder hands in once its record is written AND `make decide` takes its section (461 T75): its hand-in asks the
section as a fix's does, and is refused while its work holds nothing under `docs/records/measurements/`. Every other ask stands, and the
landing asks all three whatever the kind. WHY: the tick check's approach refusal refused a stub's Approach block, so from T08 to
T44 neither kind (a build half, a measurement) could hand in, whoever ran it. WHY a measurement writes its section (461 T75, its review
a checklist since 489 T89; chosen over the tick taking the record in its place, which would need the landing to
learn a task's kind after its tree is released and to waive two asks every other task owes): T44 put a measurement's section asks off at hand-in while the landing's tick still asked
them, so the lane's batch 462-2 stopped at 462 T278's tick (2026-11-28, its stub's Approach and its unreviewed blocks) and a
closing half was sent to write the section.

TIME IN A RECORD (the GM, 2026-12-23, RN-243): each figure of time says whether the work waits on it, it runs beside the work, or that was
not measured; rows go by what the work waits on, and the kinds are never added (`docs/process/measurement/part-1.md`, section 3).

A measurement's DECISION ENTRY (474 T31): each record it saves under `docs/records/measurements/` is named, by its path, in an entry of
`docs/process/process-decisions.md` or `docs/process/audits/` in the same commit - the push's audit-register row refuses a record no entry names (474
T15, `audit_register/measured.rs`). The block says so in its STOP POINT, and a fix whose line measures first (the shared
`measurement` rule) in its SHAPE line. WHY: replayed over the 143 landings on main since 2026-11-25 that saved one, 95 would have
been refused; the block is where a builder learns it before the push does.
