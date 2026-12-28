# How the project measures its own work - part 3 of 4

Part 3 of [measurement.md](../measurement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T33).

## 7. What we use them for

- **A process ident's MEASURED label and its falsifiers.** Each process decision is an ident (`docs/process/process-idents.md`,
  `docs/process/<IDENT>/`) whose value is labeled MEASURED, RULED, CONVENTION, GUESS or UNMEASURED. MEASURED means a dated line of its
  `measurements.jsonl`, with the `command` that produced it, backs the current value. A self-assessment run measures again with
  those commands (`make self-assessment-bundle IDENT=<ident> ROLE=measurer`) and judges the result; an adopted decision's audit entry (for
  example `docs/process/audits/builder-count.md`) states the falsifier and threshold that would undo it.
- **A performance task's BENEFIT.** A performance task is filed with its expected benefit, `make task-add BENEFIT="<n> min/day|turns/day,
  <source>"` (or `BENEFIT_OK=` for an unknown, written `[benefit: unknown, GUESS]`), its rank within its class (`make task-add`'s help
  line, 461 T220), the source being where the figure came from, for example one of these reports. A task's plan section states
  whether it was decided by a measurement (`docs/process/question-lists/speed-ups.md`, question 9, asks it of a speed task).
- **The builder count.** How many builders run at once is set from these measurements (`docs/process/audits/builder-count.md`): the sampler's
  memory by trees held, hand-ins per clock hour, the lane's queue wait and `make task-time`'s tokens per landed task by model.
- **Whether a tool earns its place.** `make tool-yield`, `make fix-yield`, `make review-census` and `make review-yield` say whether a
  guard, a check or a review catches enough to be worth its cost (`docs/process/efficiency-tooling.md`, section 8: does it cost less than
  what it saves).
<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision -->
- **Decisions on the record.** A saved measurement stands in the `measurements/<YYYY-MM-DD>/<name>/` folder of what it was made for, never
  in a folder of measurements alone: the process decision it bears on (`docs/process/<IDENT>/`); where there is none, the feature
  (`specs/open/features/<NNN-x>/`); where there is neither, the standalone tasks (`specs/open/standalone-tasks/`). One that several
  decisions rest on goes to the first of them, and the others name it there. A document names a feature's by its number,
  `F451/measurements/...`, which holds when the feature closes and its folder moves. The push refuses one that no entry names
  (`DECISION_RECORDED_WHERE_MADE.measurement_named`); `make figures` re-runs the recorded ones.


## 8. Known limits

- **The blocking defaults are GUESSES.** Every default of section 3 is a GUESS at about 90% accuracy, held to the GM's "it doesn't have
  to be 100% exact"; the clue overrides it only where a dispatch or command gives one. A carry held behind a running gate and a build
  slot the gate holds are not yet told apart (451 T319, `docs/process/process-decisions.md`).
- **Knobs called a GUESS in the measure crate** (each in its module's doc or the constant's comment): how far back `make task-time`
  reads before its window (`--back`, 48 hours, `task_time.rs`); `make task-progress`'s read-back (`BACK_H`, 2 hours,
  `task_time/progress.rs`); a lint red's longest booked wait (`CAP_S`, an hour, `task_time/lints.rs`); the transcript read-back slack
  (`SLACK_S`, an hour, `where_time/columns.rs`); the span under which a compile line with no count from cargo is a no-op check (`NOOP_BELOW_S`, 1 second,
  `where_time/columns/ran.rs`); a batch's gate in flight with no line yet held for its whole span (`task_time/tiers.rs`); a task's
  table ending where its batch's first attempt starts when no carry is found (`task_time/book/tier.rs`); the pairing of a warm
  builder's later briefs (`task_time/warm.rs`, measured on no warm window yet); the rows a rate is given over in `make audit`
  (`TOLD_ENOUGH`, 20); the sampler's run length (`MAX_H`, 12 hours) and memory margin (`MARGIN_GIB`, 7 GiB); a census's longest run
  (`MAX_S`, 4 hours); the handover's section length and GM messages kept (`SECTION_LINES`, `GM_MESSAGES`). Every one is a knob, not a
  target to defend.
