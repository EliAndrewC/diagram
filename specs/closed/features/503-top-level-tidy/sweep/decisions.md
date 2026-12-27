# The sweep of the process decisions' cards (T03)

Read 2026-12-22 at develop's tip bf1d88801c. The tree holds 32 cards (`docs/process/<IDENT>/CLAUDE.md`) and 28 `measurements/CLAUDE.md`.
T03 finished the 13 below; T81 finished the other 19; 11 written since are below.

## What was opened for all 32

By a scan of every card and index: each `make` target is in the Makefile; each path of the tree exists; each `<IDENT>.<rule>` is on the card
it names; each constant named was found in the code and, where the card gives its value, the two were compared by eye. No "Mode A" or "Mode B"
stands in any of them. Each index's `results/` files were listed, and those it names are there. Nothing false was found by the scan.

## Finished: 13 cards

Each rule was read at the code that cites it, in the files named; what was read less deeply is said.

- `NO_POLLING` - `no_poll_hooks.rs` (`decide`, `judge`, `file_wait`), its `waiter.rs` and `pace.rs`, `shared/base/src/wait.rs`. CORRECTED: the
  escapes line said a thin reason is refused "even where the call needs none"; so are `POLL_OK`'s and a backgrounded call's `CRON_OK`, but
  `DETACH_OK` and `SLOW_POLL_OK` are read only once their rule fires. The floor's eight characters added (`escape.rs`, `enough`).
- `WAIT_BOUNDED_BY_PRODUCER` - `wait.rs` (`proof_of_life`, `add_ceiling`), `writer-alive.sh`, `finished_run_hooks.rs` (`hold`). True.
- `LANDING_ONLY_IN_LANE` - `land_run/src/route.rs` whole from `lane_tree`, `lib.rs` lines 782-830. True; the code's own refusal names an old
  path (filed, below).
- `LANE_HOLD_RELEASED` - `lane/src/hold.rs` header, `lane_hold.rs` (`read`, `stale`), `deliberate.rs`, `pool_idle_hooks.rs`,
  `clone_sync_hooks.rs` (`hold_line`), `once.rs`. True. That `make lane-start` starts the correctness tier's runner under a hold was not opened.
- `FEATURE_FILED_WITH_GM_APPROVAL` - `feature_approval_hooks.rs` and its `overflow.rs`, `spec_lint.rs` (`check_approval`), question 7 of
  `spec-fidelity-mode-2.md`, the run's `count.sh`. True. `proposed_last` is a rule of conduct with no code to open.
- `ROUND_ARBITER_RULES_AT_TRIPWIRE` - `rounds.rs`, `fixloop.rs`, `arbiter.rs` (`cascade`), `review_round_hooks.rs`, `closing.rs`, the Makefile's
  `done` and `arbiter-*`. One rule is wrong by one and is filed, not reworded: `cascade_tripped`. CUT from its index: the opening line,
  true of every index.
- `LIVE_RUN_NOT_ABANDONED` - `finished_run_hooks.rs` (`hold`, `run_said`, `woken`), its `runs.rs`. True.
- `WHO_MAY_WRITE_WHERE` - the headers of `builder_confine_hooks.rs`, its `stray.rs`, `spec_commit_hooks.rs` and `own_commit.rs`. True by the
  headers; the function bodies were not read.
- `SYNC_IN_LOCK_BOUNDED` - `sync-with-main.sh` lines 60-215 and its verbs. True. `no_lock_at_tip` and the render runner's loop were read in the
  comments alone. It has no index.
- `EXPENSIVE_RUN_NOT_REPEATED` - `measure_hooks.rs`. The code knows an engine edit by a `.py` path alone; the card keeps the rule as decided and
  its `why.md` says so, filed as 500 T68. Left. Its index's "about 30 days kept": the archive holds 30 files, 2026-11-22 to 12-21.
