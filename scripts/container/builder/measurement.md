# The measurement builder's own rules

Load this file when: your brief's marker says `KIND=measurement`; read `common.md` beside it.

`measurement` - changes no source, writes the record, files the levers it priced, then its own plan section (the record's figures
its Approach) and review, and its report is the next builder's brief; its hand-in's MSG accounts for every task of `T=` on a
`Completes: T<n>` or `Leaves open: T<n> -> T<m>` line, T<m> its rest filed open by `make task-add` (464 T69,
`land/hand_in/completes.rs`: the landing ticks every task of a done line, and on 2026-11-29 461 T83 and T148 were ticked by
measurements that completed neither). (Past review-tier `builder`, the `Decisions:` list of `common.md`'s REVIEW TIER takes the
plan section's and review's place, as the block's STOP POINT says.)

A `measurement` builder hands in once its record is written AND its plan section's review is CLEAR (461 T75): its hand-in asks the
section as a fix's does, and is refused while its work holds nothing under `docs/records/measurements/`. Every other ask stands, and the
landing asks all three whatever the kind. WHY: the tick check's approach refusal refused a stub's Approach block, so from T08 to
T44 neither kind (a build half, a measurement) could hand in, whoever ran it. WHY a measurement writes its section (461 T75, chosen
over the tick taking the record in its place, which would need the landing to learn a task's kind after its tree is released and
to waive two asks every other task owes): T44 put a measurement's section asks off at hand-in while the landing's tick still asked
them, so the lane's batch 462-2 stopped at 462 T278's tick (2026-11-28, its stub's Approach and its unreviewed blocks) and a
closing half was sent to write the section. The cost to the builder is one section and one plan review: over the review ledger's
2,017 plan-review rows (read 2026-11-27) a pass's median is 123 s and its 90th percentile 266 s, in the reviewer's context, not
the builder's; 461 T10's measurement builder took one round, 72 s, CLEAR.

A measurement's DECISION ENTRY (474 T31): each record it saves under `docs/records/measurements/` is named, by its path, in an entry of
`docs/process/process-decisions.md` or `docs/process/audits/` in the same commit - the push's audit-register row refuses a record no entry names (474
T15, `audit_register/measured.rs`). The block says so in its STOP POINT, and a fix whose line measures first (the shared
`measurement` rule) in its SHAPE line. WHY: replayed over the 143 landings on main since 2026-11-25 that saved one, 95 would have
been refused; the block is where a builder learns it before the push does.
