---
kind: adopted
title: an ended builder's reversal rows swept at any builder's hand-in
for: a builder that ends without its own make builder-done (a context-cap handoff, a killed run) leaves no reversal row in arbiter-owed.json for good - any builder's hand-in sweeps the rows whose author shows no life for ENDED_S (6 h, a GUESS knob), so no hand edit of the owed file is needed again (477 T312)
measured: 2026-12-09
measurement: 477 T286 removed 43 such rows by hand, their authors' transcripts 21 to 396 h idle (observed 2026-12-09, T286's plan section); 0 reversal rows stood when T312 was built (jq over the common directory's arbiter-owed.json, 2026-12-09T22:15Z); the sweep runs once a hand-in, one transcript lookup a row older than ENDED_S
command: make rust-test CRATE=rust/guard/shared/queue ONLY="guards::event_log_hooks::tests::ended"
falsifier: a live builder whose own reversal row was swept while it still worked (its transcript quiet for over 6 h), so a dispatch the tripwire should have held went through
threshold: one such sweep of a live builder's row (it reopens the knob)
cost: each builder's make builder-done PostToolUse event-log hook call (milliseconds, in make task-time's hook rows)
last-audited: never
cadence-days: 30
covers: ENDED_S
---

477 T312 (`rust/guard/shared/check_rounds/src/checks/arbiter/ended.rs` `sweep_ended`, called by the event-log hook beside 477 T278's
`sweep_own`): a builder's reversal row holds only its own dispatches (`holds_who`), so once its author has ended the row holds no
one, and only T278's sweep at that builder's own hand-in removed it. A row is swept once neither its own time nor its author's
newest transcript was written within ENDED_S; with no `HOME` or no projects directory to look in, nothing is swept. The knob errs
long: too short loosens a live builder's own hold, too long only leaves a row that holds no one a few hours more.
