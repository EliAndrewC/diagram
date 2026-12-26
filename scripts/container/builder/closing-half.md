# The closing half's own rules

Load this file when: your brief's marker says `KIND=closing-half`; read `common.md` beside it.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work -->
`closing-half` - reads the build half's handoff first
(`<git common dir>/l7r-handoffs/<feature>-<task>-build.md`, the path its STOP POINT names; an older `<task>-build.md` naming
the task is read where it is not written, 477 T171), then the plan section and its review, the owed tests beside them (`fix.md`, THE PLAN IS
REVIEWED WHILE YOU BUILD; at review-tier `builder`; past it, the `Decisions:` list of `common.md`'s REVIEW TIER in their place). It stops at the FIRST TIER's checks like every kind that changes source: its block told
it to run `make crate-checks` for real coverage until 451 T308 brought it into line. It hands itself in once its review is CLEAR
(`common-end.md`).

The build half's code is on `staging` already (S1717) and so in your tree: change what is there. Where `make builder-tree` said `it builds
on` a commit, that half was handed in before, off `staging`: its work stands uncommitted in your tree and goes in with yours.