- `COMPILER_RUNS_SUPERVISED` - `drain.rs`, `left.rs`, `alive.rs`, `stale.rs`, `under_load.rs`. True, each figure at its constant.
- `REVIEWER_CALIBRATION` - `calibration.rs` (the thresholds and how each is compared), `arbiter.rs` (`reviewer_of`), `measurements.jsonl`. True.
- `GUARD_MESSAGE_TERSE` - `suite_tools/messages.rs` (`second_review`, `owes`, `baselined`), `worst.rs`, `listed.rs`. True.

Nothing else was cut: each other sentence states a rule, its escape, what to do instead or who owns the neighboring rule.

## Finished by T81: 19 cards

Each was read at the code named, 2026-12-22; what was read less deeply is said.

- `BUILDER_CONTEXT_CAP` - `context_cap_hooks.rs` with `band.rs`, `split.rs`, `named.rs`, `own.rs`, `shared/lane/src/context.rs`. True.
  No index.
- `BUILDER_PRE_REVIEW` - `measure/pre_review.rs`, `pre_review/kinds.rs`, `task_add/kind.rs`, `change_kind.rs`, `tiers.rs`. True; the
  weights of `speed` and `docs` were not seen.
- `BUILDER_SCHEDULING_POLICY` - the code as the first builder read it, `departure.rs`'s header. CORRECTED, one rule
  (`departure_refused`).
- `BUILDER_TREES_FROM_POOL` - `shed.rs`, `builder_pool.rs` (`cap`) and the guard. CORRECTED: the cap, not the count.
- `CONFLICT_MARKERS_NEVER_STAGED` - `conflict_marker_hooks.rs`, `checks/conflict.rs`, `cohort/src/push.rs`, `hand_in/committed.rs`.
  True; its index checked for the files it names alone.
- `COORDINATOR_KEPT_AWAKE` - `lane_wake/heartbeat.rs`, `pool_idle_hooks.rs`, `respawn.rs`. CORRECTED, three rules.
- `COORDINATOR_ONLY_ORCHESTRATES` - `coordinator_hooks.rs` and its submodules, `file_staged.rs`'s header. CORRECTED, three rules.
- `COVERAGE_FLOOR_FULL` - the cited sites, `docs_mechanism.rs`, `rustc_base/src/lib.rs`. CORRECTED, two rules.
- `DISK_SWEPT_BY_AGE` - `scratch_sweep_hooks.rs`, `disk.rs`, `disk/low.rs`, `sweep.rs`, `sweep/*`. True.
- `GATE_PREFLIGHT_FIRST` - `preflight.rs`, `derived_quick.rs`, the Makefile's `done`, `preflight`, `_quick`, `gate_write_hooks.rs`
  (`unseen`). True.
- `HOUSE_STYLE_CORRECTED` - `house_style_hooks.rs`, `house_style_delta.rs`, `spec_commit_hooks/style.rs`. True; the gate tools that
  call its helpers (`tool_writes_corrected`) were not opened.
- `LANDING_TAKES_FINISHED_WORK` - `features.rs`' header and the notes of `holding`, `held.rs`, `held/closing.rs`, `ready.rs`,
  `groups.rs`, `refusal.rs` (`waits`), `sync-with-main.sh` 375-425. True.
- `PLAN_LINTED_BEFORE_REVIEW` - `plan.rs` (`decide`, `plan_delta`), `lint.rs` from line 440, `lint/*`, `defer.rs`, `inside.rs`. True;
  the bodies of `gm_words_held` and `figures_labeled` were not read.
- `POOL_TREES_KEPT_BUSY` - `pool_hold.rs`, `pool_hold/run.rs`, `policy/run.rs`, `idle.rs`, `held.rs`, `clone_refused.rs`, `handout.rs`,
  `pool_idle_hooks.rs`, `dispatch/run.rs`, `watchdog.rs`, `builder_queue.rs`. CORRECTED, two rules; most read in their headers and
  notes, `idle.rs` in its bodies.
- `PLAN_REVIEWED_BEFORE_TICK` - `plan.rs`, `status.rs` (`tick_held`), `status/scope.rs`, `task/pushed.rs`, `procedure.rs`,
  `refusal.rs`, `briefed.rs`, `review_again.rs`, `plan-gate.sh`. CORRECTED, three rules; `sections.rs` and `history/index.rs` were not
  read.
