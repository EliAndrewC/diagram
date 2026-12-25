A review check starts only on a green gate for the content it reviews, once what it will read and be told is verified

The checks are `settlement-review`, `building-review`, `glyph-check`, `size-audit` and `fix-check`.

**The dispatch**, judged by the pair guard:

- `green_first`: refused unless a green gate has seen the content to be reviewed; a gate still running is not enough. Instead:
  `make verify T=<task(s)>`, and dispatch once it reports green.
- `snapshot_judged`: a unit `make verify` snapshotted is judged by the gate of its snapshot's commit, any other by the session's own
  tree.
- `one_sided_escape`: `PAIR_OK="<why>"` in the dispatch prompt, two words and eight characters or more, lets a review go while the
  gate is not green; logged with its reason.
  A unit whose last verdict raised findings needs `REVIEW_PREREQ_OK` beside it.
- `red_refused`: `PAIR_OK` does not pass a gate that reads red. Instead: fix the gate, `make verify T=<task(s)>` again. A read whose
  verdict is not wanted: `GATE_RED_OK="<why>"` beside `PAIR_OK`, two words and eight characters or more, logged.
- `fallback_told`: where the session has no tree of its own and the shell stands in main's, a `green_first` refusal says it judged
  main's tree. No escape: a notice.
- `unbuilt_passes`: where the gate tool is not built, neither it nor the prerequisites are asked, and the dispatch passes.

**The prerequisites**, asked of each unit the prompt names, or of every owed one where it names none:

- `findings_answered`: refused while a finding of the unit's last verdict has no record that verifies it. Instead: a
  `measurements.json` entry with `verifies`, `subject`, `quantity` and `source` (and `answers`, where the refusal gives it), or `make
  review-accept MAP=<unit> FINDING=<id> REASON="..."` for one left on purpose.
- `map_current`: refused where the map is not what the engine draws now, lacks a file the reviewer reads, or stands in an older
  snapshot. Instead: the `make map` or `make verify` the refusal prints. A unit `make verify` snapshotted is asked only whether its
  snapshot is whole.
- `figures_recorded`: refused while the prompt quotes a measured figure with no record behind it. Instead: cite its `m:<key>` in the
  same paragraph, or label it in its own clause: `observed <date>, method: <how>`.
- `prereq_escape`: `REVIEW_PREREQ_OK="<why>"` in the prompt, two words and eight characters or more, passes these three; logged.

**The gate**:

- `gate_as_typed`: `make done` runs as typed, asking no review and holding no turn's end.
- `verify_prepares`: `make verify T=<task(s)>` starts the gate and takes each owed unit's snapshot, at one commit of the tasks' own
  files in the review tree, and beside it main's copy of the unit's map or sheet, where main has one. Refused while the last run's
  gate is running, or is green with units waiting for verdicts. Instead: `make verify-wait`, or dispatch those units. Escape:
  `REVIEW_TREE_OK="<why>"`, two words and eight characters or more, logged. The prompts it writes are
  `REVIEW_ONE_UNIT_PER_DISPATCH.prompt_per_unit`'s.

**The verdict**:

- `reviewer_rereads`: the reviewer runs `make review-paired-gate UNIT=<unit>` first and again just before its verdict; on anything
  but `green` it writes NOT-REVIEWABLE and stops. No escape: a dispatch let through by `PAIR_OK` or `GATE_RED_OK` stops there too.
- `red_voids`: `make review-verdict` records any verdict as NOT-REVIEWABLE while the gate reads red. `SCOPE=change` marks the
  verdict of a change-scoped round, a `building-review` of the one edit `make review-fixed` declared as fixing only nitpicks: on a
  red gate it is recorded as given but does not carry, and the full round is owed. No escape: gate green, review again.
- `state_named`: the gate reads `green`, `running`, `red` or `probe-failed`; on the last, no verdict is recorded, with `SCOPE=change`
  or without, and the fix is printed.

Which reviews are owed and when they come due: `REVIEW_OWED_ON_OCCASION`, `GLYPH_CHECK_HOURLY`, `SESSION_STEPS_BACK_HOURLY`. The
verdict a changed unit lands on: `REVIEW_OWED_ON_OCCASION.ships_on_verdict`. One unit to an agent: `REVIEW_ONE_UNIT_PER_DISPATCH`.
The cap of two rounds: `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`.
