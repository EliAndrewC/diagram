# 528-undocumented-process-decisions - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-25 -->
### T02 (the survey's findings 11.29 and 12.74: the account the lane's runner starts a builder on has no process decision)

- **Approach**: a new ident, `docs/process/BUILDER_ACCOUNT_BY_KNOB/`, by `findings/how.md`. Both findings are one subject read twice, and the code (`rust/gate/crates/lane_dispatch/src/dispatch/account.rs`, `account/spend.rs`, `run/soft_cap.rs`, `offer.rs`) holds
  these rules in it: `account_by_knob`, `key_replaces_login`, `keys_in_one_file`, `spent_key_passed_over`, `refused_not_login`,
  `spend_from_transcripts`, `soft_cap_not_for_keys`. Documents and comments alone change.
- **Placement** (`docs/process/placement-checklist.md`): no standing ident answers yes to either question. `POOL_TREES_KEPT_BUSY` says when a
  free tree is filled, `MEASURED_MAX_BUILDERS` how many run, `BUILDER_SCHEDULING_POLICY` in what order; none is weighed again when the
  account changes. The runner's pause at the soft cap is the finding `soft_cap_starts_nothing` of the group `POOL_TREES_KEPT_BUSY` and is
  left to it; that a key's builders stand outside the pause follows from the account and is taken here.
- **Sources**: 499 T26 and its request (the GM, 2026-12-20), 499 T40, 511 T23's plan item on the keys, 519 T20, `docs/process/audits/builder-account.md`.
  A reason none of them gives is written as unexplained.
- **The numbers**: the $30 margin and the 600 s a launch's transcript is looked for in carry a choice, so either is a value of the ident, a GUESS
  as its source says. The price table chooses nothing about the work, so its `NONE` stays.
- **Citations**: each `GUESS` mark of `account.rs` and `account/spend.rs` is answered, each rule is cited where it is carried, the audit entry cites those it states, and each test of a rule
  names it (`Asserts`). The tests of other subjects in the citing files are listed in `untested_by_design`.
- **Limits written in `why.md`, not faults**: a launch with no matching transcript counts nothing; `L7R_SPENT_BEFORE_<ACCOUNT>` carries no month,
  so it counts until it is edited. No source decided otherwise for either.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** Someone changing which account builders run on finds what was chosen, and why, from the code's own citation.
2. **The constraints.** 528 FR-002 to FR-006: documents and comments alone, a reason only from a named source, each finding given its outcome.
3. **Where each comes from.** G: the GM 2026-12-24 (528 request.md) and 2026-12-20 (499 request.md, T26). O: the code as it stands at develop `ae7a15203a`.
4. **Do they describe the world here?** Each rule was read in the code that carries it, not taken from the finding's words.
5. **The order.** Independent: no task waits on it; the group `POOL_TREES_KEPT_BUSY` keeps the runner's pause.
6. **The exits.** Green: `make builder-checks` with `check process-idents` in it. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `check process-idents` passes over the ident, and both lines of the group's file hold an outcome naming a rule of its card.
10. **Before moving a constant.** n/a, none is moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a, no behavior changes.

<!-- plan-archive: archived 2026-12-25 -->
### T03 (the survey's group BUILDER_MEMORY_WARNED: a builder's memory warning, built by 501 T12 and T24, that no card states)

- **Approach**: a new ident, `docs/process/BUILDER_MEMORY_WARNED/`, made of the findings of the group's file as the code stands. Its rules:
  `warned_at_next_call`, `once_a_crossing`, `own_builder_alone`, `cap_is_a_setting` (the knob `builder-mem-gib`) and `tree_sum_judged` (what is
  summed, and what the sum misses). Each is cited in comments where it is carried: `sampler/over.rs`, `sampler/pss.rs`,
  `builder_memory_hooks.rs`, `tree_memory.rs` (in place of its `GUESS`) and `docs/process/audits/builder-memory-cap.md`; each test of
  them names its rule. `over.rs`'s `GIB` keeps its `NONE`: the bytes of a unit choose nothing.
- **Why an ident of its own**: `MEASURED_MAX_BUILDERS` says how many builders run, from what the machine carries, and
  `MEMORY_BOUGHT_WITH_TIME` makes chosen work slower to hold less. Neither rule is this one, and moving either weighs nothing here again.
