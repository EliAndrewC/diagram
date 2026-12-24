# 526-lane-builder-followups-16 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-24 -->
### T11 (promotion held on 2026-12-24 by a repair ejected though `develop` held it)

- **Approach**: in `rust/gate/crates/lane_tier/src/snapshot/waits.rs`, a later hand-in that was ejected still answers a dependent's
  wait where no `revert` line on `staging` names it and `develop` holds it (`Logs::stands`). Read in `lane.jsonl` and
  `builder-pool.log`, 2026-12-24: 97a933c358 ejected and reverted (r711); its repair 8ee807abfa handed in and taken by `develop`;
  8ee807abfa ejected at 16:43:49Z with no revert, "develop holds it"; at 16:52:59Z a hand-in built on 97a933c358 waits on r711; lifted by
  `make repair-moot C=` at 17:21:56Z.

### T11 Approach (checklist part A)

1. **The goal, in the world.** A hand-in waits only while the work it was built on is missing from the branch.
2. **The constraints.** An eject never reverts what `develop` holds (`land_carry/src/eject_revert/develop.rs`); a dependent is never
   charged for its dependency's absence (`waits.rs`'s head comment).
3. **Where each comes from.** O: the log lines above.
4. **Do they describe the world here?** Yes: the sequence is read from the live logs.
5. **The cause.** `later()` dropped every ejected hand-in, taking "ejected" for "taken out". That holds only where the eject made a
   revert; since an eject fixes on top what `develop` holds, an ejected change can stand.
6. **The exits.** Green: the new test, `a_repair_ejected_but_never_reverted_answers_once_develop_holds_it`, drives the tier through
   every case of the rule. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The rule.** Ejected and reverted: answers nothing, as before. Ejected, not reverted, `develop` lacks it: answers nothing, since a
   prefix short of it lacks the work; the snapshot before the dependent carries it to `develop`, or `unreverted.rs` holds the chain for
   its mend. Ejected, not reverted, on `develop`: answers. The two older conditions stay (the snapshot's tip holds the repair, X's revert
   does not).
8. **The other sites sharing the cause.** Every reader of a repair in `lane_tier` that drops an ejected one was read. `repaired` (same
   file), `carry.rs`'s `repair_after` and `unreverted.rs`'s `answer` look for a repair on the chain, `develop` exclusive, so one `develop`
   holds is never among them and they keep the plain test; `red/stands.rs` asks for a hand-in past the snapshot, `red/fixed.rs` for a
   mend of the red itself, which an ejected one is not. `first.rs` and `red.rs`'s charge ask through `waits.rs` and take the fix.
9. **The search smell.** None.
10. **The budget.** One landing.
11. **Before any fix.** `develop` stands still for every hand-in behind the wait until a person answers it by hand.

**Found and left?**

- Where a repair keyed `main r<n>` is itself ejected and mended by one keyed `main r<m>`, the second answers no dependent of the first
  change, which waits until `make repair-moot`. Not fixed here: another cause (the next repair is never looked up, whatever became of the
  first), and the bisection's `repaired` needs its own rule for it, while this task blocks. Filed as T27; lands before T12.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T30 (the round arbiter's accept in 524 T45's close-out orders these passages of why.md put right)

- **Approach**: documents alone, `docs/process/RESEARCH_CLAIMS_CHECKED/why.md`. (1) `every_decision_claimed` says that the push refuses a claim out of form, and names the fault of the code 526 T28 holds: `delta_form_problems` drops a malformed module-level claim, so the push passes it where each of the file's units still holds a claim. (2) `known_drift_recorded` says both sides of the accepted drift's case, cites the approved proposal that lists each drift naming its open task, and says no source gives a reason for asking the record of an accepted one. No rule changes.

### T30 Approach (checklist part A)

