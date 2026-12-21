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

<!-- plan-archive: archived 2026-12-21 -->
### T09 (500 T04's light-tree builder, 2026-12-21T04:36Z: `make guard-messages SUITE=` in light2 failed 119 of 128 context-cap-hooks cases on no guard binary and started a detached guard build there)

- **Approach**: both halves the task line names, so a light builder neither is told to run it nor, running it by habit, starts a build. (1) `builder_brief/checks_line.rs`'s `first_tier` takes `light` (`builder_pool::is_light(tree)`, asked at its one call in `builder_brief.rs`): a light tree's CHECKS line names `make builder-checks` alone and lists "guard messages" among the landing tier's; a Rust tree's line is unchanged (pinned by `tests.rs`'s two existing CHECKS assertions). (2) The Makefile's `guard-messages` recipe, under `SUITE=` (no `KEY=`, no `REHEAD=`), in a tree named as `is_light` names it (`light<N>` or `<x>-light<N>`, the same shell test `scripts/hooks/l7r-guard.sh` uses), prints that the tree builds no guard to run the suite on and its messages are the landing tier's, and succeeds, running no suite. Tests: `tests/light.rs`'s light block asserts the new CHECKS line and no `make guard-messages`; `tests/hooks/test-parts.3.sh` adds a `light9` worktree of the fixture whose `make guard-messages SUITE=fx-hooks` exits green, runs no suite and says so (the old recipe ran it; observed 2026-12-21, method: the shard's run). The fault was seen happening (the task line's log), so no red-first run.

### T09 Approach (checklist part A)

1. **The goal, in the world.** A light builder's brief names no check it cannot run, and `make guard-messages SUITE=` in a light tree runs nothing and starts no guard build, saying why.
2. **The constraints.** 497 T09's light trees (nothing compiles there; common.md's LIGHT TREE); 470 T09's first-tier guard-messages for Rust trees, kept; the brief's 2,000-character cap (the light block's measure in `tests/light.rs`, under it).
3. **Where each comes from.** O: 500 T04's run (the task line); G: none beyond the task line.
4. **Do they describe the world here?** Yes: a light tree changes comments and documents alone, so it changes no rendered wording; its suite cannot run without a guard built in the tree.
5. **The order.** After 497 T09 (light trees); nothing waits on it.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/task_brief` and `make guard-messages SUITE=parts` green with the new cases. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** builder-checks over task_brief green (269 tests, 18 dependents checked), measured 2026-12-21 (its output, /tmp/500-t09-bc*.log), and `make guard-messages SUITE=parts` green (32.4 s) with the light9 case, measured 2026-12-21 (its output).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A light builder no longer runs a suite it cannot pass (500 T04: 119 of 128 cases red, observed 2026-12-21, method: its run) nor leaves a stray guard build in its tree's cache; its brief no longer asks a check it cannot pass.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-21 -->
### T10 (the GM, 2026-12-21 ~05:30Z: split the files near the md-size bar before the conversion rollout)

- **Approach**: each of the seven files gives its last whole sections to another part, chosen by its own index's rule, so no part is renumbered and no citation by index and heading moves; every byte count below measured 2026-12-21 (`wc -c`, in the light1 tree):
  - `process-decisions/part-2.md` 19,999 to 13,258: its last two subsections rolled to the head of part 3 (9,657 to 16,397).
  - `process-decisions/part-4.md` 19,257 to 11,360: its last three subsections into a new `part-11.md` (8,234), listed in the index straight after part 4 and read there, as measurement's part 4 already holds the end of its section 6; part 5 (14,935) and its neighbors had no room without a cascade or a renumbering. Every part's title now reads "of 11".
  - `measurement/part-2.md` 19,976 to 12,512: section 6 from "Tokens, turns and tool calls" on, into part 4's "6. The reports, continued" (2,933 to 10,496); part 3 (17,840) had no room. "What a turn was for", cited by `usage_log/activity.rs`, stays in part 2.
  - `feature-work/part-3.md` 19,318 to 8,023: its last two rules, from "A bundle of small tasks pays the fixed cost once" on, rolled to the head of part 4's "(continued)" section (2,788 to 14,244) measured 2026-12-21 (wc -c), with their three `PROCESS:` lines; `make process-refs IDENT=REVIEW_OWED_ON_OCCASION` rewrote its refs.json (PLAN_LINTED_BEFORE_REVIEW's stayed, its line in part 3).
  - `gm-rulings/part-2.md` 19,913 to 14,765: its last ten entries, moved whole with their SOURCE blocks, appended to part 12 (12,182 to 17,357) measured 2026-12-21 (wc -c), the last part, as the head's rule appends a new entry.
  - `reviewer-notes/part-17.md` 19,445 to 14,348: RN-216 to RN-220 rolled to the head of part 18 (2,671 to 7,768); `coverage.jsonl` finds them by anchor through the index.
  - `procedures/process-decision-conversion.md` 19,689 to 15,567: no second procedure file can stand in `procedures/` (`check procedures` reads each as a whole procedure), so three blocks moved whole to `docs/process/` beside `conversion-sites.md`, each left as a one-step pointer with its pitfall: the reading rules (`conversion-reading.md`, 1,663), the content check before the hand-in (`conversion-content-rules.md`, 3,124) and the session's run figures (`conversion-figures.md`, 1,533); listed in `docs/process/CLAUDE.md`.
  - Links followed: each index's line (process-decisions, measurement, feature-work, gm-rulings, reviewer-notes); the three "moved here by 484 T06 from" pointers of `gm-rulings` parts 2 and 3 to a moved section now name the new part. Frozen records and archived plans are left as written.

### T10 Approach (checklist part A)

1. **The goal, in the world.** No file a conversion builder edits stands near the md-size bar: each of the seven is about 15,000 bytes or under, with room for its citations (the GM's figure, observed 2026-12-21, method: the task line).
2. **The constraints.** The md-size bar (484 T02); each series' own index rule (484 T05, T32, T33, T34, T39); `check procedures` (485 T02), one whole procedure a file; SOURCE blocks moved whole, never edited.
3. **Where each comes from.** G: the GM, 2026-12-21 ~05:30Z (the task line). O: the byte counts, `wc -c`.
4. **Do they describe the world here?** Each index read before its edit; the receiving parts' room measured before each move (`wc -c`).
5. **The order.** Before the conversion rollout; after nothing.
6. **The exits.** Green: every named file about 15,000 bytes or under, measured 2026-12-21 (wc -c), and the document checks clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `wc -c` on each of the seven and each receiving part; `check md-size`, `process-idents`, `procedures`, `measurement-doc`, `process-coverage`, `gm-attributions` green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a: room is what this gives.
12. **Before any fix.** Not a defect: no reader sees a change but where a section is found; the claim is room for the rollout's citations.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T10 Filing checklist (in place of the plan review)

1. **Every figure the line names.** Before and after, bytes, measured 2026-12-21 (wc -c): process-decisions part 2 19,999 to 13,258, part 4 19,257 to 11,360 (part 3 to 16,397, part 11 new at 8,234); measurement part 2 19,976 to 12,512 (part 4 to 10,496); feature-work part 3 19,318 to 8,023 (part 4 to 14,244); gm-rulings part 2 19,913 to 14,765 (part 12 to 17,357); reviewer-notes part 17 19,445 to 14,348 (part 18 to 7,768); the conversion procedure 19,689 to 15,567 (three new files of 1,663, 3,124 and 1,533) measured 2026-12-21 (wc -c). The largest receiving part, gm-rulings part 12, is 2,643 under the bar measured 2026-12-21 (wc -c).
2. **The population and the share sampled.** the 19 non-frozen files within 1,000 bytes of the bar on 2026-12-21 05:30Z, these 7 of them (observed 2026-12-21, method: the md-size scan the task line's filing names)
3. **What it must run before.** the conversion rollout (the GM's go after three clean trials)
4. **What is left and where filed.** Nothing left. `check md-size`, `house-style-delta`, `process-idents`, `procedures`, `measurement-doc`, `process-coverage` and `gm-attributions` green in the tree.