- **Reasons**: taken from the GM's words of 2026-12-21 (499 request.md, RN-226), 501's T12 and T24 sections, the T24 results and the
  audit register. Where none gives one (why Bash alone, why once a crossing), `why.md` says so.
- **Measured**: the first self-assessment run: no crossing and no warning in the first two hours, over 740 tasks since 2026-12-22 a peak
  of 3.14 GiB at p99, 8 tasks past 3 GiB, measured 2026-12-25 (`sampler.log`, `make guard-log GUARD=builder-memory`, T24's `read.py`).
- No tool's behavior changes: comments and documents alone.

**Found and left?**
- The sampler keeps the trees it has warned in memory alone and re-runs itself when rebuilt, so one crossing can be told twice, against
  `once_a_crossing` (read in `over.rs` and `sampler.rs`'s `rerun`, 2026-12-25). `why.md` says so. Not fixed here: this feature changes no
  tool's behavior (FR-006). Filed as T92; lands before T91.

### T03 Approach (checklist part A)

1. **The goal, in the world.** Someone about to change the memory warning reads what was chosen and why, in one place the code names.
2. **The constraints.** The spec's FR-002 to FR-006, `findings/how.md`, `docs/process/process-format.md`.
3. **Where each comes from.** G: the GM's request of 2026-12-24 (`request.md`); O: the format's rules, checked by `check process-idents`.
4. **Do they describe the world here?** Yes: each rule was read in the code that carries it, and each reason in its source.
5. **The order.** The files, then the citations, then the outcomes in the group's file.
6. **The exits.** Green: `make builder-checks` and a CLEAR review. Red: what failed recorded and
   the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One hand-in.
9. **Done, measured.** `check process-idents` passes, and no finding of the group is without an outcome.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: nothing is fixed.

**Performance work?** no

<!-- plan-archive: archived 2026-12-25 -->
### T01 (the survey of 2026-12-24: findings on a validation batch stopped by what none of its changes wrote, no card stating any)

- **Approach**: a new ident, `FOREIGN_RED_EJECTS_NOTHING`, with seven rules: `foreign_row_ejects_nothing`, `named_file_ends_batch`,
  `tip_asked_before_batch`, `no_file_waits_on_develop`, `stale_snapshot_reforms`, `whole_red_reforms` and `shared_growth_no_builders`.
  Each is written from the code as it stands and from the task that made it (468 T11, T284; 477 T151, T511, T579; 494 T74; 497 T62,
  T84) with the round arbiter's rulings those name. Documents and comments alone: no behavior changes.
- **Why a new ident**: `RECORD_CHECKS_OWED_BY_WORDS`, cited in `unowned.rs`, rules the words of the record gate's row, not what
  becomes of the batch, and keeps that one citation. `EJECTED_COMMITS_ONE_REPAIR` rules the repair after an ejection, and
  `EXPENSIVE_RUN_NOT_REPEATED` a session's own gate. Neither would be weighed again if these changed.
- **Findings merged**: 03.5, 02.13 and 07.19 describe one end, a batch on a stale snapshot, made by three tasks; it is one rule, with
  the whole red apart, since that one reads a gate's red and not a first pass's row. 06.12 and 01.2 are the end and the wait after it.
- **One finding left out**: 03.6, a killed runner's attempt ended from its log. It is about a dead runner, so it goes to
  `DEAD_RUNNER_RESTARTS_ITSELF`, which T18 writes: filed as T95.
- **Sites cited**: `unowned.rs` and its `answered.rs`, `develop.rs`, `past.rs` and `foreign.rs`; `shared` and `refusal` of
  `lane_base/src/attribute.rs`; and the tests that assert each rule, those of `lane_snapshot`'s `seams.rs` included.
- **A comment put right**: `foreign.rs`'s opening said a red naming no unit is bisected; since 499 T34 one repair ends the batch.
- **Measured** 2026-12-25, by the commands in the ident's first run, over the lane's log: 108 of 633 snapshot batches ended, waited or
  formed again by these rules, and none ejected a change after such an end.

### T01 Approach (checklist part A)

1. **The goal, in the world.** A reader of the lane's code on such a batch finds the one decision behind it, and why.
2. **The constraints.** 528 FR-003 to FR-006; `findings/how.md`; `docs/process/process-format.md`; no tool's behavior changes.
3. **Where each comes from.** G: 528's request.md. O: the code, the tasks and rulings named above, and the lane's log.
4. **Do they describe the world here?** Yes: each rule was read against the code and its tests, observed 2026-12-25, method: each site
   the findings name opened.
5. **The order.** Before T18, which T95 waits for.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The process-ident check green, every rule cited and asserted by a test, and every finding with an outcome.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: a decision that stops or ends one batch in six stood on no card.

**Found and left?**

- `halved` in `foreign.rs` waits for a bisection that no longer happens, and the first end's line in `past.rs` says "once", which 477
  T579 dropped: a reader of either is told what the lane does not do. Not fixed here: it changes code. Filed as T94;
  lands before T18.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-25 -->
### T17 (the survey's findings 11.31 and 10.16: a count is a setting, documented by no process decision)

- **Approach**: a new ident, `SETTING_CHANGED_WITHOUT_TASK`, of three rules: `set_without_a_task` (a count or toggle is moved by `make
  tiers SET=`, with a reason and no task), `read_from_the_record` (one record, no environment variable, with the one exception the code
  holds, `L7R_BUILD_TOKENS` over `compiler-places`) and `row_not_a_constant` (a new setting is a row of `docs/settings/knobs.json`).
  Written from RN-222, 461 T130, 499 T83, 519 T23 and T27, commit 0c081e57d2 and the code as it stands. Documents and comments alone:
  no behavior changes. The survey's findings are one rule and take their outcomes from it.
- **Cause**: the rule was stated for one count alone, `MEASURED_MAX_BUILDERS.count_recorded`, and otherwise in the headers of the files that read the settings.
- **Why a new ident**: `MEASURED_MAX_BUILDERS` weighs how many builders the machine carries, and `COORDINATOR_ONLY_ORCHESTRATES` what the
  coordinating session may not write; neither would be weighed again for a change of this rule, nor this for a change of theirs.
- **Where the code falls short**: the wide build slots, a brief's most jobs, a builder's context cap and the sampler's thresholds are
  still constants. `why.md` says so. 499 T83, open, names each as wanted, so no second task is filed.
- **Sites cited**: `lane_tier/src/tiers.rs`, the guard's `tiers.rs`, `knobs.rs`, `knobs/list.rs` and `compiler_places.rs`, the Makefile's
  `tiers`, `docs/settings/CLAUDE.md`; the tests that assert a rule name it. `knobs.json` takes no comment, so its reader cites.
- **Measured**: on 2026-12-25, by `git log` of `staging`: 84 sets committed since 2026-11-28, 54 of them the builder count
  (`docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/`).

### T17 Approach (checklist part A)

1. **The goal, in the world.** Whoever adds a count, or is asked to move one, finds that it is a setting and which command moves it.
2. **The constraints.** `docs/process/process-format.md`, and the `how.md` beside the findings: no tool's behavior changes.
3. **Where each comes from.** G: RN-222, 499's request.md. O: the code, the settings' commits, 519 T23's results.
4. **Do they describe the world here?** Yes: each rule was read against the code and its tests on 2026-12-25.
5. **The order.** After nothing; before nothing.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be
   done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The process-ident check green and both lines of the findings file with an outcome.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: a standing rule of the GM's that no decision records.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 (observed 2026-12-24, method: the survey's group file: three findings on `rust/Cargo.toml` and its feature-set scans that no process decision holds)

- **Approach**: a new ident, `docs/process/RUST_BUILD_SETTINGS/`, by `how.md`: its files written from the settings as they stand and from the sources opened (444 `request.md`; 449 T95, T96; 451 T246, T325; 477 T580, T655, T661, T680, T691, T735; 497 T06), each rule cited where it is carried, each line of the group file given its outcome. Comments and documents alone; no setting and no tool moves.
- **Decisions**:
  - One ident for the whole group, not one a finding: each is a setting of the one workspace, kept or dropped on its measured cost. No standing ident decides what a compile is asked to do; the three nearest are weighed in its `history.md`.
  - Three rules beyond the findings, `no_debug_info`, `tools_incremental` and `linked_by_lld`: the same files carry them, each was chosen by a trial, and no ident or other group of the survey holds them.
  - `few_lints_allowed` holds which lints are allowed. That Rust comments have one form is left to the CODE_COMMENT_SAYS_WHY group, and the 100-line function cap to FUNCTION_SPLIT_BY_STEPS.
  - The card gives the settings as they stand. The crates the guard shares with the gate are at 0 though 477 T735 measured their tests faster at 2: that change is 489 T49, open already, so nothing new is filed; `history.md` names it as what would reopen the rule.
  - The outside scan's tests of cargo's resolver and of the scan's own failure are listed as untested by design, since no rule of the card states either.

### T09 Approach (checklist part A)

1. **The goal, in the world.** Whoever changes a Rust build setting or a lint level learns that it was chosen, from what figures and what would reopen it.
2. **The constraints.** `how.md`, `process-format.md`, `placement-checklist.md`, and that no tool's behavior changes.
3. **Where each comes from.** G: the feature's `request.md`. O: the choice of one ident and its rule names.
4. **Do they describe the world here?** Yes: the manifests and both scans were read as they stand, observed 2026-12-25, method: the run under the ident's `measurements/results/`.
5. **The order.** None: the CODE_COMMENT_SAYS_WHY group is left its own rule, whichever lands first.
6. **The exits.** Conform (e); a rule another group's ident holds is left to it. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Each line of the group file has an outcome naming a rule of the card, and `make builder-checks` passes the ident.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.

<!-- plan-archive: archived 2026-12-25 -->
### T04 (the survey's findings on a builder's scratch: the hand-in's rules on it stood in their tasks alone)

- **Approach**: a new ident, `BUILDER_SCRATCH_NOT_COMMITTED`, with two rules. `root_scratch_refused` (468 T151, 477 T457, 498 T29) is the
  hand-in's refusal of a new scratch file at the root or under a root `scratchpad/`, `scratch/` or `tmp/`; `scratch_set_aside` (497
  T13) is its moving `.scratch/` and a root `*.out` aside for its run. Written from the code and those tasks' plan sections and
  commits, read 2026-12-25. Documents and comments alone: no behavior changes.
