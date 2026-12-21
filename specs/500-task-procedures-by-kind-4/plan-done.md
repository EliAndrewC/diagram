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

<!-- plan-archive: archived 2026-12-21 -->
### T02 (process-drift in 495 T97's close-out: HOUSE_STYLE_CORRECTED's code disagrees with its decision's text, which stands)

- **Approach**: `rust/guard/shared/hooks/src/guards/house_style_hooks.rs`. The `SOURCE: GM NOTES` block is one pattern (`GM_NOTES`) put first in `SPAN` and `PROSE_SPAN`, so every correction holds it: `americanize_record` and an edit's correction (`SPAN`), and `americanize` and `americanize_within`, which now read `PROSE_SPAN` - their own copy `HELD` was `PROSE_SPAN`'s pattern minus the block and is deleted. `report` reads a NotebookEdit's text from `new_source` and its file from `notebook_path` (`TEXT_KEYS`), correcting the cell as an Edit's `new_string` is. The two new tests (`the_gm_s_notes_keep_their_words_in_every_helper`, `a_notebook_cell_is_corrected_as_an_edit_is`) failed on the old code (23 passed, 2 failed - the GM's word rewritten in `americanize`, and `None` for the cell's correction) and all 25 passed after the fix, measured 2026-12-20 (`make rust-test CRATE=rust/guard/shared/hooks ONLY=guards::house_style_hooks::tests`, its output).

### T02 Approach (checklist part A)

1. **The goal, in the world.** Text a tool writes keeps the GM's words in a `SOURCE: GM NOTES` block, and a notebook cell is corrected as an Edit is.
2. **The constraints.** HOUSE_STYLE_CORRECTED's `quotations_held` (the block keeps its words) and `corrected_not_refused` (an Edit, Write or NotebookEdit is corrected).
3. **Where each comes from.** R: `docs/process/HOUSE_STYLE_CORRECTED/CLAUDE.md`; O: process-drift's findings in 495 T97's close-out, the task line.
4. **Do they describe the world here?** Yes: the new tests failed on the old code as the findings said, measured 2026-12-20 (`make rust-test CRATE=rust/guard/shared/hooks ONLY=guards::house_style_hooks::tests`, its output).
5. **The order.** None: one guard file and its tests.
6. **The exits.** Green: the house-style tests and `make builder-checks CRATE=rust/guard/shared/hooks`, the guard's suite through `make guard-messages SUITE=house-style-hooks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The new tests pass with the hook's earlier tests still green, measured 2026-12-20 (`make rust-test CRATE=rust/guard/shared/hooks ONLY=guards::house_style_hooks::tests`, its output), and `make builder-checks CRATE=rust/guard/shared/hooks` is clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks `quotations_held` and `corrected_not_refused`: a tool writing a GM notes block rewrote the GM's British spellings, and a NotebookEdit cell with an em-dash or British spelling was written uncorrected.

**Found and left?**
- The class, every span list the hook corrects by: fixed here, observed 2026-12-20, method: `grep -rl 'blockquote\b' rust --include=*.rs` finds the span lists in `house_style_hooks.rs` alone (`HELD`, `SPAN`, `PROSE_SPAN`; the delta check and `spec_commit_hooks` read `british_outside_quotes`, which already held the block), and an edit's correction through `SPAN` rewrote a block beside a word outside it, which the hit count alone held - pinned by the same test's Edit case.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-21 -->
### T07 (the GM's ruling of 2026-12-21 on what counts as a procedure fix, request.md)

- **Approach**: docs/process/audits/citation-trials.md alone: trials 8 to 12 restated by the ruling - a new trial 8 entry (495 T52; T60, T61), trials 9 to 11 rejudged with each named fault sorted as a general fault or the trial working, a new trial 12 entry (495 T97; the task-cap stop and 500 T03 failing it, 495 T98, T99, 500 T01, T02 the trial working), and the count of two or three clean in a row starting at trial 13 (500 T04), observed 2026-12-20, method: the audit and each trial's task lines read. No figure measured: each trial's figures stand as recorded; each fault's sorting is from its own task line (specs/495-task-procedures-by-kind-3/archive, specs/500-task-procedures-by-kind-4/tasks.md, read 2026-12-20); observed 2026-12-20, method: each trial's task lines read whole.

### T07 Approach (checklist part A)

1. **The goal, in the world.** The audit's trial entries judge success as the GM meant it, so the count toward the rollout starts at the right trial.
2. **The constraints.** The GM's ruling of 2026-12-21 and his 2026-12-19 success test (490 request.md); the audit's existing figures kept.
3. **Where each comes from.** G: specs/500-task-procedures-by-kind-4/request.md, 'what counts as a procedure fix'; O: each trial's task lines.
4. **Do they describe the world here?** Each fault named was read from its task line; none of trials 8 to 12 is clean under the ruling, measured 2026-12-20 (each trial's task lines read in specs/495-task-procedures-by-kind-3/archive and 500 tasks.md).
5. **The order.** Before trial 13's (500 T04) judgment.
6. **The exits.** Green: the audit's entries for trials 8 to 12 read by the ruling, builder-checks clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Trials 8 to 12 each have an entry naming their general faults apart from the trial working; the count starts at trial 13.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The audit counted code faults as trial failures against the GM's test (request.md 2026-12-21); a reader of the audit would miscount the trials toward the rollout.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none new: each trial's fixes as already measured and filed
2. **The population and the share sampled.** 5 trials (8 to 12) of the 12 run, every one re-read (observed 2026-12-20, method: the audit's entries and each trial's task lines read)
3. **What it must run before.** the count toward the GM's rollout go (two or three clean in a row) and trial 13's close-out
4. **What is left and where filed.** Nothing left.

