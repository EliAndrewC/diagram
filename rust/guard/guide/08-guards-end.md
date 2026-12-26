# `rust/guard/` - the guards: the fixed order's end

These are rows of the guard crate's file table for the guards (`<family>/src/guards/`, 494 T41): the end of the leaf's fixed order,
`builder_brief_hooks` to `shell_check_hooks` (last), moved whole out of [`03-guards.md`](03-guards.md) (500 T12: every file within a kilobyte
of the 20,000-byte bar split before the conversion rollout). They continue that part's guards row, so each opens with its first cell
empty. The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this part. A path a row names bare is under `rust/guard/`, not under
this `guide/` folder.

| file | look here when |
|---|---|
|  | `builder_brief_hooks` (451 T334) - a builder's dispatch (an ad-hoc agent whose prompt names a pool tree, or holds a `STOP POINT` line, 451 T353) carries the `BUILDER-BRIEF` line `make builder-brief` prints, its tree the pool's for its task (`l7r_lane_facts::builder_brief`, the marker's one format, which the gate's `builder-brief` writes), `BUILDER_BRIEF_OK` on a prompt line escapes; a `SendMessage` carrying the line refused while `builder-reuse` is `fresh`, held to it as a dispatch at `warm` (470 T15); |
|  | `builder_brief_hooks/coverage.rs` (477 T71) - a note after the block's `REPORT to` line that asks its builder for a coverage run refused, a batch gate's coverage repair excepted, a negation excusing only the words it governs (`coverage/negation.rs`), `COVERAGE_ASK_OK` on a notes line escapes; |
|  | `builder_brief_hooks/coverage.rs` (477 T75) - the notes are every line outside the block, above its marker too, not only after its `REPORT to` line; |
|  | `builder_brief_hooks/coverage.rs` (477 T94) - `coverage` inside a hyphenated name (`check-process-coverage`) asks nothing, `cover-run` does; a sentence judged only up to a told refusal (`refuses`, `asks the builder to`); |
|  | `builder_brief_hooks/coverage.rs` (477 T97) - the third-person `asks the builder to` cuts a sentence only where it names a refusal too; alone it is an ask, judged whole; |
|  | `builder_brief_hooks/coverage.rs` (477 T107) - a clause opened after the refusal (`, so`, `, then`, ` - then`) is judged too, so an ask after a told refusal is held; |
|  | `builder_brief_hooks/coverage.rs` (477 T116) - the third-person cut only where the ask is a relative clause telling of a note (`that asks the builder to`, `asking its builder to`), so "The GM asks the builder to run coverage, or the gate refuses it" is held; |
|  | `builder_confine_hooks` (470 T06) - a pool builder (its brief's marker) writes only in the tree the registry holds for its task, scratch and its handoff and report, `BUILDER_CONFINE_OK` escapes (a brief line for the Edit and Write tools); `wakeup_hooks` (T038) - a timed wakeup cannot outlive its purpose; |
|  | `builder_confine_hooks/background.rs` (468 T263) - a builder's `run_in_background` `make crate-checks`, `lint-fix`, `builder-checks` or `rust-test` rewritten to the foreground at timeout 600000 ms (the harness kills a headless background call at 10 min); |
|  | `builder_confine_hooks/stray.rs` (477 T232) - a builder's git write judged where git runs, each directory a file tool names (490 T73), and every write after a `cd` that may fail also where the shell stood before it (the walk's `Target::elsewhere`); a write whose path the walk reads only in part judged by its known start (495 T72, `Target::begun`); |
|  | `wake_calls_hooks` (470 T60) - the coordinating session's tool-calling turns since its last wake noticed past `WAKE_CALLS_BAR`, each wake's count a `Phase` line (`src` `coordinator-wake`) at its Stop; past `coordinator-by-hand` commands of its own in a row the next refused with the hand-over (`by_hand.rs`, S1780), `BY_HAND_OK` escapes; |
|  | `foreground_hooks` (501 T30) - the coordinating session's Bash call that runs a known-slow make target (`SLOW`: `file-staged`, `task-add`, `prioritize`, `owe`, `wait-for`) started in the background, its `timeout` dropped, and any other foreground one's `timeout` lowered to the knob `coordinator-foreground-s` (5 s), past which Claude Code moves it to the background; before either, a filing, a hand-in or a landing it sends run as a quiet job (S1532, `foreground_hooks/filing.rs`), but one with `WAKE_OK`; |
|  | `agent_prefix_hooks` (T042) - a prompt repeats no large block, a wave goes through check-wave; |
|  | `workflow_hooks` (T040) - a Workflow is held to the guards its agents would meet, an ad-hoc `agent()` call to the model rule and, its prompt a literal, to `builder_brief_hooks`' verdict (451 T360); |
|  | `source_block_hooks` (T037) - the GM's own writing is not editable, by an Edit, a Write or a Bash write (496 T27); |
|  | `house_style_hooks` (T036) - hyphens and American spellings, corrected; |
|  | `escalation_hooks` (T044) - findings and questions reach the GM only through the filter; |
|  | `promise.rs` (461 T143) a Stop reads the turn for a deferred one-off, held until `make owe` has written it, and a standing change in how the session works, held until `escalation-check` (MODE PROMISE) is dispatched and `make promise-ruled` records its ruling, `make stop-pass RULE=owed` (`owed/stop_pass.rs`) and `PROMISE_OK` on a line of the final message the escapes, a deferral something running carries passed (`promise/carried.rs`), a filing done later in its own turn released (`promises`), a check out past `WAIT_MINUTES` waited for no longer; |
|  | `promise/defer.rs` (461 T229) a final message deferring an open task of 461 or 464 (`should be fixed soon`, `until T<n> lands`, `is still open`, `left to the queue`) held until it is `[blocking]`, briefed or a `DEFER_OK` line says why not; |
|  | `promise/estimate.rs` (470 T123) a final message giving the GM an hour range for the work left (`6 to 12 hours from done`) held unless two or more remaining pieces are listed under it or under a lead-in naming what remains, `ESTIMATE_OK` the escape; |
|  | `escalation_hooks/words.rs` (523 T34) - the word check each pattern of `escalation_hooks` is built behind (`l7r_text::regex::Lazy`): a Stop builds only the patterns its message could match; a new pattern takes its check and a text for each of its branches (`builds.rs`'s `matched`) |
|  | `owed.rs` the owed list and the rulings in the clone's git directory, their commands (a FILE ruling tags its named task `[bugfix]`, 461 T224), the open items' one line at every prompt (`note`) and `--escalation promise-scan`, the replay over a day's final messages; |
|  | `owed/built_inside.rs` (494 T79): `make owed`'s lines for each task open on `develop` under the ticked host whose plan section says `Built here:` of it, with its `make tick`; one `staging` holds ticked passed over |  |
|  | `review_round_hooks` (T045) - a later spec-fidelity round reads the diff, routed to its twin; |
|  | `make_only_hooks` (T028) - every operation goes through make; |
|  | `guard_file_hooks` (T029) - an edit of a guard file is deliberate; `recipe.rs` (524 T91) finds a recipe comment wherever in its command it stands; |
|  | `record_edit_hooks` (T011, T86) - an edit of an assembled page moved to its fragment, a page frozen while its checks run, a held plan refused, with `record_edit_gate` (T053) its no-process prefilter; |
|  | `check_bundle_hooks` (T043, T86) - a record check reads a bundle, counted in the check state, `own.rs` the task it serves, whose verdict decide-first reads (449 T258); |
|  | `checks_hooks` (T048, T86) - a check's launch and return recorded; |
|  | `builder_stop_hooks` (451 T84) - a builder's `SubagentStop` held until its task is ready to land; `background.rs` (row in `06-guards-more.md`) holds the stop of any agent over its own background work |
|  | `shell_check_hooks` (T035, last) - a command that cannot work is refused before it runs |
|  | `escalation_hooks/lapse.rs` (526 T43) - a message that answers the GM, admits a lapse of the session's own or names a fault of a tool or a process (526 T64), and names nothing that mends it, read by a small model and, for a tool's fault, a large one (`lapse/first.txt`, `lapse/second.txt`, `lapse/tooling.txt`, measured: measure a change again) from the Stop's background idle check, once a message; |
|  | `escalation_hooks/miss.rs` (S1784) - the GM's own words read for a correction of how work was aimed or done (`miss/corrected.txt`, and `miss/again.txt` for one said again, measured), beside `lapse.rs`; the record of misses and `make question-miss`; `miss/day.rs` (S1791) the day's close and the page the session is told of |  |
|  | `escalation_hooks/unasked.rs` (S153) - the prompt's line on a turn the GM did not start, said once where the turn opens: do the work without telling them, and what may be told |
|  | `escalation_hooks/woken.rs` (S1832) - what a hook's wake says, shown to the GM on the screen, and the line asking the session whether it was needed |
|  | `escalation_hooks/owed/reads.rs` (S1549) - the git and transcript readings behind the prompt's owed lines, made by a detached run after each prompt and Stop and kept, so no prompt waits for them |  |
