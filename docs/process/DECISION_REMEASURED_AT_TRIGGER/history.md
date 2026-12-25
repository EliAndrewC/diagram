## Every decision names its trigger (2026-12-07, 479 request.md, "The GM's request"; 479 FR-011, 479 D12, 479 T05)

- **Weighed**: how a tool can know that a decision is due to be measured again.
- **Taken**: `trigger_says_when_owed` and `owed_not_refused`. Time and tasks landed are the GM's; the figure crossing a line is the
  session's, and the event is the plan's, for a decision waiting on its first case.
- **Reopens**: a decision found out of date by hand whose trigger could have been one a tool reads.

## The count starts at the last measurement's commit (2026-12-07, 479 T40)

- **Weighed**: a landings trigger counted from a day, or from the commit the last measurement was taken at.
- **Rejected**: the day: `REVIEWER_CALIBRATION`, measured again on the day its count began, could be cleared only by moving that day to the
  next, and the landings of the rest of the day fell in neither count.
- **Taken**: `counted_from_last_measurement`, the day kept as the start where no commit can be read.
- **Reopens**: a decision measured again that still reads as owed though its last line names a commit held here.

## A landing is read from the box (2026-12-21, 490 T14)

- **Weighed**: landings counted by the subjects of the commits that tick tasks, or by the ticked boxes themselves.
- **Rejected**: the subjects: only one was read, and the lane had stopped writing it. On 2026-12-16 a range held 22 commits with it against
  207 with the newer one, and no landings trigger had come due.
- **Taken**: `landing_is_a_ticked_box`. Two decisions came due at once, one with 877 tasks landed and one with 455.
- **Reopens**: a task that landed and is not counted.

## One change's check reads no landings (2026-12-23, 511 T09)

- **Weighed**: whether the check of one filing also reads what the landings owe.
- **Rejected**: reading them there: two runs took 13.3 seconds of processor time for lines a filing never prints.
- **Taken**: `owed_not_refused` leaves them to `make quick` and `make process-owed`.
- **Reopens**: a due trigger that nobody saw because no run read it.

## An ident of its own (2026-12-25, 528 T77)

- **Weighed**: which decision owns these rules: `REVIEWER_CALIBRATION`, `MECHANISM_ARRIVES_WITH_AUDIT`, `DECISION_RECORDED_WHERE_MADE`, or
  an ident of its own.
- **Rejected**: `REVIEWER_CALIBRATION`: its `remeasured` is one decision's own trigger; these rules serve every decision.
- **Rejected**: `MECHANISM_ARRIVES_WITH_AUDIT`: it asks why a mechanism exists and dates its next audit by a cadence in the audit's entry,
  not by a decision's trigger.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it says when a decision is written down, not when it is measured again.
- **Taken**: this ident, the four rules together because each says when a decision is due; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-09-32Z/` - 188 live decisions, 184 of them with event triggers alone; two owed, for five triggers.
- **Reopens**: a rule on when a decision is measured again that this card does not hold.