- `REVIEW_OWED_ON_OCCASION` - `owed.rs`, `declared.rs`, `discharged.rs`, `placed.rs`, `review-gate.sh`, `dropped.rs`. CORRECTED, one
  rule; `redrawn.rs`, `marks.rs` and `prereq.rs` (which elements count as new or redrawn) were not read.
- `RUST_FORMATTED_ON_COMMIT` - the pre-commit hook whole, `hooks_path.rs`, `setup-dev-env.sh`, `static-run.sh`. True.
- `SPEC_LINTED_BEFORE_REVIEW` - `spec_lint.rs`, `spec_figures.rs`, `figures.rs` (`compare`), the hand-in's `spec_lint.rs`. True;
  `unkeyed_not_reviewable`, the reviewer's own rule, was not opened.
- `TASK_TICK_BRANCH` - each cited site: `file_staged/tick.rs`, `own_tick.rs`, `section_built.rs`, `ticked.rs`, `promoted.rs`,
  `untick.rs`' header, `facts.rs`, `refusal.rs` (`on_main`). True.

The indexes of the cards called true were read, none compared with its scripts.

## Cards written after the sweep: 11, read 2026-12-23

T42 and T28 wrote these once the 32 above were listed, so neither T81 nor T75 reads them. Each rule was read at the site that cites it,
and each index beside its run's `commands.txt`, no run repeated.

- `FEATURE_RUN_UNATTENDED` - `set_down.rs`, the Makefile's `set-down`, `feature-work/part-1.md`. CORRECTED: `set_down_held` said parked stages
  alone pass it; an unreadable or ended week's figure does too, and an armed goal's cap stands in the soft cap's place.
- `GM_ATTRIBUTION_NAMES_HIS_WORDS` - `gm_attributions.rs`, `_quick`, `cohort/src/push.rs`. CORRECTED: a part of a split `request.md` is taken as
  a record. That a split dated file is not is the check's fault, T91.
- `EXPEDITE_BYPASSES_FULL_GATE` - `gated.rs`. True; the three rules no check holds have no code to open.
- `EDGE_FINDING_CARRIED_AS_TASK` - `carry.rs` (`record`, `uncarry`), `tier_review.rs` (`CARRIED`, `Finding`), the lane's findings log. True.
- `HOOK_AND_GUARD_BRANCH` - `l7r-guard.sh` lines 20-90. True.
- `NEW_TASKS_COUNTED_BY_KIND` - `regressions.rs` to `signal`. True; `kinds_apart` is a rule of conduct.
- `BUILDER_REPORT_FIXED_FORMAT` - `builder-report-format.md`. True.
- `DEFECTS_FIXED_WHERE_FOUND`, `DEFECT_IS_WRONG_OUTCOME` - `feature-work/part-2.md`, the approach checklist's items, `impl-drift.md`. True.
- `MAPS_FOLLOW_RESEARCH_UNASKED` - `escalation-check.md` tests 4 and 5, `research-doctrine.md` from line 149. True.
- `MAPS_DRAWN_TRUE_SIZE` - each cited site, code and reviewers. True; `size-audit.md` names the bales as allowed, which the
  card does not: T28 left that question open.

`PLAN_REVIEWED_BEFORE_TICK` gained `start_not_held` since: true to `feature-work/part-4.md`. The eight cards 502's conversions wrote since
(T57, T58, T59, T61, T63, T66, T70, T76) are judged by their own close-outs and were not read here.

## Filed

- T81: the 19 cards above, done; the second reading is T10.
- T82: `cascade_tripped` says past 10 dispatches; the code trips at 10.
- Not filed, 503 at its cap of 100 tasks, named to the session by T81: two stale help lines of the Makefile, `watchdog` (says `origin/main`
  stalled; the stall is lane work short of `develop`) and `builder-tree-drop` (says the builder count; it is the pool's cap).
- T85: the landing's refusal names the lane's tree by its old path, `<clone>-land`.
