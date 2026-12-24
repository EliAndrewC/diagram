A review check starts only on a green gate for the content it reviews

The checks are `settlement-review`, `building-review`, `glyph-check`, `size-audit` and `fix-check`.

**The dispatch**, judged by the pair guard:

- `green_first`: refused unless a green gate has seen the content to be reviewed; a gate still running is not enough. Instead:
  `make verify T=<task(s)>`, and dispatch once it reports green.
- `snapshot_judged`: a unit `make verify` snapshotted is judged by the gate of its snapshot's commit, any other by the session's own
  tree.
- `one_sided_escape`: `PAIR_OK` with a reason in the dispatch prompt lets a review go while the gate is not green; logged.
- `red_refused`: `PAIR_OK` does not pass a gate that reads red. Instead: fix the gate, `make verify T=<task(s)>` again. A read whose
  verdict is not wanted: `GATE_RED_OK="<why>"` beside `PAIR_OK`, two words and eight characters or more, logged.
- `fallback_told`: where the session has no tree of its own and the shell stands in main's, a `green_first` refusal says it judged
  main's tree. No escape: a notice.
- `unbuilt_passes`: where the gate tool is not built, the gate is not asked and the dispatch passes this rule.

**The gate**:

- `gate_as_typed`: `make done` runs as typed, asking no review and holding no turn's end.
- `verify_prepares`: `make verify T=<task(s)>` starts the gate and takes the owed units' snapshots at one commit of the tasks' own files,
  in the review tree. The prompts it writes are `REVIEW_ONE_UNIT_PER_DISPATCH.prompt_per_unit`'s.

**The verdict**:

- `reviewer_rereads`: the reviewer runs `make review-paired-gate UNIT=<unit>` first and again just before its verdict; on anything but
  `green` it writes NOT-REVIEWABLE and stops. No escape.
- `red_voids`: `make review-verdict` records any verdict as NOT-REVIEWABLE while the gate reads red. No escape: gate green, review again.
- `state_named`: the gate reads `green`, `running`, `red` or `probe-failed`; on the last, no verdict is recorded and the fix is printed.

Which reviews are owed and when they come due: `REVIEW_OWED_ON_OCCASION`, `GLYPH_CHECK_HOURLY`, `SESSION_STEPS_BACK_HOURLY`. One unit
to an agent: `REVIEW_ONE_UNIT_PER_DISPATCH`. The cap of two rounds: `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`.
