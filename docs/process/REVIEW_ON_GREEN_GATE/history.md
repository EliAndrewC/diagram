## The gate and the review as a pair (2026-08-29, 151 US3)

- **Weighed**: the review dispatched from memory once the gate returned, or the two bound together, each refused without the other.
- **Rejected**: from memory: the review of one change sat 17 minutes on the critical path, and the step had been silently skipped before,
  on 2026-07-27, for three city maps.
- **Rejected**: an exemption for the unattended idle run, and a trigger that fires only where the ink moved (151 research R3 and FR-011):
  a one-sided case takes the override with its reason, where the audit reads it.
- **Taken**: one command that starts both, now `verify_prepares`, and the override, now `one_sided_escape`. The GM's words for it stand in
  151's spec alone; no `request.md` or dated rulings file records them.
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

## A round is not spent on unverified work (2026-09-13, 240 FR-003 to FR-006, T04)

- **Weighed**: a dispatch held on the figures its prompt quotes, or on the findings on record.
- **Rejected**: the figures alone: a rule on what the prompt says is passed by leaving the words out (240's Review history, round 1).
- **Weighed**: `PAIR_OK` passing the prerequisites too, or an escape of their own.
- **Rejected**: `PAIR_OK`: it answers another question, whether a gate stands beside the review, and one escape must not buy the
  other's bypass (commit 21941eb675).
- **Weighed**: the prerequisites asked of every owed map whatever the prompt named, as 240's first form had it, or of the units it
  names. No source gives a reason for the first form.
- **Rejected**: every owed map whatever the prompt named: 294 T05 (2026-10-01, commit 4ee534ae53) narrowed it to the units the prompt
  names, and kept every owed one for a prompt that names none. Why it was narrowed is unexplained: no source records a reason.
- **Taken**: `findings_answered`, `map_current` and `figures_recorded`, with `prereq_escape`.
- **Reopens**: `REVIEW_PREREQ_OK` used for a review whose findings, map or figures were then found unverified.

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
- **Rejected**: the shared tree: with several builders in it, one bundle's gate went red or reported a moved tree four times on other
  builders' half-done edits, and seven of its ten finished verdicts were voided; another bundle's reviews had waited hours on an engine
  someone else's edit made stale.
- **Taken**: `snapshot_judged` and `verify_prepares`.
- **Taken**: a snapshotted unit asked only that its snapshot is whole, and nothing of the session's own tree (commit 2bab1def0e); the
  reason is in `why.md` under `map_current`.
- **Weighed**: one review tree, reset at each run, or trees that pile up.
- **Rejected**: trees that pile up: a worktree and its cache are reused or removed, 451 T158's cleanup rule (451 T164's plan
  section).
- **Taken**: one review tree with a build directory of its own, and the refusal of a second `make verify` while the first is in use,
  `verify_prepares` (`scripts/gates/review-tree.sh`, commit 2bab1def0e). The same commit made the escape, `REVIEW_TREE_OK`; no
  source records a reason for it.
- **Reopens**: a snapshotted unit's gate or verdict moved by an edit outside its bundle.

## A change-scoped verdict on a red gate does not carry (2026-11-23, 451 T199, commit 22eb592bad)

- **Weighed**: what a clean change-scoped round needs before it carries the sheet's verdict to the sheet as edited. The commit brought in
  the round and this condition together.
- **Taken**: PASS, every finding minor, and a gate that is not red; anything else owes the full round. On a red gate the verdict is
  recorded as given, the exception `red_voids` states. Neither the commit nor 451 T199's plan section gives a reason for the
  gate condition or for keeping the verdict as given, or says that voiding it was weighed.
- **Reopens**: a change-scoped verdict given on a red gate is read as one that stands.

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
- **Rejected**: the whole row. The occasions are `REVIEW_OWED_ON_OCCASION`'s, and so is the verdict a changed unit lands on
  (`ships_on_verdict`, which since 451 T176 asks a verdict on the sheet as it stands and not at the engine's key alone), one unit to
  an agent `REVIEW_ONE_UNIT_PER_DISPATCH`'s, the glyph hour `GLYPH_CHECK_HOURLY`'s, the hourly checkpoint
  `SESSION_STEPS_BACK_HOURLY`'s, the cap of two rounds `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, a hamlet's units set aside
  `PORT_DEFERRED_REVIEWS_RECORDED`'s, deciding first `CHECKS_DECIDE_THEN_FREEZE`'s.
- **Taken**: the card's rules. `PAIR_OK` still owes a reason.
- **Taken**: the faults met here are filed: 524 T82, the guard's kept engine key that no edit renews; 524 T85, the
  review prerequisites under `REVIEW_PREREQ_OK`, which no decision's card named (placed below).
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

## Where the code and the text disagreed at the close-out (524 T51, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for the faults process-drift found, which `why.md` describes
  under `gate_as_typed` (524 T83) and `one_sided_escape` (526 T16).
- **Taken**: the text stands, decided before the conversion ("the gate itself runs as typed, holding no turn's end (since feature 383)"; "Escape a dispatch's `PAIR_OK` with a reason, logged to `.git/l7r-records/bypass-log/`"), and the code is to follow, filed as 524 T83 and 526 T16. The `PAIR_OK` fault is filed twice and not divided: 523 T21, filed first, holds it whole, among six escapes that miss the shared floor or log no reason, and 526 T16 holds it alone. Whichever is built first ends it for both.
- **Rejected**: the text brought to the code: it would accept what the faults do: a builder reads that `make done` may not run alone and that the review goes beside the gate, when it goes only after green; a reader takes a lone `make done` to be refused or to need `PAIR_OK`, and expects a review already running; a wrong write passes, a review dispatch with no reason going out while the gate is not green, its log unable to say why.
- **Reopens**: a gate run by `make done` alone, with no review asked beside it, is followed by a landing whose map fault a review started with that gate would have caught (524 T83); builders running lone gates under the as-typed rule again leave the review to memory, and one sits on a feature's critical path as the 17-minute one did (524 T83); `PAIR_OK` dispatches beside a running gate are refused for want of a reason, and the reasons then logged never change how any one-sided review is judged (526 T16).

## `PAIR_OK` holds its reason (2026-12-25, 526 T16)

- **Weighed**: a reason in quotes alone, against one in free prose too; and the reason asked wherever the token
  stands, against only where the gate is not green.
- **Taken**: `one_sided_escape`: `PAIR_OK="<why>"`, held to `GUARD_ESCAPE_STATES_REASON.reason_floor`, the first
  reason that clears it taken and logged; asked only where the gate is not green. This ends the fault 526 T16, 523 T53 and part of 523
  T21 held.
- **Rejected**: free prose: no reader can find where such a reason ends, so a mention would pass as one.
- **Rejected**: the reason asked on a green gate: a review that needs no escape would be refused for naming the token.
- **Reopens**: a dispatch with a sound reason in free prose refused, once its form was printed to it.

## `make verify`'s first line says what it does (2026-12-28, S1503)

- **Weighed**: the line that opens `make verify` brought to the card, or taken out. It still said the gate and the review run together,
  neither alone, which 383 FR-003 had ended.
- **Taken**: `gate_as_typed`, unchanged: the line says that the command starts the gate and takes the snapshots, and that the reviews are
  dispatched once the gate is green. With S1407, which mended the engine guide's page, this ends the fault 524 T83 held.
- **Rejected**: the line taken out: whoever runs the command would not be told that the reviews are still theirs to dispatch.
- **Reopens**: a review sent before its gate was green by someone who had just run `make verify`.
