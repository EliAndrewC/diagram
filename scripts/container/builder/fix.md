# The fix builder's own rules

Load this file when: your brief's marker says `KIND=fix` (a batch gate's repair is briefed as a fix too); read `common.md` beside
it.

`fix` - red-first, then its own plan section and review (at review-tier `builder`; past it, the `Decisions:` list of
`common.md`'s REVIEW TIER in their place). It stops at the FIRST TIER's checks and hands itself in (`common.md`).

The block's CHECKS line names the coverage-repair exception in a fix's block alone (a repair is briefed as a fix): with the
hand-in line, a build half's block with every option given ran past the 2,000-character cap (2,256 in the test, 2026-11-27).
A builder whose JOB is the coverage repair of a red batch gate runs `make crate-checks CRATE="<the crates its brief names>"` -
coverage is what it was sent to mend (`common.md`, TWO TIERS).
