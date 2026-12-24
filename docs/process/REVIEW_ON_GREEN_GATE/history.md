## The gate and the review as a pair (2026-08-29, 151 US3)

- **Weighed**: the review dispatched from memory once the gate returned, or the two bound together, each refused without the other.
- **Rejected**: from memory: the review of one change sat 17 minutes on the critical path, and the step had been silently skipped before,
  on 2026-07-27, for three city maps.
- **Rejected**: an exemption for the unattended idle run, and a trigger that fires only where the ink moved (151 research R3 and FR-011):
  a one-sided case takes the override with its reason, where the audit reads it.
- **Taken**: one command that starts both, now `verify_prepares`, and the override, now `one_sided_escape`. The GM's words for it stand in
  151's spec alone; no `request.md` or `docs/gm-rulings.md` entry records them.
- **Reopens**: a change's review found waiting on nobody having dispatched it.

## A guard that lands on main's tree says so (2026-09-12, 231 FR-004 and FR-009)

- **Weighed**: where the session's tree cannot be found, refusing, judging the shell's tree silently, or judging it and saying so.
- **Rejected**: refusing: a guard that cannot find a tree must not refuse everything.
- **Rejected**: silently: a session standing in main's tree is given a verdict on work that is not its own.
- **Taken**: `fallback_told`, by the GM's word in 231's `request.md`, the amendment.
- **Reopens**: a session that acted on such a verdict in spite of the note.

## A verdict on a red gate counts for nothing (2026-09-13, 240 FR-004 and FR-007)

- **Weighed**: a review counted as done at its dispatch, or at a verdict written while its gate is not red.
- **Rejected**: at its dispatch: a review that returned NOT-REVIEWABLE, or never returned, closed the pair.
- **Taken**: `reviewer_rereads` and `red_voids`, and a review of fixes held to a green gate while a first review could still overlap it.
- **Reopens**: a verdict acted on whose gate was red when it was written.

## A green gate, not a running one (2026-10-01, 294 US6, plan E1 and D4)

- **Weighed**: a first review overlapping the running gate, as 151 had it, or every review waiting for green.
- **Rejected**: the overlap, though it kept the review's time off the critical path: about 36 of the runs counted in 294's research ended
  NOT-REVIEWABLE.
- **Taken**: `green_first`, for all five checks and not `settlement-review` alone.
- **Reopens**: reviews that wait on a green gate become the longest part of a landing.

## The gate runs as typed (2026-10-12, 383 FR-003, plan D5)

- **Weighed**: the gate rewritten into `make verify` and a turn held on a green gate with a review owed, or neither.
- **Rejected**: both holds: they compare the change with main at every gate and every turn, long before it lands, as the GM asked about in
  383's `request.md`.
- **Taken**: `gate_as_typed`; `make verify` keeps the snapshot, `verify_prepares`.
- **Reopens**: a landing refused for a review that nothing had named before.

## A red gate is not escaped by `PAIR_OK` (2026-11-22, the round arbiter's tooling fix in 449)

- **Weighed**: `PAIR_OK` passing any gate that is not green, or none that reads red.
- **Rejected**: any: two reviews of county-magistracy-example, 687 s and 558 s, were discarded so.
- **Taken**: `red_refused`, with `GATE_RED_OK` for a read with no verdict wanted. The ruling is in 449's `arbiter.jsonl`, on
  `round:building-review|building-review--county-magistracy-example@3`.
- **Reopens**: `GATE_RED_OK` used for a review whose verdict was then wanted.

## A snapshot has its own gate (2026-11-22, 451 T164)

- **Weighed**: the gate and the snapshot in the shared working tree, or in a tree of their own at a commit of the bundle's files.
- **Rejected**: the shared tree: `why.md` has the incident; another bundle's reviews had waited hours on an engine someone else's edit
  made stale.
- **Rejected**: one build directory shared with the landing's tree: it served one tree the other's binaries.
- **Taken**: `snapshot_judged` and `verify_prepares`. The setup took 3 to 6 s once warm, and the review tree's build 9.3 GB of disk.
- **Reopens**: a snapshotted unit's gate or verdict moved by an edit outside its bundle.