- **Why a new ident**: `WHO_MAY_WRITE_WHERE` says where a builder may write, and its own tree is one such place;
  `DISK_SWEPT_BY_AGE` frees the disk; `CONFLICT_MARKERS_NEVER_STAGED` shares the hand-in and not the reason. One ident and not the
  survey's two (`HAND_IN_COMMITS_WORK_ALONE`): both rules have one reason, and a place moved from one to the other changes both.
- **Sites cited**: `builder_done.rs`, `builder_done/delta.rs` and its tests, `hand_in.rs`, `hand_in/scratch.rs` and its tests. `.gitignore`, which names
  the set-aside's places, is no file a citation is read from (`docs/process/process-idents/part-1.md`), so it carries none.
- **Corrected in passing**: `scratch.rs`'s header said the set-aside holds for a file a builder forced in; `git ls-files --others`
  does not list a staged file, so it does not. The comment and `why.md` now say so.

### T04 Approach (checklist part A)

1. **The goal, in the world.** Whoever changes what the hand-in does with a builder's scratch finds the one decision behind it.
2. **The constraints.** 528 FR-003 to FR-006; `docs/process/process-format.md`; the group's `how.md`.
3. **Where each comes from.** G: 528 request.md. O: the code, and the plan sections and commits of 468 T151, 477 T457 and 497 T13.
4. **Do they describe the world here?** Yes: each rule was read against the code and its tests on 2026-12-25.
5. **The order.** None.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done
   ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `check process-idents` green; each finding of the group's file has its outcome; the code's diff is comments alone.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: no behavior changes.