- **The cores of the GM's laptop differ in speed** (measured 2026-08-31: the same map took 15.7 s on a fast core and 32.1 s on the slowest). So
  one reading is uncertain by a factor of two, a target that got slower may have met a slower core, and more workers soon make it
  worse. Where a time matters: a quiet machine, `taskset` to pin it, the kind of core named, the median of three. A whole suite's time is not
  read from one run, and less work shortens the wait only where it shortens the longest item.
<!-- PROCESS: MEASURING_DESCRIBED_ONCE.one_document -->
- **Processor seconds grow as the processor slows, and the load does not show it** (measured 2026-12-28, `docs/process/MEASURING_DESCRIBED_ONCE/measurements/2026-12-28/s2300-processor-speed/results.md`).
  The firmware lowers the power limit as the package warms, and the cores ran at 0.4 to 2.9 GHz within minutes. One fixed compile took
  three times the processor seconds in some runs that it took in others; seconds times the core's speed is within a fifth, and times
  the mean speed of all the cores (`cpu_ghz` of each sampler line, `make sampler-report`) within a third. Work that waits on memory
  follows the speed by under half, so for it that product is no better than the seconds alone.
- **"Turn" means three things** (section 2): the breakdown's model turn (a gap before a tool call), `measure turn-time`'s reply after a
  tool result, and the turns table's model calls. Compare only like with like.
- **A stop's own token sum is short.** A `SubagentStop`'s `tok` sum fell short of its transcript's rows on 16 of the 17 stops that
  carried one (measured 2026-11-21), so the transcripts are read and the stop's sum is only a fallback where a transcript has no row;
  a stop written before 451 T69 carries no advisor tokens, so such an agent's advisor tokens go uncounted there
  (`where_time/columns/spent.rs`). Main-session calls that name no task are counted apart, by why (`task_time/turns.rs`).
