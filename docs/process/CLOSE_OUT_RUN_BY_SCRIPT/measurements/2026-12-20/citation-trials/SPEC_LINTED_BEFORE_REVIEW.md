# Conversion trial 11: SPEC_LINTED_BEFORE_REVIEW (495 T77), 2026-12-20

Sources: `/diagram/.git/l7r-handoffs/495-T77-sources.md`, `/diagram/.git/l7r-close-out/495-T77-format*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-20T10:17:42Z to 2026-12-20T12:19:42Z = 122.0 min.

## Tokens

Builders (transcripts under `~/.claude/projects/-diagram--worktrees-light1/`, each first prompt opening "BUILDER-BRIEF 495 T77 "):

| builder | transcript | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| the conversion (10:17Z to 10:37Z) | `18a0decb-ff8c-4222-aa97-dd67993531c1.jsonl` | 36 | 249,993 | 6,825,213 | 49,084 | 7,124,290 |
| fix round (11:12Z to 11:15Z) | `eb7eff1f-c316-481a-ab97-740f0e8114dd.jsonl` | 15 | 135,143 | 1,487,274 | 13,656 | 1,636,073 |
| total | | 51 | 385,136 | 8,312,487 | 62,740 | 8,760,363 |

Close-out dispatches (23 transcripts opening "CLOSE-OUT 495 T77 SPEC_LINTED_BEFORE_REVIEW"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 15 | 31 | 120,427 | 196,697 | 17,356 | 334,480 |
| fix-reader | 1 | 6 | 75,561 | 224,699 | 5,267 | 305,527 |
| verdict-apply | 3 | 15 | 67,085 | 229,297 | 8,071 | 304,453 |
| process-drift | 1 | 3 | 70,319 | 73,067 | 9,604 | 152,990 |
| process-format | 3 | 6 | 88,129 | 29,015 | 10,752 | 127,896 |
| total | 23 | 61 | 421,521 | 752,775 | 51,050 | 1,225,346 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript, measured before it finished.
Builder plus close-out dispatches = 9,985,709 tokens in 112 turns (51 builder, 61 close-out). Main-session tokens: 1 turn (this workflow), not measured.

## Sites

Found and cited (from the source notes): spec_lint.rs check_figures (figure_pointed), scanned_files, marker_text, check_withdrawn (withdrawn_gone), check_orphans (requirements_matched), check_stale_tasks (task_ids_defined), introduced, at_base (landed_spec_delta), touched (touched_files_whole); spec_figures.rs unlabeled_figure, check_measured_figures (figure_keyed); land hand_in/spec_lint.rs (touched_files_whole); figures.rs compare (figures_rerun); gate lib.rs linted_plan, push.rs row, static-run.sh step, Makefile _quick, spec-amend.md step 3 (run_before_round); Makefile builder-checks comment (touched_files_whole); spec-fidelity.md, spec-fidelity-verify.md (unkeyed_not_reviewable). Cited before: spec_lint.rs's header, the ident alone. To the ident alone, no rule naming them (495 T78): check_duplicate_tasks, check_waits, check_archive_parts, plan_twice.rs check_plan_twice. To its owner: check_approval, FEATURE_FILED_WITH_GM_APPROVAL.

Found and left uncited (with why):
- `reviews/prereq.rs` figure_pattern: feature 240's precondition reading the one pattern.
- `spec-cycle.md`'s NOT-REVIEWABLE step: how a cycle ends.
- `scripts/container/builder/common.md` line 80, `efficiency-tooling/part-2.md`, `scripts/tool-registry.json`: descriptive; the last has no comment form.
- `lane_base` `attribute.rs` FIXABLE: the lane's fix-up.
- `rust/gate/crates/checks/CLAUDE.md` lines 37-40: an index, for the guide retirement.
- `.specify/templates/tasks-template.md`: cited, then staging deleted it (496 T16).
- Named by the citing code, no change to a rule: 449 T066, T75, 451 T25, T519, 462 T547, T564, T627, 463 T043, 464 T131, 474 T23, 476 T28, 477 T183, T381, T479, T520, T521, 494 T60, 377 T04; the rest of `make process-history-gaps`'s 85 are other rows of push.rs, static-run.sh and lib.rs.

Sites missed (found later by a check or review): the source notes record a repair, r663 (check-3375): a cited name in `count.sh` and a path in why.md became real paths in a test fixture and had to be reworded.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 (`495-T77-format1.md`) | 9 (behavior_named x2, no_duplication x2, reasons_sourced x2, rules_testable, scope_and_reason x2) |
| facts1 (`495-T77-facts1.md`) | 2 (rules_testable, scope_and_reason: the two of format1 left open) |
| format2 (`495-T77-format2.md`) | 3 (no_duplication x2, scope_and_reason) |
| format3 (`495-T77-format3.md`) | 0 |
| format-close (`495-T77-format-close.md`) | 1 (scope_and_reason: the logs' place unnamed; 2 more reported under reasons_sourced, not ruled broken) |
| format-close-new (`495-T77-format-close-new.md`) | 1 (scope_and_reason, the same) |

Process-drift (`495-T77-drift1.md`): 2 claims, 1 IN-STEP, 1 DRIFTED (spec_lint.rs at_base lints the base's copy but check_withdrawn scans the current tree).

## Main session

Main-session turns: 1 (this workflow).