**Found and left?** none in this section's scope: the forced file above is a limit the card's `why.md` states, no case of it seen; 528
is at its task cap and takes no filing, so the report hands it to the session.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-25 -->
### T15 (the survey's group CRATE_SPLIT_BY_ITS_USERS: how a Rust crate is split was decided and no card says so)

- **Approach**: a new ident, `CRATE_SPLIT_BY_ITS_USERS`, holds the findings of its group file as the rules below, each read against its
  sources and the code first. No tool's behavior changes: documents and comments alone.
  - `users_not_lines` (09.26, 10.15): the GM's words of 2026-12-23 (RN-251) are later than the 20,000-line aim of 499 T91, so the aim
    stands in `history.md` as a GUESS taken out, not on the card.
  - `saving_outweighs_cut` (09.26, 10.15, 06.19, 08.17): the replay before a cut and after it. A cut for compile memory rests on its
    measured peak, as 494 T16's did.
  - `pieces_named` (06.19): no crate re-exports the pieces of a cut (494 T40).
  - `program_per_area` (08.16): the gate's program for each area, the same rule with programs as the users, so no second ident.
- **Weighed**: `GUARD_CRATE_NOT_DEPENDED_ON` bars one dependency by a check, whatever is cut elsewhere: the placement checklist's
  questions are both a no.
