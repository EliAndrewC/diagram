# The fix builder's own rules

Load this file when: your brief's marker says `KIND=fix` (a batch gate's repair is briefed as a fix too); read `common.md` beside
it.

`fix` - red-first, then its own plan section and review (at review-tier `builder`; past it, the `Decisions:` list of
`common.md`'s REVIEW TIER in their place). It stops at the FIRST TIER's checks and hands itself in (`common.md`).

Before red-first, check develop first: a task already built there ends at `make builder-done T= F= ALREADY_BUILT="<commit or
evidence>"`, the tree unchanged (`common.md`, A TASK FOUND ALREADY BUILT; 468 T104).

The block's CHECKS line names the coverage-repair exception in a fix's block alone (a repair is briefed as a fix): with the
hand-in line, a build half's block with every option given ran past the 2,000-character cap (2,256 in the test, 2026-11-27).
A builder whose JOB is the coverage repair of a red batch gate runs `make crate-checks CRATE="<the crates its brief names>"` -
coverage is what it was sent to mend (`common.md`, TWO TIERS).

A CORRECTNESS-TIER REPAIR (staging -> develop; the REPAIR line names a `check-<n>` batch) mends small things beside its red in its
one commit as a fix-up does (468 T91, the GM 2026-12-03: "Should that also apply for the staging -> develop promotion too?"): a
lint, a format, a comment, a doc line or a small behavior fix the gate's output names in the repair's own files, with its test,
in one pass - filed (`make task-add`, its reason in the title) only where one pass cannot fix it.
