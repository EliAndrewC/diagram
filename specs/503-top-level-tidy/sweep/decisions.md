# The sweep of the process decisions' cards (T03)

Read 2026-12-22 at develop's tip bf1d88801c. The tree holds 32 cards (`docs/process/<IDENT>/CLAUDE.md`) and 28 `measurements/CLAUDE.md`.
T03 finished the 13 below; the 19 under "Not finished" are T81's.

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

## Not finished: 19 cards, T81

Of `COORDINATOR_KEPT_AWAKE`, `PLAN_REVIEWED_BEFORE_TICK` and `SPEC_LINTED_BEFORE_REVIEW` the citing code's opening lines were read and nothing
false was seen, which is not enough to call them true. The other 16 had the scan alone: `BUILDER_CONTEXT_CAP`, `BUILDER_PRE_REVIEW`,
`BUILDER_SCHEDULING_POLICY`, `BUILDER_TREES_FROM_POOL`, `CONFLICT_MARKERS_NEVER_STAGED`, `COORDINATOR_ONLY_ORCHESTRATES`,
`COVERAGE_FLOOR_FULL`, `DISK_SWEPT_BY_AGE`, `GATE_PREFLIGHT_FIRST`, `HOUSE_STYLE_CORRECTED`, `LANDING_TAKES_FINISHED_WORK`,
`PLAN_LINTED_BEFORE_REVIEW`, `POOL_TREES_KEPT_BUSY`, `REVIEW_OWED_ON_OCCASION`, `RUST_FORMATTED_ON_COMMIT`, `TASK_TICK_BRANCH`.

## Filed

- T81: the 19 cards above; the second reading, T10, waits on it.
- T82: `cascade_tripped` says past 10 dispatches; the code trips at 10.
- T85: the landing's refusal names the lane's tree by its old path, `<clone>-land`.