- **Cited**: `gate_program` in `scripts/gates/l7r-gate.sh`, `rust/gate/src/lib.rs` and its launcher test, shard 14 of the launcher's
  suite, `rust/gate/CLAUDE.md`, the `Cargo.toml` of the shared crates and of `comments`, and the audits of declined cuts.
- **Measured**: the declined cut of the idle handout would save 0.16% of the modeled seconds and add 275 crate builds over 949 commits, so
  it stays declined (measured 2026-12-25 (519 T35's `cuts.py` at `57fd04d501`, nothing compiled)).
- **Left**: `questions-2.md`, a site finding 09.26 names, is not cited: its question is about any guessed number, not about crates.

### T15 Approach (checklist part A)

1. **The goal, in the world.** Someone about to split a crate finds what was decided about it, and why, from the crate or the audit.
2. **The constraints.** `docs/process/process-format.md`; comments and documents alone (FR-006).
3. **Where each comes from.** G: RN-251 and the approval of the gate's split. O: the replays' records and the code.
4. **Do they describe the world here?** Yes: each rule was read against `gate_program`, its test and the manifests on 2026-12-25.
5. **The order.** Alone: no other group's file names this ident.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done
   ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The process-ident check green, each rule cited, each line of the group file with its outcome.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: the choice stood in audit records and task lines alone.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-25 -->
### T19 (the survey's group DEPENDENT_WAITS_FOR_REPAIR: a hand-in's wait on an ejected change's repair, built by 470 T36 and 494 T52, that no card states)

- **Approach**: a new ident, `docs/process/DEPENDENT_WAITS_FOR_REPAIR/`, made of the group's finding as the code stands. Its rules:
  `held_where_it_stands`, `read_from_its_base`, `nothing_passes_it`, `documents_wait_for_nothing`, `lifted_by_repair` and
  `unreverted_waits_too`. Each is cited in comments where it is carried: `lane_tier/src/snapshot/waits.rs` and `unreverted.rs`,
  `lane_batch/src/batch/chain.rs` (the same wait in a batch for `main`) and `moot_change` in `lane_dispatch/src/moot.rs`; the tests of
  each name it.
- **Why an ident of its own**: `EJECTED_COMMITS_ONE_REPAIR` says which repair takes an ejected change. Joining repairs or not does not
  weigh again what becomes of the work built on one.
- **Left to other groups**: a search's prefix run with the repair it lacks (`RED_CHARGED_TO_ITS_CAUSE`, its `absence_not_charged`), the
  carry of a cut through a repair (`LANE_CARRIED_PAST_A_STICK`) and closing a repair on evidence (`REPAIR_CLOSED_WITHOUT_BUILD`).
- **Reasons**: from the commits and task lines of 470 T36 and T64, 477 T175, 494 T52, 497 T61 and 526 T11 and T27. None is supplied.
- **Measured**: the first self-assessment run: 43 waits of a hand-in on an ejected change and 6 of a red change on its own repair since
  2026-12-03, a median of 80 minutes from the wait to `develop`, and none ejected by promotion while it waited, measured 2026-12-25 (the
  lane's log, the script in the run's `commands.txt`).
- No tool's behavior changes: comments and documents alone.

**Found and left?** none

### T19 Approach (checklist part A)

1. **The goal, in the world.** Someone about to change what waits for a repair reads what was chosen and why, in one place the code names.
2. **The constraints.** The spec's FR-002 to FR-006, `findings/how.md`, `docs/process/process-format.md`.
3. **Where each comes from.** G: the GM's request of 2026-12-24 (`request.md`); O: the format's rules, checked by `check process-idents`.
4. **Do they describe the world here?** Yes: each rule was read in the code that carries it, and each reason in its source.
5. **The order.** The files, then the citations, then the outcome in the group's file.
6. **The exits.** Green: `make builder-checks` and a CLEAR review. Red: what failed recorded and the task set down, a claim that it cannot
   be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One hand-in.
9. **Done, measured.** `check process-idents` passes, and no finding of the group is without an outcome.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: nothing is fixed.

**Performance work?** no

**Decided by a measurement?** No.

