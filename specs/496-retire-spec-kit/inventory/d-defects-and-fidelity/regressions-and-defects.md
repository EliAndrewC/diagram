# Principles XIII, "No Known Regressions", and XIV, "Fix Defects Where You Find Them": the rows

Load this file when: you need the ruling on a rule of either principle. How a rule was ruled, and the clauses holding none:
[the unit's head file](../d-defects-and-fidelity.md). In the tables:

- **part-2** is `docs/process/spec-kit-and-reviews/part-2.md`, its section "Regressions and defects: the full rule".
- **part-4** is `docs/process/efficiency-tooling/part-4.md`, its bullet "No port or change is held to its bytes".

## Principle XIII

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XIII-01 | 1863 | work is not done while a known regression exists (GM 2026-08-17) | wanted | Home: part-2, which has the bar on merging and not this half in words. The GM's words stand in `docs/gm-rulings/part-3.md`. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS". |
| XIII-02a | 1864 | nothing lands that turned a check of the gate red | enforced | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen" |
| XIII-02b | 1864, 1869-1872 | nothing lands that made any other thing worse: a cohort seed, a measured rate, a pool artifact the gate does not read | wanted | Home: part-2; stands there. `scripts/gates/cohort-gate.sh` refuses a regressed seed, but at the port switch's `rust-only`, where it stands, the script says "no landing cohort owed" and passes. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-03 | 1869-1874 | a regression is measured against a baseline taken on unmodified code in a detached worktree, never remembered and never by a stash | wanted | Home: part-2; stands there. No check found. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-04 | 1876-1885, 1898-1901 | an output that differs is no regression while everything works, and no session, reviewer or arbiter holds work to its bytes (GM 2026-11-18) | wanted | Home: part-2; stands there, and in part-4. The contracts of `spec-fidelity`, `spec-fidelity-verify`, `round-arbiter` and `escalation-check` carry it, but nothing refuses a verdict that breaks it. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-05a | 1885-1889 | a drawn output passes its checks | enforced | `PUSH_NEEDS_GREEN_GATE`, for what the gate draws: `make seeds`, which "refuses while any fails", and the Mode A sweep (`rust/mode_a/src/pool_sweep.rs`) |
| XIII-05b | 1885-1889 | and holds its research claims | enforced | `RESEARCH_CLAIMS_CHECKED`: the index "refuses the push on a claim owed a check or a finding the delta introduced". The claims switch stands at `report` (2026-12-18), where claims are reported and do not refuse |
| XIII-06 | 1889-1891 | a ported check still does its job: its red fixtures fail, the sheets it passed pass | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-07 | 1891-1895 | a check's verdict that changes because a bug was fixed is expected, its expected result changed and named | wanted | Home: part-2, which has it of a check fixed on purpose and lacks the naming, and an engine fix that changes a map. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS". |
| XIII-08 | 1895-1898 | each step's known defects are fixed, in every copy that still lives, before the next step's port (GM 2026-11-18) | wanted | Home: part-2, which lacks it. His words stand in `docs/gm-rulings/part-1.md` and the four contracts of XIII-04. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS". |
| XIII-09 | 1901-1902 | a byte comparison shows what moved, never a bar | wanted | Home: `docs/process/diff-run.md`; stands there ("A difference is a signal, not a bar"). T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-10 | 1902-1906 | still exact: the same code and seed give the same output, a hash names its content, a quotation is verbatim | wanted | Home: part-4; stands there whole. Part-2 leaves out the quotation. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-11 | 1908-1921 | each failure a baseline worktree reports is checked against the session's own tree before it is called pre-existing | wanted | Home: part-2; stands there, with the reverse case (a test that passes only in the worktree). T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-12 | 1923-1930 | a pre-existing failure does not block a landing | wanted | Home: part-2; stands there. True of the rule, not of the gate, which is red on any failing check whoever caused it. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-13 | 1932-1941 | no excuse: it is small, only a seed or a fixture, written down, or outweighed by what the change fixes | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-14 | 1942-1947 | nor that the failures "rotated": a seed that passed and now fails is a regression, and where a re-roll ends that comparison the pass rate may not drop and each new failure is diagnosed | wanted | Home: part-2; stands there, and in `docs/guidance/engine/pool.md`. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-15 | 1949-1955 | fixing it is the expected exit; a session that has found a way takes it, and offers no menu (GM 2026-08-23) | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-16 | 1956-1960 | a revert needs a written investigation showing a fix impossible | wanted | Home: part-2; stands there, without what it must hold: what was measured, what was tried, why each failed, why the rest are exhausted. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "FIXING IT IS THE EXIT". |
| XIII-17a | 1961-1963 | a waiver is the round arbiter's to grant, never the session's (GM 2026-10-10) | enforced | `ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first`: "any other process stop - a cap, a waiver, a stuck choice of route - is `make arbiter-ask SUBJECT= WHY=` before the GM; no guard enforces it". Held by the decision alone |
| XIII-17b | 1963-1964 | it is asked for only after a fix has been attempted | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIII-18 | 1966-1969, 1972-1974 | a session that cannot fix one says so, its work committed in its own tree, unfiled and unpushed, the investigation attached | wanted | Home: part-2; stands there, but for the investigation. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS". |
| XIII-19 | 1971 | the plan's Constitution Check records the principle | dropped | as GV-06: the check goes with the constitution. T08, 2026-12-19: stays dropped, on this ground. |
| XIII-20 | 1974-1976 | a cohort's before and after numbers go in the commit message or the feature's notes | wanted | Home: `docs/guidance/engine/pool.md`, beside "MEASURE THE COHORT'S BASELINE FIRST", which lacks it. T11, 2026-12-19: stands in `docs/guidance/engine/pool.md`, "MEASURE THE COHORT'S BASELINE FIRST". |

## Principle XIV

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XIV-01 | 1992-1995, 2028-2033 | a defect found in the course of any work is fixed in that work, with the same verification, though it predates it or has nothing to do with it (GM 2026-08-17) | wanted | Home: part-2; stands there. Not what is done everywhere: see "For T08" in the head file. T08, 2026-12-19: moves narrowed to the practice since the GM's question of 2026-12-05: a defect in the code being worked on is fixed there with its test; one that needs other files or another review round, or that is an edge case, is filed as a task in the same turn, and none is left unsaid. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "FIX DEFECTS WHERE YOU FIND THEM", narrowed as T08 ruled. |
| XIV-02 | 1997-2003 | a defect is a wrong outcome, not a difference from what was expected, from the Python or from a convention's wording, nor a gap no reader would see (GM 2026-11-19) | wanted | Home: part-2; stands there. A part is held: `rust/gate/crates/core/src/record/effect.rs` has a check's outside note filed only where it names such an outcome. T11, 2026-12-19: stands in the home named, unchanged. |
| XIV-03 | 2003-2006 | a research claim the code does not literally match, the behavior being fine, is mended by restating the claim, never the code | wanted | Home: part-2; stands there. `make claims-checked` refuses a DRIFTED note that names neither `fix: claim` nor `fix: code` (`rust/gate/crates/claims/src/claims/triage.rs`); which of the two is right is left to judgment. T11, 2026-12-19: stands in the home named, unchanged. |
| XIV-04 | 2006-2007 | before any fix, ask what a reader of the map would see differently | wanted | Home: `docs/process/approach-checklist.md`, item 12; stands there. `TASK_APPROACH_ANSWERED` asks the item only of a plan that opts in, and the item passes a section that leaves it out. T11, 2026-12-19: stands in the home named, unchanged. |
| XIV-05 | 2010-2011, 2015-2016 | the one exception is a fix that would change the architecture; "this would take a while" is not it | wanted | Home: part-2; stands there, without the last words. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "FIX DEFECTS WHERE YOU FIND THEM". |
| XIV-06a | 2011-2015 | a defect so deferred carries its measurement, its mechanism and a sketch of the fix | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIV-06b | 2011-2013 | a defect a plan section leaves says why, and the open task it is filed as | enforced | `PLAN_LINTED_BEFORE_REVIEW`, its deferral form: refused is an item that defers a defect "without why it is not fixed here, the task it is filed as and the open task it lands before" |
| XIV-07 | 2035-2041 | a finding outside the delta, from a reviewer, a diagnostic or a number that proved wrong, is still the session's to fix | wanted | Home: `docs/process/reviews/part-2.md`, "A finding OUTSIDE the delta is still yours to fix"; stands there, and in part-2. T11, 2026-12-19: stands in `docs/process/reviews/part-2.md`, narrowed with XIV-01: fixed, or filed in the same turn. |
| XIV-08 | 2041-2042 | a comment describing code that no longer exists is corrected as words | wanted | Home: part-2; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XIV-09 | 1989-1990 | bugs are fixed before new code is written (GM 2026-08-17) | wanted | Home: part-2, "FIX DEFECTS WHERE YOU FIND THEM - bugs before new code"; stands there in the heading alone. His words are XIV-01's. XIII-08 is its case for a port. Added by T07. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "FIX DEFECTS WHERE YOU FIND THEM". |

## The words these rows quote

All of the GM's words in these two principles stand in another file, so none is lost with the constitution (searched 2026-12-18):

| row | his words open | they stand in |
|---|---|---|
| XIII-01, XIII-02 | "never count our work as being done when there are known regressions" (2026-08-17) | `docs/gm-rulings/part-3.md` |
| XIII-04 | "And whyyyyy did the arbitur rule that things must match exactly" and "remove any references to things needing to be bitwise identical" (2026-11-18) | `docs/gm-rulings/part-1.md` |
| XIII-05, XIII-06 | "When you say "the audit checks pass/fail must match exactly"" (2026-11-18) | `docs/gm-rulings/part-1.md` |
| XIII-08 | "we should fix all known bugs in each step before moving on to porting the next step" (2026-11-18) | `docs/gm-rulings/part-1.md` |
| XIII-17 | "things should go to the arbiter at the point where they were previously coming to me" (2026-10-10) | `.claude/agents/round-arbiter.md`, `specs/379-arbiter-fix-made-not-lost/request.md` |
| XIV-01 | "anytime we are working on the diagram skill and you in the course of implementing a feature come across some new defect" (2026-08-17) | `docs/gm-rulings/part-3.md` |
| XIV-02 | "don't spent a lot of time 'fixing' things which are not actually wrong" (2026-11-19) | `docs/gm-rulings/part-1.md` |