## A probe that did not run is named (2026-12-01, 474 T02)

- **Weighed**: a failed look for a live gate read as red, or as a state of its own.
- **Rejected**: red: it was silent, and hid a dead probe in the guard's suite for a day.
- **Taken**: `state_named`.
- **Reopens**: a fifth state, or `probe-failed` met with a guard binary built.

## An unbuilt gate is not waited for (2026-12-17, 489 T01)

- **Weighed**: the hook compiling the gate it asks, refusing, or skipping the question.
- **Rejected**: compiling: a hook on an agent's dispatch in a fresh container ran from 18:27:57Z to 18:33:50Z and was cancelled.
- **Taken**: `unbuilt_passes`, by the GM's word in 489 T01's line.
- **Reopens**: a review that ran on a red gate because the tool was not built.

## Which part of the shared guard-table row is this decision's (2026-12-24, 524 T51)

- **Weighed**: keeping the whole row 481 T07 and T16 copied here, or its own rules alone.
- **Rejected**: the whole row. The occasions are `REVIEW_OWED_ON_OCCASION`'s, one unit to an agent `REVIEW_ONE_UNIT_PER_DISPATCH`'s, the
  glyph hour `GLYPH_CHECK_HOURLY`'s, the hourly checkpoint `SESSION_STEPS_BACK_HOURLY`'s, the cap of two rounds
  `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, a hamlet's units set aside `PORT_DEFERRED_REVIEWS_RECORDED`'s, deciding first
  `CHECKS_DECIDE_THEN_FREEZE`'s.
- **Taken**: the card's rules. `PAIR_OK` still owes a reason; the code that lets it pass without one is 523 T21's to mend.
- **Taken**: the faults met here are filed: 524 T82, the guard's kept engine key that no edit renews; 524 T83, the two texts that still
  say neither runs alone; 524 T85, the review prerequisites under `REVIEW_PREREQ_OK`, which no decision's card names.
- **Reopens**: a rule of the old row that no decision's card holds.
- **Measurements**: the first run.
  - `measurements/results/2026-12-24T16-50-16Z/`: in the log's 30 days one dispatch was refused for want of a green gate and one for a red
    one; one went out under `PAIR_OK`, with `GATE_RED_OK`; and no unit's last verdict stands beside a gate that was not green.

## The review prerequisites are this decision's (2026-12-24, 524 T85)

- **Weighed**: which decision holds the refusals 240 FR-003, FR-005 and FR-006 built: this one, `MAP_CACHE_SERVES_NO_STALE_MAP`,
  `REVIEWED_TREE_FROZEN`, `REVIEW_OWED_ON_OCCASION`, `CHECKS_DECIDE_THEN_FREEZE`, `SPEC_LINTED_BEFORE_REVIEW`, or an ident of their own.
- **Rejected**: `MAP_CACHE_SERVES_NO_STALE_MAP`: it decides when a map is drawn again, and holds whether or not anyone reviews it.
- **Rejected**: `REVIEWED_TREE_FROZEN`: it holds edits back while a review runs; nothing in it is asked before one starts.
- **Rejected**: `REVIEW_OWED_ON_OCCASION`: it decides which reviews are owed and what the push refuses, not whether one may start.
- **Rejected**: `CHECKS_DECIDE_THEN_FREEZE`: it waits for a task's decisions, which a verified map and record do not settle.
- **Rejected**: `SPEC_LINTED_BEFORE_REVIEW`: it shares the pattern that finds a figure, but its subject is a spec's text.
- **Rejected**: an ident of their own: one that fits is taken first (`CONCERN_FITS_EXISTING_IDENT`).
- **Taken**: `findings_answered`, `map_current`, `figures_recorded` and `prereq_escape` here. Both questions of the placement checklist
  are answered yes: it is the same rule, no review spent on content a check of seconds would have refused, and 240 weighed the green
  gate (its FR-004) as one of the four. The summary is widened to hold them.
- **Reopens**: a prerequisite whose reason is not the review it would waste.
