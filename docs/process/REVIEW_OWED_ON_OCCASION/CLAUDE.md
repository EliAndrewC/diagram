A map or sheet review is owed only when what it judges is new or changed, and the push refuses while it is owed

**Owed**, as `karo-gate reviews owed` answers; a map that only moved owes nothing:

- `change_detected`: from the delta, a map new to the pool owes `settlement-review`, a sheet `building-review`, an element new to
  a map or redrawn by changed engine code `glyph-check`, and one new to a sheet `size-audit` too. On a map or sheet itself new to
  the pool, an element is new only where no map or sheet standing at the base draws it.
- `occasion_declared`: what a delta cannot show, the feature declares, a line each under `## Occasions` in its `plan.md`; a tweak
  with no feature, as `Occasion: <kind>: <argument>` in its commit message.
- `hand_drawn_exempt`: a hand-drawn map in `pool/legacy/` owes none; a hand-drawn sheet does.

- `map_handed_back_first`: a map or sheet is handed back when its gate is green, and an owed review runs in the background after it. A
  finding becomes a follow-up task; it does not hold the drawing back from the GM, though the push still waits for the verdict.

**Refused at the push** by `scripts/gates/review-gate.sh`:

- `undeclared_refused`: a change to drawing or placement code, or to a map's own spec, that `change_detected` does not already
  answer, with no line of the started task's. Instead: `- none: T<n> - <why>` or the occasion's line.
- `failed_ask_refused`: an ask of `karo-gate` that fails - what is owed, undeclared or not drawn, whether a spec has its verdict,
  whether the arbiter accepted a unit - so that the answer is unknown. Instead: mend the error it prints, push again.
- `line_runnable`: a line owing a review nobody can run. Instead: the form the refusal prints.
- `drawn_first`: a map or compound sheet that the engine draws, whose drawing is not current and cannot be redrawn. Instead: fix the
  draw, `make map MAP=<map or sheet>`.
- `ships_on_verdict`: an owed review with no PASS or NEEDS-WORK, nor a round arbiter's accept or process-fault, on the sheet as
  it stands or as it stood before an edit that a clean change-scoped round judged (`make review-fixed UNIT=<unit> FINDING="<ids>"`); a
  hamlet's waits while the port switch is at
  rust-only (`PORT_DEFERRED_REVIEWS_RECORDED`). Instead: `make verify T=<task>`, dispatch it, push again.
- `ruling_discharges`: a `glyph-check` the round arbiter's accept names is owed no more after `make review-discharge
  RULING=<trigger> UNITS="<unit> ..."`, until its marks change.

- `escape_skips_refusal`: `REVIEW_GATE_OK="<reason>"`, two words and eight characters or more, logged, passes each refusal above;
  what the gate records is still recorded.

**Refused at a turn's end** by `rust/guard/run_state/src/guards/pair_hooks/dropped.rs`:

- `dispatch_answered`: an agent dispatch a guard refused, neither sent again nor dropped. Instead: send it, or `make
  dispatch-dropped TYPE=<agent type> BUNDLE=<path> WHY="<reason>"`. Nothing is asked for a dispatch that the context cap refused, or of
  a headless builder past the cap's ceiling (`BUILDER_CONTEXT_CAP.wrap_up_band`): what is owed goes on in its handoff. No escape.
