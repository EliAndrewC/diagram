---
kind: adopted
title: the format review of a new-layout process ident - the process-format agent, its bundles, and the checked standards in check-process-idents
for: every new or changed process ident is held to the GM's format standards (docs/process/process-format.md) when it is written, the testable ones refused by the check and the rest read by an agent that did not write the ident, so the roll-out's 106 rewrites and later edits do not drift from the pilot he approved
measured: 2026-12-12
first-audit: the pilot's first pass and the roll-out's wave - per bundle the agent's tokens and minutes, its BROKEN findings by rule, and for each whether the session or builder acted on it (an edit, a rule named) or dismissed it; and the check's refusals by rule over the roll-out's rewrites
measurement: none yet; the checked rules are tested on fixtures (`make rust-test CRATE=rust/gate/crates/checks ONLY=checks::process_idents::tests::format`), the bundles on scratch trees (`ONLY=checks::process_idents::tests::review`); the pilot passes every checked rule (2026-12-11); the pilot's four runs (483 T31, 2026-12-12: 13, 16, 5 and 10 findings; of runs 2 to 4's 31, 27 on text an earlier run had read whole, 4 on text a fix wrote, none on a file new to its bundle), the stopping rule of docs/process/process-format.md set from them - docs/records/measurements/2026-12-12/483-t31/verdict-1.md, verdict-2.md, verdict-3.md, verdict-4.md, findings.tsv and summary.md
command: make process-format-owed; make process-format-bundle [IDENTS=<A,B>]; the passes' findings counted from the review ledger's process-format rows (make ledger-owed WRITE=)
falsifier: over its first 30 ident reviews, fewer than 1 in 10 with a BROKEN finding acted on (it finds nothing the author and the check missed), or more than half of its BROKEN findings dismissed on reading (it cries wolf); or a checked rule refusing a correct ident more than once in the roll-out (the pattern misreads); or the round arbiter ruling continue on more than half of the stopping rule's third-run asks over its first 10 (two fix rounds stop too soon)
threshold: 1 in 10 acted on, half dismissed, one misread a rule, half the first 10 third-run asks continued - all GUESSES; opus at medium effort a GUESS tier (record-format's), no other tried
cost: one opus agent at medium effort an ident, its bundle the standards file and the ident's files (runs named, not given); run on each ident a delta adds or changes, and once over every ident the roll-out rewrites; the checked rules add to check-process-idents' run in make quick
last-audited: never
cadence-days: 30
covers: .claude/agents/process-format.md
covers: standing orders of .claude/agents/process-format.md: the bundle alone read, once, whole; never the ident's author; each judged rule ruled HOLDS or BROKEN with AT, WORDS, WHY and FIX; a checked rule reported only where the check missed it; findings recorded as review ledger rows
---

483 T14 (spec US7 scenario 5, FR-027, SC-016; plan D13). The GM, 2026-12-11, `specs/483-process-ident-format/request.md`: "do we
have adversarial subagent reviews for all of these standards and sensibilities I've been laying out so that when we do our editing
pass or create new process decisions in the future, something will be checking whether we did things correctly?" Each standard is
written once in `docs/process/process-format.md`; a real-tree test holds its checked rules equal to those the check refuses.

Weighed and not taken: `record-format` in its place (it reads research pages for a casual reader, not a process ident against these
standards); the verdicts as a file under the ident's `measurements/results/` or in its `history.md` (a review done is no decision
weighed, US7 scenario 5's judged rule). The `check-wave` Workflow is not yet authorized for it: its WAVE JOBS list is the GM's.

500 T85 (the GM, 2026-12-22: no new conversion starts until a wrong one's cause is fixed): the bundle of a converted ident carries the
`decision.md` it replaced, and the agent rules each old rule KEPT, CHANGED or LOST (`old_rules_kept`). The agent had judged the new files
against themselves and their sources, never against the text they replaced, so 500 T58 passed with a rule narrowed. Weighed and not taken:
a program comparing the two texts (a rule reworded and a rule narrowed differ in meaning alone); the old text on a first run alone (a
fix round can change a rule too, and a later run must judge the fix of a CHANGED one against the old words).

511 T12 (the GM, 2026-12-22: no new conversion starts until this is in): two of the conversion trials of 2026-12-22 (502 T57, T58, T59)
had format reviews that ruled `old_rules_kept` HOLDS on a bundle with no old decision, since the paperwork tree ran a build of the
day before and the bundle was silent. A paperwork tree now runs the kept shared build (`scripts/gates/l7r-gate.sh`), a bundle says where
there was no old decision and is refused where git cannot tell, and the agent rules a bundle that says neither BROKEN. Weighed and not
taken: rebuilding the coordinator's tools for each close-out (minutes a run, for a build the machine already keeps).

500 T36 (2026-12-23): the bundle also gives the research sections, amendments, plan sections, briefs and reviewer notes a history entry
names, and the `history.md` a conversion replaced. Before it, true reasons were ruled unsourced and cut in three conversions (500 T50,
T60, T61). A brief the lane did not keep (its oldest is of 2026-12-16) is said to be not kept.
