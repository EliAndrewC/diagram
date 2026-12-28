# The rules of a builder that mends a repair

Load this file when: your brief holds a `REPAIR` line and its `Read first` line names this file; it stands beside `fix.md`. A red batch's one
fix-up reads `fixup.md` in its place.

A builder whose JOB is the coverage repair of a red batch gate runs `make crate-checks CRATE="<the crates its brief names>"` -
coverage is what it was sent to mend. Its hand-in confirms that green of the
crates (516 T01) and wants `make builder-checks` with no `CRATE=` once beside it.

A REPAIR OF A TICKED TASK (an integrate repair whose task's section is archived; 477 T342) writes its OWN section in the open plan,
headed `### T<n> repair r<m> (<why>)`, never an item in the archived one: `make decide` and `make plan-delta` read the open plan
alone, and the plan-round cap counts that heading's rounds from its own first, not the task's settled ones.

A CORRECTNESS-TIER REPAIR (staging -> develop; the REPAIR line names a `check-<n>` batch) mends small things beside its red in its
one commit as a fix-up does (468 T91, the GM 2026-12-03: "Should that also apply for the staging -> develop promotion too?"): a
lint, a format, a comment, a doc line or a small behavior fix the gate's output names in the repair's own files, with its test,
in one pass - filed (`make task-add`, its reason in the title) only where one pass cannot fix it.
