# The build half's own rules

Load this file when: your brief's marker says `KIND=build-half`; read `common.md` beside it.

A NEW MECHANISM (a command, a guard, a background step that is measured before and after) is TWO builders from the start: the
first (`KIND=build-half`, you) measures, builds and tests and writes a handoff; the second (`KIND=closing-half`) writes the plan
section, takes the review and reports.

`build-half` - builds and tests a new mechanism and ends at a handoff file
(`<git common dir>/karo-handoffs/<feature>-<task>-build.md`, the directory `scripts/gates/karo-gate.sh layout common` prints, 463
T069; keyed by feature since 477 T171) by about 200k. It stops at the FIRST TIER's checks
(`common.md`).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.build_half_later -->
YOUR CODE GOES ONTO `staging` AT YOUR HAND-IN and is promoted like any other (S1717); the task stays open for its closing half. So hand in
only what works without that half. Where it would break something alone, do not hand it in: STATE says `nothing of it is on staging`, with
what brings it there, and FOR THE SESSION names that act.

A `build-half` builder hands in once its handoff is written (461 T44): it writes no plan section.

YOUR CLOSING HALF IS THE RANKING'S TO OFFER (527 T09): once you hand in, the lane's runner briefs it, so FOR THE
SESSION owes nothing for it. Where you built the whole task and nothing is left to close, say so at your ONE hand-in, which frees the
tree: write the plan section, take its review, and put `Completes: T<n>` in MSG's body.
