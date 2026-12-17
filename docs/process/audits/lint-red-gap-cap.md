---
kind: adopted
title: the task-time lint-red gap cap
for: a lint red that is never followed by a lint run for an hour is not booked as fixing time
measured: unmeasured
first-audit: over the next month's task-time reports, the lint-reds table's count of reds whose next lint line came past CAP_S against its red lint lines, and, by T585's method (every clone's lint Phase lines, each red to its crate's next lint line in its tree), the seconds those over-cap gaps held against the seconds the table books
measurement: none yet; set as a GUESS knob by 462 T585 (2026-11-29) from one measurement - 92 gaps from a lint red to its crate's next lint run, median 234 s, 9 of them over an hour holding 104,857 of the 126,843 seconds in all
command: make task-time SINCE=last, its "The lint reds, by clippy lint" table's red lint lines, the count whose next came past CAP_S, and the seconds booked; the over-cap gaps' seconds by T585's method over every clone's lint Phase lines in the window (the table zeroes them)
falsifier: a gap under the cap that was idle time rather than fixing (booked time inflated), or a gap over the cap that was real fixing (time dropped), seen in a task's own log
threshold: one gap of either kind in ten audited, or the over-cap gaps' seconds (by T585's method) falling below half of those seconds plus the seconds the table books (GUESS)
cost: make task-time prints the reds, the over-cap count and the seconds booked; the over-cap gaps' seconds are a hand pass over the clones' lint Phase lines (T585's method); no dispatch
last-audited: never
cadence-days: 30
covers: CAP_S
---
A lint red whose crate's next lint run comes more than `CAP_S` seconds later (3600; `rust/gate/crates/measure_time/src/measure/task_time/lints.rs`)
books nothing. T585's measurement: 92 gaps, median 234 s, and the 9 over an hour held 104,857 of the 126,843 seconds, so the long
tail is idle trees (a session stopped, then resumed), not fixing time, and counting it would swamp the real fixing minutes. Weighed:
no cap (the idle tail dominates the total); a cap near the median (cuts real fixes that took a few rounds). The hour sits in the
empty band between the two groups, so the figure is a knob, not a target to defend. Filed as 462 T612 after the audit-register
check refused batch lane-16's attempt 2.
