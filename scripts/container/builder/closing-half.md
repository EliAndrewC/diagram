# The closing half's own rules

Load this file when: your brief's marker says `KIND=closing-half`; read `common.md` beside it.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work -->
`closing-half` - reads the build half's handoff first
(`<git common dir>/l7r-handoffs/<feature>-<task>-build.md`, the path its STOP POINT names; an older `<task>-build.md` naming
the task is read where it is not written, 477 T171), then the plan section and its review, the owed tests beside them (`fix.md`, THE PLAN IS
REVIEWED WHILE YOU BUILD; at review-tier `builder`; past it, the `Decisions:` list of `common.md`'s REVIEW TIER in their place). It stops at the FIRST TIER's checks like every kind that changes source: its block told
it to run `make crate-checks` for real coverage until 451 T308 brought it into line. It hands itself in once its review is CLEAR
(`common-end.md`).

Its tree needs no carry of the build half's commit first (461 T09, plan D14; 451 T398 made it wait): its handout applies the
task's done commit onto the clone's HEAD uncommitted (the no-commit carry, `make builder-tree` saying `it builds on`), and its
`make builder-done` supersedes that ref - one ref, one commit of both halves.
