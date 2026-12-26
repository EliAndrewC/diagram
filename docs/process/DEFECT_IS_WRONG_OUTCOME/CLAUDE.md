A defect is a wrong outcome, never a difference, and no output is held to exact bytes

- `wrong_outcome`: a defect is a map that reads wrong, a research finding contradicted, a check that passes bad work or refuses good
  work, or a tool that crashes, hangs or answers wrongly. What only differs from what was expected is left as it is.
- `difference_stands`: a change may alter an output's bytes, pixels, wording or order so long as its tests pass, it does its job for
  its callers and its research claims hold. The same code and seed giving the same output, and a file's integrity hash, are not
  held by this rule and stay.
- `claim_restated`: a claim the code does not literally match, where the behavior is fine, is mended by restating the claim. Code is
  changed only for a wrong outcome.
- `ported_check_works`: a check moved or rewritten still fails its red fixtures and passes the sheets it passed. A verdict that
  changes because a bug was fixed is expected.
- `outside_note_filed`: a check's finding on text the change did not write is filed as an open row of the feature, not fixed there, and
  only where its line ends `| effect: <the wrong outcome its reader or user meets>`. Any other line under `OUTSIDE THE CHANGE`, and
  every line under `NOTED, NOT FILED`, is printed and kept in the feature's `noted.jsonl`, which is no open work.

**Asked, not refused**, so there is no escape:

- `effect_named`: item 12 of `docs/process/approach-checklist.md` asks before any fix what a reader of the map would see
  differently, and item 12 of `docs/process/tooling-checklist.md` what is actually wrong; `impl-drift` names a fix and its effect for each mismatch it reports.