1. **The goal, in the world.** A reader of the page is told what the push does, and which boundary has no sourced reason.
2. **The constraints.** `docs/process/process-format.md`; no task id in why.md; the code is 526 T28's.
3. **Where each comes from.** O: the closing format verdict, `report.rs` `coverage` and `delta_form_problems`, `carry.rs` `known_drifts` and `gate`; G: 430's request, item 6, as he approved it.
4. **Do they describe the world here?** Yes: each function read in this tree, 2026-12-24.
5. **The order.** n/a.
6. **The exits.** Green: `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both passages read against the code and the sources.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks two rules of the format check: `old_rules_kept` and `scope_and_reason`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T30 Filing checklist (in place of the plan review)

1. **Every figure the line names.** no figures: two passages, each corrected in why.md
2. **The population and the share sampled.** no figures: both findings of the closing format run (524-T45-format-close.md in the git common dir's l7r-close-out) are named; read for the work: carry.rs known_drifts, report.rs delta_form_problems, and the sources history.md cites
3. **What it must run before.** nothing waits for it, and it waits for nothing
4. **What is left and where filed.** Nothing left.

<!-- plan-archive: archived 2026-12-24 -->
### T12 (develop's kept tools were built again for changes no tool is compiled from)

- **Approach**: whether a move of develop changes a tool is decided on cargo's own list of the files the three programs were compiled from,
  not on every file under `rust/gate` and `rust/guard`.
  - **The cause**: 516 T51's shortcut (`TOOLS_QUIET` in `scripts/hooks/lib/tool-source.sh`) leaves out changes of `//` comments, in any file.
    A test file, or a crate only tests use, is still compared, so one line in it owes a build of all three programs. The store beside it
    (`tool-store.sh`) leaves test files out of its key but not comments, so a move holding both misses both.
  - **The rule**: a build of develop keeps `compiled` beside its programs, the union of the three `.d` lists cargo writes. The new
    `tools_quiet` drops a changed file that is not on the list, and asks 516 T51's comment compare of the rest. A
    file still changed is compared once more without the test module that closes it (`tools_untested`). `Cargo.toml`, `Cargo.lock`,
    `build.rs`, the toolchain file and `.cargo/` always count, since no list names them all.
  - **Why it is safe**: a file new to the programs is on no list, but the `mod` line, `include_str!` or manifest line that brings it in is
    itself a change of a file that counts. The repository has no build script and no procedural macro (`git ls-files`, 2026-12-24).
  - **Why not by name**: a file is test-only by its `mod` line's `cfg`, not by its name (`rust/gate/crates/core/src/build.rs`, `runs_in`).
    The lists decide it exactly, and take in `held_git`, `testkit` and notes with no rule for each.
  - **A build taken over** (`tools_adopt`) takes the list with it: no line that brings a file in moved. Where one of the three lists cannot be
    read, none is kept, and every file counts as it does today.
  - **Every site of the cause** (observed 2026-12-24, method: `git grep TOOLS_QUIET`): changed are the refresh's `tools_adopt` and
    `tools_alike`, and every compare of a tree with a kept build: `tools_same`, `tools_same_at`, `tools_beside` and the one in `tools_older`
    of the filing's own files. Left are `tools_unedited` and the other in `tools_older`, which compare a tree with its own HEAD or HEAD with
    a branch: a list is sound only where one side is the build it came from. There a file brought in by a `mod` line committed since the
    build is on no list, and an edit of it would be missed.
  - **Measured**, 2026-12-24, by replaying develop's builds in the tools' `build.log` from 2026-12-23T06:30Z to 2026-12-24T18:30Z with
    today's list: 120 built a move of the tool sources. 24 of them changed no program: 14 by comments alone, all before 516 T51 landed
    at 2026-12-23T17:17Z, 9 by files no tool is compiled from, 7 of them after it, and 1 by a closing test module. Six of those 7 have a build time in the event log,
    766 s together, measured 2026-12-24 (its `tool-build` Phase lines), so this saves about 12 minutes a day, measured 2026-12-24 (766 s
    over 25 hours). The task line's 82 counts the window before 516 T51 too.
  - **Tests written inside a compiled file**: the `#[cfg(test)] mod <name> { ... }` that is the file's last item is left out of the compare.
  - **What still counts, each because a kept build could otherwise answer for another program**: a `mod tests;` line, since the rule rests
    on every changed `mod` line counting; a test-only dependency, since no list names what a manifest changes; and a test item with code
    after it, since the same lines can stand inside a string literal of the program, and lines alone do not say where an item ends. As
    the file's last item it cannot be inside a literal, whose end would follow it.
  - **Fixed here**: `test-l7r-gate.10.sh` was red on develop, since the command `word-origin` stood on neither of its two lists. It reads
    git's history and gives no verdict, so `tools_older_key` names it beside `find`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: no map code | - | - | - | - |


### T12 Approach (checklist part A)

1. **The goal, in the world.** A move of develop that changes no tool costs no tool build.
2. **The constraints.** A verdict comes from the code it judges (451 T41): a kept build answers only where its programs are the tree's.
3. **Where each comes from.** O: the replay above; G: the GM on comment-only changes, 2026-12-23 (516 T51).
4. **Do they describe the world here?** Yes: the lists are those of the builds in the tools' store, 2026-12-24.
5. **The order.** Before T23, which changes when a new build is waited for, not whether there is one.
6. **The exits.** Green: the cases of `test-l7r-gate.5.sh` 10c and `test-l7r-gate.6.sh`. Red: what
   failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `build.log` says `changes no line a tool is built from` for a move of test files alone.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: 7 builds in the day after 516 T51 gave the programs that stood.

**Found and left?** none

**Performance work?** yes: the wait for the tools' build. Not engine speed, so no checklist.

**Decided by a measurement?** yes, adopted: `docs/process/audits/build-slot/part-8.md`, "A tool is compared by the files it is compiled from (526 T12)".
<!-- plan-archive: archived 2026-12-24 -->
### T27 (the repair of an ejected repair answers no wait on the first change; found in the code by T11)