- **Lines written before a field existed** carry no value for it (`blocks`, `by`, `bg`, the main session's `names`): a reader falls
  back: for `blocks` and `bg` to the defaults (no clue; a foreground run), for `by` to the transcript's call id or else the
  subagent's time window (`task_phases.rs`), and for `names` to the transcript's own tool call (`task_time/turns.rs`).
<!-- PROCESS: MEASURING_DESCRIBED_ONCE.others_ruled_out -->
- **The drift check's known limit** (spec FR-034): `l7r-gate check measurement-doc` holds every measurement make target and module to
  being named here, and places each target by two rules or by a ruled-out list with a reason each,
  `.tooling/logs/measurement-ruled-out.jsonl`. A target wrongly recorded as ruled out is caught by no check, since whether a target reports a
  figure is a judgment no check can make.


## 9. Porting to another workflow

This section is for a team that does not plan its work in such features and wants the same breakdown at the level of merge requests. The concepts carry
over; the project's names do not.

**The mapping.**

| here | there |
|---|---|
| a task (`<feature> T<n>`) | a merge request |
| a landing (the handed-in commit carried, gated and pushed to `main`) | a merge |
| a `Blocks:` clue (this work's result is what that task's next step waits on) | a dependency between merge requests (and the clue an agent's dispatch gives) |
| a builder in a pool tree | an agent session working one merge request, in its own branch or worktree |
| the first tier (a builder's own checks) | the checks run locally before pushing |
| the second tier (the batch's gate in the lane) | the CI pipeline or merge queue |
| the main session | whichever session or human hands out and merges the work |

The rows past the first three are this file's proposal, not the GM's.

**The least capture to start with** (a proposal: the fewest records from which the merge request time breakdown, turns, tokens and
tool calls can be computed again later, all read after the fact):

1. **One JSON line per hook event**, appended by a hook that never fails the call: `t`, the session id, the event (`PreToolUse`,
   `PostToolUse`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `Stop`), the tool and its tool-use id, `PostToolUse`'s
   duration, an agent's type and id, the subagent a call belongs to, the merge request the work is for (from the branch, the dispatch
   or a mark), its blocking clue, and whether a prompt was typed by a human or was a notification. From these: the tool call
   **count** (`PreToolUse` lines) and **duration** (`ms`), the model's time (each gap from a `PostToolUse` to the next `PreToolUse`),
   the waits, and each agent's span.
2. **The transcripts Claude Code already writes**, kept: each model call's message id, model, time and usage. From these: **turns**
   (distinct message ids) and **tokens** (fresh, cache read, cache written, output), each message id counted once.
3. **Timed phases of long commands**: a line per step with its start, end, exit code and the command it belongs to, so a slow
   command's compile, tests and other steps can be told apart.
4. **The forge's own record**: when each merge request was opened and merged, and which merge requests it depended on.

With those four, minutes are every actor's time summed by category; blocking minutes are found by walking the main session's clock
and booking each wait to the merge request whose next step waited on the thing in flight that ends last (section 3). Start with the
defaults of section 3 and the clue in dispatches; add categories only once a question needs them.


## Reference implementations

One row a concept of sections 2 to 5: where it is built, and one test, by its function name, that pins it. Paths are from the
repository root; a test is in its module's `tests.rs` or the `*_tests.rs` file named.

| concept | module | the test that pins it |
|---|---|---|
| an actor's time booked by category, every second once | `rust/gate/crates/measure_time/src/measure/task_time/book.rs` | `every_second_of_the_day_is_booked_by_what_it_was` (`task_time/book/tests.rs`) |
| a model turn's category by its tool; a review agent's kind | `rust/gate/crates/measure_where/src/measure/shared/cats.rs` | `the_kinds_and_the_runs_are_named` (`task_time/book/tests.rs`) |
| a run's category by its make target (`BUCKETS`) | `rust/guard/shared/event_log/src/guards/event_log_hooks/buckets.rs` | `the_category_table_books_a_target_by_its_bucket` (`event_log_hooks/tests.rs`) |
| a run with no make target, by its program | `rust/gate/crates/measure_where/src/measure/shared/program.rs` | `each_measured_kind_is_named` (in `program.rs`) |
| the summary groups | `rust/gate/crates/measure_time/src/measure/task_time/beside.rs` | `every_category_has_its_group` (`task_time/sized_tests.rs`) |
| the per-feature buckets and the gap's task | `rust/gate/crates/measure_where/src/measure/where_time.rs` | `categories_go_to_buckets_and_gaps_to_tasks` (`where_time/tests.rs`) |
| the blocking clue and the defaults | `rust/gate/crates/measure_time/src/measure/task_time/book/clue.rs` | `blocking_follows_each_default_and_each_clue` (`task_time/book/blocking_tests.rs`) |
| a page session blocks only the task its brief names; working at once | `rust/gate/crates/measure_time/src/measure/task_time/book/window.rs` | `a_page_session_blocks_only_the_task_its_brief_names` (`task_time/book/blocking_tests.rs`) |
| the clue carried on a dispatch's or a command's line (`blocks`) | `rust/guard/shared/event_log/src/guards/event_log_hooks/fields.rs` | `a_dispatch_or_a_command_carries_its_blocks_clue` (`event_log_hooks/tests.rs`) |
| waiting on the GM out of every other percentage | `rust/gate/crates/measure_time/src/measure/task_time.rs` | `waiting_on_the_gm_is_out_of_every_other_percentage` (`task_time/tests.rs`) |
| the tasks' side and the landings' side, each its own denominator | `rust/gate/crates/measure_time/src/measure/task_time/cross.rs` | `the_window_s_table_is_in_two_parts_each_its_own_denominator` (`task_time/cross_tests.rs`) |
| the cross-blocking and its two sources | `rust/gate/crates/measure_time/src/measure/task_time/cross.rs` | `a_task_s_wait_on_a_landing_names_each_source` (`task_time/cross_tests.rs`) |
| the second tier's blocking (a batch's landing) | `rust/gate/crates/measure_time/src/measure/task_time/book/tier.rs` | `the_session_waiting_on_the_gm_inside_a_batch_is_the_gm_s_row` (`task_time/tier_tests.rs`) |
| a task's turns: the main session's calls booked by the task they name | `rust/gate/crates/measure_time/src/measure/task_time/turns.rs` | `a_session_call_books_to_the_task_its_own_tool_calls_name` (`task_time/turns_tests.rs`) |
| tokens per agent, each message id once, advisor apart | `rust/gate/crates/measure_where/src/measure/where_time/columns/spent.rs` | `an_advisor_calls_tokens_are_booked_beside_the_builders_own` (`where_time/columns/spent_tests.rs`) |
| an agent's minutes and tokens under its task, overlapping waits once | `rust/gate/crates/measure_where/src/measure/where_time/columns/spent.rs` | `two_agents_over_one_wait_are_booked_once_and_spent_under_their_tasks` (`where_time/columns/spent_tests.rs`) |
| a turn as a reply after a tool result, against its context | `rust/gate/crates/measure_session/src/measure/turn_time.rs` | `a_turn_is_a_reply_after_a_tool_result` (`turn_time/tests.rs`) |
| a review agent's cost from its transcript | `rust/gate/crates/review_ledger/src/reviews/ledger.rs` | `a_reviews_cost_is_its_transcripts_one_line_a_return` (`reviews/ledger/tests.rs`) |
| each subagent check's cost by agent type | `rust/gate/crates/trials/src/record/agent_census.rs` | `the_census_renders_each_agent_with_its_means_and_the_adhoc_block` (`agent_census/tests.rs`) |
| the event-log line, appended and never refused | `rust/gate/crates/measure_session/src/measure/event_log.rs` (the line itself: `rust/guard/shared/event_log/src/guards/event_log_hooks.rs`) | `a_hook_payload_is_appended_and_never_refused` (`event_log/tests.rs`) |
| a Phase line, one a timed step | `rust/gate/crates/measure_session/src/measure/event_log/phase.rs` | `each_span_writes_its_phase_line` (`event_log/phase/tests.rs`) |
| the event log read back, deduplicated and in time order | `rust/gate/crates/measure_where/src/measure/events.rs` | `events_load_deduplicated_and_in_time_order` (`events/tests.rs`) |
| a transcript or log row read by its few fields | `rust/gate/crates/measure_where/src/measure/lean.rs` | `a_usage_row_takes_the_message_fields_and_content_only_where_asked` (`lean/tests.rs`) |
| a tool call told the session's or a subagent's | `rust/gate/crates/measure_where/src/measure/task_phases.rs` | `a_subagent_call_is_told_by_its_transcript_hook_or_window` (`task_phases/tests.rs`) |
| a tool's uses against its interventions and misfires | `rust/gate/crates/measure_session/src/measure/tool_yield.rs` | `every_tool_is_counted_and_reported` (`tool_yield/tests.rs`) |
| the tasks in flight now | `rust/gate/crates/measure_time/src/measure/task_time/progress.rs` | `a_builder_mid_compile_shows_its_open_run_its_last_phase_and_its_categories` (`task_time/progress/tests.rs`) |
| two windows compared | `rust/gate/crates/measure_time/src/measure/task_time/compare.rs` | `the_table_sets_each_figure_beside_the_other_and_each_share_of_its_side` (`task_time/compare_tests.rs`) |

The measure crate's other modules that section 6 names, those the table above does not, each with a test of its own (modules of
other crates are not listed here):

| module | its test |
|---|---|
| `rust/gate/crates/measure/src/measure/audit.rs` | `the_gate_runs_and_the_bypasses_print_as_the_recipe_printed_them` |
| `rust/gate/crates/measure_lane/src/measure/census.rs` | `each_compiler_is_named_by_the_first_ancestor_that_names_it` |
| `rust/gate/crates/measure_lane/src/measure/check_changes.rs` | `each_change_is_classed_and_each_kind_costed` |
| `rust/gate/crates/measure_lane/src/measure/cover_builds.rs` | `the_workspace_builds_their_peaks_and_the_kills_are_counted` |
| `rust/gate/crates/measure_where/src/measure/feature_report.rs` | `a_feature_reports_where_its_time_went` |
| `rust/gate/crates/measure_time/src/measure/figures.rs` | `a_moved_count_fails_and_a_timing_is_reported` |
| `rust/gate/crates/measure_session/src/measure/fix_yield.rs` | `the_readings_in_their_order` |
| `rust/gate/crates/measure_lane/src/measure/fixup_builders.rs` | `the_report_reads_each_builder` |
| `rust/gate/crates/measure_lane/src/measure/fixup_reruns.rs` | `the_report_reads_each_batch` |
| `rust/gate/crates/measure_session/src/measure/fresh_tally.rs` | `fresh_seeds_are_pooled_by_form_and_cause_and_fixed_and_pinned_seeds_are_left_out` |
| `rust/gate/crates/measure/src/measure/gatecost.rs` | `the_median_ignores_short_circuits_failures_and_other_scopes` |
| `rust/gate/crates/measure_session/src/measure/guard_log.rs` | `filters_by_guard_since_and_event` |
| `rust/gate/crates/measure_session/src/measure/handover.rs` | `the_handover_holds_every_section_the_briefs_and_the_gm_s_words_and_is_logged` |
| `rust/gate/crates/measure_lane/src/measure/holders.rs` | `the_readings_tables_name_each_kind_by_what_it_added_alone_beside_others_and_any` |
| `rust/gate/crates/measure_session/src/measure/hook_output.rs` | `the_window_counts_notes_holds_and_their_forms` |
| `rust/gate/crates/measure/src/measure/maps_moved.rs` | `a_hamlet_whose_drawing_changed_is_reported_moved` |
| `rust/gate/crates/measure_lane/src/measure/pool_count.rs` | `the_takes_are_counted_against_the_count_each_read` |
| `rust/gate/crates/measure_session/src/measure/pre_review.rs` | `the_five_figures_over_a_window_and_the_last_changes` |
| `rust/gate/crates/measure/src/measure/push_check_times.rs` | `each_row_reports_its_last_run_and_its_exit` |
| `rust/gate/crates/measure_session/src/measure/reads.rs` | `the_lines_known_are_the_files_now_and_their_history` |
| `rust/gate/crates/measure_where/src/measure/regressions.rs` | `the_window_classes_each_filing_and_drops_none` |
| `rust/gate/crates/measure_session/src/measure/review_yield.rs` | `each_column_is_counted_from_its_cells` |
| `rust/gate/crates/measure/src/measure/runstats.rs` | `end_without_a_start_is_empty_and_end_reports_both_ends_and_the_deltas` |
| `rust/gate/crates/measure_sampler/src/measure/sampler.rs` | `a_second_start_says_one_is_running_and_a_stop_ends_it` |
| `rust/gate/crates/measure_sampler/src/measure/sampler/report.rs` | `a_row_for_each_count_of_trees_at_work` |
| `rust/gate/crates/measure/src/measure/spec.rs` | `an_unknown_measurement_is_refused_with_the_list` |
| `rust/gate/crates/measure_session/src/measure/stepback_bundle.rs` | `the_bundle_holds_every_file` |
| `rust/gate/crates/measure_lane/src/measure/tier_counts.rs` | `the_window_is_cut_at_each_knob_line_and_its_first_piece_is_what_the_first_knob_moved_from` |
| `rust/gate/crates/measure/src/measure/tier_findings.rs` | `the_figures_are_a_row_a_class_and_a_directory_in_no_repository_is_said` |
| `rust/gate/crates/measure_lane/src/measure/tree_idle.rs` | `each_tree_is_busy_from_its_builders_start_to_their_stop_and_its_idle_is_classed` |
| `rust/gate/crates/measure_session/src/measure/wave_report.rs` | `a_workflow_wave_against_the_last_hand_launched_one` |
| `rust/gate/crates/measure/src/measure/work_budget_review.rs` | `an_accepted_stage_over_its_figure_is_refused_with_the_fix` |
