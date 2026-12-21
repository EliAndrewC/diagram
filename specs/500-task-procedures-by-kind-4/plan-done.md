# 500-task-procedures-by-kind-4 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-21 -->
### T01 (process-drift in 495 T97's close-out: `already_in_base` disagrees with HOUSE_STYLE_CORRECTED.delta_fails_quick)

- **Approach**: `rust/gate/crates/checks/src/checks/house_style_delta.rs::already_in_base` asked `git grep -q -F -- <stripped> <base>`, true for the text standing anywhere inside any base line, and only for lines of 12 characters or more. The decision says the check "passes ... a line the base held". The new form asks `git grep -h -F` and passes only where some printed base line, trimmed, equals the added line trimmed, with no length floor. The new test `only_a_whole_line_the_base_held_passes_whatever_its_length_or_indent` failed on the old code (measured 2026-12-20 (`make rust-test CRATE=rust/gate/crates/checks ONLY=checks::house_style_delta`, its output): the short held line `our colour` reported, the fragment `pre-existing colour stays` passed) and passes on the new code with the other 10 cases of the module.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

1. **The goal, in the world.** `make quick` reports a British spelling on every line a change adds unless the base held that whole line (its indent aside), however short.
2. **The constraints.** HOUSE_STYLE_CORRECTED.delta_fails_quick (`docs/process/HOUSE_STYLE_CORRECTED/CLAUDE.md`): it passes "a line the base held"; why.md: a copy leaves its original in place.
3. **Where each comes from.** G: the decision's text, which the task line says stands; O: the red run above.
4. **Do they describe the world here?** The red test run on the old code (2026-12-20) showed both faults the task line names.
5. **The order.** Alone; nothing waits on it.
6. **The exits.** Green: the module's tests and `make builder-checks CRATE=rust/gate/crates/checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The new test green with the fix, red without it (2026-12-20).
10. **Before moving a constant.** The 12-character floor is removed: it had no claim, and the decision names no length.
11. **Before fitting things into room.** n/a
12. **Before any fix.** The check breaks its decision: a new line of 12 or more characters carrying a British word passed `make quick` when its text stood inside any longer base line, and a short line the base held failed it.

**Found and left?** none

**Performance work?** no - a short line now runs one `git grep` (it was skipped); it runs only for a line with a British word, once per distinct line.

**Decided by a measurement?** no