- **Approach**: one walk of the later hand-ins that may repair an ejected change, `rust/gate/crates/lane_tier/src/snapshot/later.rs`,
  goes on from a hand-in ejected in its turn to those answering its own repair; the wait, the bisection's prefixes (`waits.rs`) and the
  carry of a cut (`carry.rs`) all read it.

### T27 Approach (checklist part A)

1. **The goal, in the world.** A hand-in waits only while the work it was built on is missing from the branch.
2. **The constraints.** T11's rule stands (an ejected repair never reverted, on `develop`, answers). A dependent is never charged for
   its dependency's absence, so an ejected and reverted repair still answers nothing by itself.
3. **Where each comes from.** O: `lane.jsonl` and `builder-pool.log`, 2026-12-24, each repair's `done` line joined to its commit's last
   `eject` line. Four repairs keyed `main r<n>` were ejected: r602 mended by a hand-in keyed `main r603`, r674 by one of the tasks r673
   names, r326 and r711 with their next repairs, r329 and r712, answered moot. No wait on one was observed.
4. **Do they describe the world here?** Yes: read from the live logs.
5. **The cause.** `later()` looked up one repair, the one the first change's ejection filed. A repair keyed `main r<n>` owns no task, so
   the repair of that repair shares nothing with the first change, and nothing looked for it.
6. **The exits.** Green: the tests of `tests/later.rs` (a chain of three, a refused link, an unshared task, a joined entry), of
   `tests/waits.rs` (the wait lifted and the prefix run with the second repair; a moot by repair and by change) and of `tests/carry.rs`
   (the cut carried through the mend). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The rule.** From the first change: hand-ins sharing a task of it or answering its repair. From each of those that was ejected:
   hand-ins answering its own repair, and so on, each once. Its tasks are not followed, since a task the first change lacks is no repair
   of it. A hand-in answers a change only where that change's revert does not hold it (the older test, now asked of each link).
8. **A moot further on.** An ejected repair whose own repair, or itself, was answered moot answers the wait, as a moot of the first
   repair does: both real cases (r329 "already built", r712 "mended on staging") had the work back, and no further repair comes to lift
   the wait otherwise.
9. **The other sites sharing the cause.** Every reader of `repair_of` and `ejected` in `lane_tier`, and of `repair_of` in the lane and
   land crates, was looked at. `waits.rs`'s `answered` and `repaired` and `carry.rs`'s `repair_after` share it and take the walk; the
   carry had also read hand-ins alone, so a repair keyed `main r<n>` never carried it, and now does. `unreverted.rs`'s `answer` follows
   the next repair already. `red/fixed.rs`, `red/stands.rs` and `red/hand_ins.rs` ask for a mend of one red or merge, not for work put
   back. `lane_base`'s `Repaired` reads an ejected answer as an answer, so it holds nothing up.
10. **The search smell.** None.
11. **The budget.** One landing.
12. **Before any fix.** `develop` stands still behind the wait until a person answers it by hand, with the work already on `staging`.

**Found and left?**

- A red change fixed on top stands for ever where its repair's own repair was answered moot. Not fixed here: another reader and another
  question (`unreverted.rs` finds the next repair and never asks its moot), which also decides when `mended.rs` runs the chain again.
  Filed as T34; lands before T12.
- A bisection prefix lacking an ejected repair never reverted and the mend on top of it runs with the mend alone, which can then be
  charged. Not fixed here: the bisection applies one commit a repair, and it does so today for `unreverted.rs`'s repairs.
  Filed as T35; lands before T12.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T36 (524 T51's close-out left the format findings history_on_change and scope_and_reason, accepted by the arbiter)

- **Approach**: documents alone, in `docs/process/REVIEW_ON_GREEN_GATE/`. The card's `red_voids` says what `SCOPE=change`
  marks; `history.md` gains the entry for 451 T199, commit 22eb592bad; `why.md` says why such a verdict is kept as given is unexplained.
  Read 2026-12-24 with `git show 22eb592bad`: `scoped.rs` opens there with `gate != "red"` in the test of a clean round and the
  verdict written as given; neither its message nor 451 T199's plan section gives a reason for either.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the three texts | n/a - no code | n/a | none | n/a |

### T36 Approach (checklist part A)

1. **The goal, in the world.** No map changes. A reader of the decision finds what the exception is, where it came from and that its reason is not recorded.
2. **The constraints.** `docs/process/process-format.md`; the arbiter's accept `ask:REVIEW_ON_GREEN_GATE-format-close`: no origin or reason written that no source gives.
3. **Where each comes from.** O: the commit, the plan section and the code as it stands.
4. **Do they describe the world here?** Yes: `record` in `scoped.rs` read today still does what the commit did.
5. **The order.** Nothing waits for it.
6. **The exits.** Green: `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The entry names the task and commit, and the ident checks pass.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The format findings named in the heading.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T36 Filing checklist (in place of the plan review)

1. **Every figure the line names.** no figure; the commit and reason come from git log of rust/gate/crates/reviews/src/reviews/prereq/scoped.rs
2. **The population and the share sampled.** the one exception, SCOPE=change on a red gate
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** Nothing left.

