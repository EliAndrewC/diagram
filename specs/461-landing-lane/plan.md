# Implementation Plan: the landing lane - a thin coordinator, builders that hand in ready work, a merge queue of its own

**Branch**: none (main, in the session clone `diagram-backlog`) | **Date**: 2026-11-27 | **Spec**: `specs/461-landing-lane/spec.md`

**Input**: `spec.md` (FAITHFUL at round 5), `request.md` (the GM's words and the sketch he called "very sensible"),
`research.md` (R1 the reuse decision FR-009 asks for, R2 the code as it stands, R3 the baseline), `data-model.md`,
`quickstart.md`, `contracts/lane-cli.md`.

## Summary

The night of 2026-11-27 measured integration, not building, as the bottleneck: the coordinating session carried 93 commits,
ran 50 landing attempts in its own clone (18 landed), resolved 15 conflicts and repaired every red gate in its own turns, its
context growing about 100k tokens an hour (spec, Why). This plan moves integration out of the coordinator in three parts, each
usable on its own:

1. **The hand-in** (US2, FR-002): `make builder-done` applies the builder's work onto current `origin/main` with the carry's own
   merge rules and runs the landing's first pass there, in the builder's tree, before it commits. No coverage.
2. **The lane** (US3, FR-003, FR-005): a detached runner in a worktree of its own takes the hand-ins in order, runs the existing
   `make land` there, pushes, and wakes the coordinator once a batch with one status line.
3. **The red batch** (US4, US5, FR-004): attribution from the gate's own record first, halving only where it names no change; the
   failing change ejected and returned as a repair entry a FRESH builder takes; the rest landed.

Nothing outside is taken whole: every candidate's merge queue is a rule we borrow (R1). The runner reuses this project's own
detached-runner pattern; the wake-up is Claude Code's background command.

## Technical Context

**Language/Version**: Rust (the workspace's pinned toolchain, `rust/Cargo.toml`), bash for the Makefile and `sync-with-main.sh`.

**Primary Dependencies**: the gate's crates - `land` (the landing, `carry.rs`), `task` (`builder_done.rs`, `builder_tree.rs`,
`builder_queue.rs`), `tree` (`state.rs`'s tripwire), `measure` (`preflight.rs`), the guard's `shared::builder_queue`. One new
crate, `rust/gate/crates/lane/`. No outside dependency is added.

**Storage**: files in the clone's git common directory: `l7r-lane/lane.jsonl` (the lane's log), `l7r-lane/attempts/` (one
output file per gate attempt), `l7r-lane/repairs.jsonl` (repair entries), `l7r-lane/read-mark` (the coordinator's place), the
done refs `refs/l7r/done/*` as today and the hand-in's scratch refs `refs/l7r/hand-in/*`. Shapes: `data-model.md`.

**Testing**: each crate's own tests at 100% line coverage (`make rust-test CRATE=...`), red first; the guard's hook suites
(`tests/hooks/test-gate-write-hooks.sh`); an end-to-end test of hand-in, lane batch, red, eject and land on a scratch clone with a
local bare `origin` (the land crate's `carry/tests.rs` already builds such a world).

**Target Platform**: the Linux container the sessions run in.

**Project Type**: the project's own tooling (gate binary, Makefile targets).

**Performance Goals**: the spec's Success measure, over a like window (FR-010) against the night: landed tasks per hour of
builder work at least the night's, read beside task size (FR-007); the cross-blocking row no higher than 32.3 minutes over 130 (measured 2026-11-27 (make task-time, spec-fidelity's re-run))
tasks; total tokens per landed task no higher (FR-006).

**Constraints**: no history rewritten (no `git rebase`, amend, squash or force push: the "rebase" of FR-002 is a new application
of the builder's diff, D3); every change lands through today's gate and push checks (FR-008); the push's lock and route
unchanged (FR-003); a builder runs no coverage (`docs/process-decisions.md`, REVERSED 2026-11-26); no builder is kept past its
report (451 T308).

**Scale/Scope**: one session, three builders (`L7R_BUILDERS` = 3), about 130 tasks a 12-hour window (R3). Several sessions
sharing builders is feature 459, out of scope.

**Single-artifact target**: N/A - no generator change; nothing draws a map. The two-step rule's analogue here is phase 2's: the
lane is proven on one batch of the feature's own tasks before it is the route for every landing (phase 4).

**Performance bookends**: N/A - no engine stage with a work budget is touched (`make work-budget` counts the hamlet stages).
The lane's own costs are the FR-006 and FR-007 measurement (D12), taken before (R3) and after (phase 5).

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XI**: N/A - no pool content, no setting prose, no kanji.
- **IV, V**: PASS - no SOURCE block is added or moved; the GM's words stay in `request.md`'s blocks, which this plan quotes and no
  task edits.
- **VI**: PASS - every phase names its verification (each phase's "Verify" line below): the changed crates' tests red first, the
  guard suites for a guard, `make land`'s gate at each landing, the end-to-end scratch-clone test, and for phases 2 and 3 a real
  batch of this feature's own tasks through the lane, its lane log read.
- **X**: PASS, with the file-scale plan of D15: new code owes 100% (the project's CONVENTION) of its lines from its own tests; no function past 100 lines; (100% the project's CONVENTION; file lengths measured 2026-11-27 (wc -l))
  `land.rs` (873 lines), `land/tests.rs` (908) and the shared `builder_queue.rs` (915) gain no more than a dispatch arm, new code
  going to new files; `carry.rs` (661) gains the no-commit form only. Every knob is a named constant or variable with its label
  (`make tunables` does not walk the tooling crates, so each is recorded beside its rule, as 451 D14 did).
- **XII**: N/A - nothing a generator asserts about the world; every task is `research: rendering`. Each tooling decision below is
  labeled (measured / convention / GUESS knob / the easier route).
- **XIII**: PASS - the baseline before the first edit, in a detached worktree (`git worktree add --detach`): `make rust-test
  CRATE="rust/gate/crates/land rust/gate/crates/task rust/gate/crates/tree rust/guard"` and `make hooks-test HOOKS_ALL=1`, its
  counts recorded in phase 1's first task. The process baseline is R3. What each change is held to: its tests, its callers (the
  coordinator's commands, `make task-time`'s readers of the landing's Phase and `end` lines, which the lane's `make land` still
  writes), the guard suites; a different landing log is not a regression.
- **XIV**: PASS - found while reading: the `land` help text and the gate's line still say the changed modules' coverage runs
  (R2), fixed in phase 0; the night's lost causes (attempts overwriting one log) are fixed by the attempt files (D8).
- **XV**: PASS - each phase is usable alone, so a blocked phase does not stop the ones before it.
- **XVI**: PASS, with three readings named for spec-fidelity's plan review: (a) D7 routes US5's "fresh agent dispatched for that
  batch" through the coordinator's dispatch - a repair entry a fresh builder takes, or the round arbiter on the lane's bundle -
  never an agent the lane launches, for every wake whose work is integration (D7's table); (b) D6 keys the red-gate tripwire inside
  the lane by TASK: it fires on a task's second pinned red (a repair's hand-in red again, one task ejected twice) and stays quiet
  only on a halving's own steps, which pin no task; (c) D3 reads
  FR-002's "rebases" as applying the builder's diff onto `origin/main` with the carry's rules, because the project forbids
  `git rebase`. Each is the literal ask under a constraint the GM set; none drops a requirement.
- **XVII**: N/A - no README.
- **XVIII**: PASS - each new refusal (the hand-in's first pass, the handout's unpushed-filing refusal D13, `make land` outside the
  lane tree D11, the Stop rule that keeps the wake-up armed D9) ships with a test that fails when the refusal is deleted, and the gate runs it.
- **XIX**: N/A - nothing placed on a map.

## Design decisions

Each: the decision, why, its label, the alternatives priced.

### D1 - the lane's tree: the existing landing worktree, adopted into the pool as the lane's reserved tree

**Decision.** The lane runs in `<clone>-land`, the persistent worktree `land-alone.sh` lands in today, joined to the builder pool
by `make builder-tree-adopt` under a reserved holder `lane` that no handout takes and the pool's cap (`L7R_BUILDER_POOL`, 4) does
not count. The tree is the tool's: nobody's work lives there, and the lane brings it to `origin/main` at each batch's start
(`land-alone.sh` step 4's rule, kept). Knob `L7R_LANE_TREE` names another tree.

**Why.** The spec leaves it to the plan (b1 or a tree of its own). Three candidates, priced:

| tree | cache for a gate | pool | cost |
|---|---|---|---|
| `<clone>-land`, adopted | its own target directory, 39 GB (measured 2026-11-27 (du)), built by past landings' gates (coverage builds included); its warmth against today's main unmeasured | adopted as is (a rename chills a cache, 0.1 s to 66 s, Makefile's adopt help, measured 2026-11-26) | keeps the cache 451 T525 would have had the sweep take once land-alone retired; that cache is needed by whatever tree gates (sizes in the paragraph below and T525's line) |
| b1 | 16 GB of test builds and lint only: builders run no coverage (two tiers), so a gate's coverage build starts cold there | already a pool tree | takes the fourth pool slot: a fourth builder needs the cap raised (measured 2026-11-27 (du)) |
| a new tree | cold: 14 to 30 minutes for a first full check (`docs/process-decisions.md`, "Two code builders at once") | made by the pool | a third cache on disk (measured 2026-11-26 (docs/process-decisions.md, two builders)) |

The sizes and the tree's existence: `git worktree list` holds `/diagram/.clones/diagram-backlog-land`, and the target directories
under `~/.cache/l7r-cargo-target/` are 39 GB (`-land`), 16 GB (`-b1`) and 104 GB (the clone's own) (observed 2026-11-27, method:
`git worktree list` and `du -sh ~/.cache/l7r-cargo-target/*`). The adopted tree is the easier route: the tree, its cache and the
pool's mechanics all exist. Label: the easier route, a knob.

**The worktree stays, and 451 T525 is answered by it.** 451 T525 has the `-land` worktree removed when land-alone retires, so the
sweep's dead-tree rule takes its cache, `~/.cache/l7r-cargo-target/diagram-backlog-land` (39 GiB, about 10 GiB after T515's prune,
observed 2026-11-27, method: 451 T520's `dev/measurements/2026-11-27/t520-cache-working-set/results.md`, as T525's line cites).
Under this feature the worktree is NOT removed: it stays as the lane's tree, and its cache is the lane's warm cache, built from
then on by the lane's gates. A live tree is not a dead one, so the sweep's rule never takes it. T525's removal is replaced by
this decision, not taken over (the spec's takeover list does not name it); phase 4, which retires land-alone, closes T525 in 451
with a pointer here (D11).
The measurement that could move it: the lane's first gate minutes in phase 2 against b1's, the cache sizes from `make
builder-trees`. The clone's own target directory, where every gate ran until now, stops being a gate's cache once the lane is
the route; whether to drop it is measured then (D11), not assumed.

### D2 - what drives the lane: a detached runner of our own, `l7r-gate lane --work`

**Decision.** A new crate `rust/gate/crates/lane/` and the commands of `contracts/lane-cli.md`. `make lane-start` (and every
hand-in, idempotently) starts ONE detached process per clone - `l7r-gate lane --work`, in a session and process group of its
own, as `make page-session`'s runner starts `page-session --work` - holding `l7r-lane/lane.lock` with `flock` so a second start
is a no-op that says the first's pid. Its loop: wait for a hand-in, form a batch (D5), run it (D6), log every transition (D8),
write the coordinator's status line (D9). It stops after `LANE_IDLE_S` = 3600 s with no hand-in (GUESS knob: a stopped runner
costs one restart at the next hand-in, a running idle one a sleeping process) and on `make lane-stop`. It is restartable: its state
is the refs and its log, never a memory (data-model.md, "Recovery").

**Why.** Each step of the lane is a shell command (`git`, `make land`), and the spec asks for it "driven by tooling rather than
the coordinator's turns" (US3). Label: convention (this project's runner pattern). Alternatives priced (R1): the Workflow tool -
"No direct filesystem or shell access from the workflow itself", so every step would be an agent's turn, and "the run doesn't
continue on its own" when the session is backgrounded; a loop the coordinator starts - its turns, which US3's acceptance forbids
("no coordinator turn between the hand-ins and the push"); Gas Town's Refinery - a standing tmux-hosted agent (US5 rules out a
standing integrator). The stall watchdog (`stall_watchdog_hooks`) learns the runner's argv as it knows the page session's.

### D3 - the hand-in's "rebase": the builder's diff applied onto `origin/main` with the carry's rules, then the first pass, then the commit

**Decision.** `make builder-done` becomes `l7r-gate land --hand-in` (the land crate, `land/hand_in.rs`), which, in the builder's
pool tree:

1. asks today's refusals (`builder_done::unready`, in process: `land` builds on `task`);
2. commits the work as a SCRATCH commit on the tree's base, kept at `refs/l7r/hand-in/<feature>-<task>` (deleted at step 6);
3. `git fetch origin`, detaches the tree at `origin/main` and applies the scratch commit there with `carry.rs`'s rules in a new
   NO-COMMIT form (`git cherry-pick -n`; plan.md by section, tasks.md by box, request.md by dated section, the `.jsonl` records,
   prose by words). Where the carry stops on a conflict, the tree is left with it and the refusal names the files; the builder
   resolves them and runs `make builder-done` again, which sees the scratch ref and resumes at step 4;
4. runs the landing's first pass in its hand-in form (D4) over the tree as it now stands; a refusal prints every reason with its
   fixing command and nothing is committed;
5. commits the tree (parent `origin/main`), keeps it at the done ref, logs the `done` line with `"handed_in": true` (data-model),
   releases the tree, starts the lane if none runs (D2);
6. deletes the scratch ref and prints the next dispatch (the queue's, as today) and `handed in to the lane` in place of today's
   `make land` line.

**The base by phase** (`HAND_IN_BASE`, a knob): in phase 1 the coordinator still carries into its clone, so the clone's HEAD is
where work lands and is ahead of `origin/main` for the length of every staged batch; the hand-in applies onto the clone's HEAD
then (`clone`). From phase 2, when landings leave the clone, it is `origin/main` (`origin`) and D13 starts with it. Applying onto
`origin/main` in phase 1 would build on a main without the staged work the tree was handed out on, and D13 in phase 1 would
refuse every handout while a batch stood staged.

**The no-commit form's own verified end.** `carry.rs`'s verified end asks "nothing staged" (its doc, R2), which a no-commit apply
contradicts by design; the form ends verified on nothing in progress, nothing unmerged and each non-spec file of the scratch
commit present in the working tree. To confirm in phase 1's first task, with a test.

**Why.** FR-002 asks for the rebase, the first pass, then the commit, in that order, and for a refusal to name its fix. Label: the
literal order, under the no-rewrite rule. Which main, from phase 2: `origin/main` after a fetch, the "current main" of FR-002 and Zuul's "tip of
the branch exactly as it is going to be merged" (R1). Alternatives priced: `git rebase` (forbidden: rewrites history); a `git
stash` and pop (loses the carry's merge rules, which resolved most of the night's 15 conflicts); the lane's tip as the base (a
hand-in would build on work the lane may yet eject); the clone's HEAD (today's, holding the coordinator's unpushed filings, D13).
Cost moved to the builder: one fetch, one carry and the first pass - the push's table alone took 7.01 to 14.27 s (R2) - and its
conflict turns, which were the coordinator's (FR-006 counts them where they land).

### D4 - the first pass at hand-in: what a builder can answer is asked; what is the lane's is not

**Decision.** `cheap_refusals` takes a mode. In the hand-in mode it reads the delta as the working tree against `origin/main` (measured 2026-11-27 (reading the code))
(`git diff --name-only origin/main`, not `origin/main...HEAD`), writes its records into the tree uncommitted, so step 5 commits
them with the work, and asks:

| asked at hand-in (the builder's to answer) | not asked at hand-in (the lane's, asked again when it lands) |
|---|---|
| each task's tick check, `landed=false` (plan review owed, audit entry, ledger row, the GM's words), the phase checklist, open claims, the named files (451 T294) | another writer's changes (`writer_refusal`): the tree is the builder's own |
| the stale coverage-exempt entry; the ledger rows owed | the mark's hold (`ready.rs`): another task's start is the lane's ordering |
| `review-gate.sh`, `plan-gate.sh`, `entry-gate.sh` | the red-gate tripwire (`arbiter gate-held`): a process stop, never a builder's |
| `claims-gate.sh`, with an owed claim with no check in flight a refusal naming the bundle to dispatch | a claims round in flight: the lane's landing waits on it, as today (`claims_wait.rs`); whether `claims::flight_live`, which `in_flight` asks of the tree's root, sees a round dispatched from a builder's tree when asked from the lane's is to confirm in phase 1's first task |
| the push's table (`push-checks --every`): file size, pointers, spec lint, make-targets page | the gate's stamp rows (they need the gate) |

No coverage runs (FR-002; the first pass holds none, R2). **Why.** The night's 19 refusals before a gate were plan review owed 6,
audit entry 5, tripwire 4, ledger row 3, unclear 2 (spec): all but the tripwire are in the left column. Label: measured (the
night's refusal kinds), the split by who can answer. Alternative priced: the whole first pass unchanged in the builder's tree -
refused there by `writer_refusal` and the hold for reasons no builder can cure.

### D5 - when the lane starts a batch, and what it holds (FR-004, 451 T415)

**Decision.** The lane starts a batch as soon as it is idle and a hand-in waits, after `LANE_WAIT_S` = 0 s (a GUESS knob). A batch
is the oldest waiting hand-in plus the waiting hand-ins of the same feature that come straight after it in hand-in order (FR-003's
"in order"): the run ends at the first waiting hand-in of another feature, or at one D14 holds behind an open batch, or at
`LANE_MAX` = 6 changes (a GUESS knob), whichever comes first. A same-feature hand-in that comes after another feature's is NOT
pulled forward: it waits for its own turn, so no hand-in lands ahead of an older one it was not batched with. One feature a batch,
because `make land` takes one `F=`. A repair's hand-in is ordered by its own hand-in time. This replaces T415's printed `make land`
line: the lane runs it. Label: the literal order, the cut at a held hand-in the easier route.

**Why.** The spec seeds the knob from trial 458's finding, and trial 458 has none yet (not read before 2026-11-28; its spec says
the pipeline ran rolling, so the gate ran "when a few tasks stood staged"). So both are GUESS knobs, seeded: 6 is the two-tier
threshold's ceiling of "about six tasks" (`docs/process-decisions.md`), and an immediate start is the trial's "stronger
version" (a continuous gate whose batch is whatever arrived while the last ran), which a lane of its own makes free. Mergify's (Mergify's documented default, CONVENTION)
default 30 s wait was priced: with a gate of minutes, hand-ins gather behind a running batch anyway. The night's reading - smaller
batches landed on the first or second try after 10:00Z, the 63-task batch took 14 attempts - argues for the cap. Trial 458's
verdict resets both; the lane log gives it the batch sizes it asks for.

### D6 - a red batch: attribute, else halve; eject; land the rest (US4)

**Decision.**

1. **Each attempt's output is its own file** (`l7r-lane/attempts/<batch>-<n>.log`), never overwritten.
2. **Attribution from the gate's own record**: the red `test`, `lint`, `cover-build`, `cover-run` and `build` Phase lines in the
   attempt's span name their `crates` (R2); a red hook suite is named in the attempt's output (`test-<name>-hooks.sh`); a red
   first-pass row names its file. Each red unit maps to the batch changes whose delta touches it: a crate by its directory, a suite
   by its own file and its guard's sources (`rust/guard/src/guards/<name>_hooks*`), a row by its file. One candidate: it is
   ejected and the rest runs again. Several: the halving runs over those candidates only, the others riding with the first half.
   None (a red the record does not place: a test that fails only beside other crates' tests): the halving runs over the batch.
3. **The halving, landing as it goes.** The candidates in hand-in order; the first half runs as a batch of its own. A green half
   is pushed at once: it was gated exactly as it lands, on the main it lands on (Zuul's rule, R1). A red half is halved again. When
   every change but one has landed green, the one left is ejected without a run of its own: everything else in the red batch is
   on main, so the red belonged to it alone or to its meeting with them, and its repair builder's hand-in re-tests it on that main.
4. **The tripwire inside the lane, keyed by TASK.** Inside the lane the tripwire still fires on repeated reds on the same work, and
   stays quiet only on a halving's own steps. A red counts against a task only when the lane PINS it there: the task is ejected
   red-attributed (`why` `red`), ejected after its own one-change red run in a halving (`why` `red`: that run's red is its alone),
   left last after a halving (`inferred`), or ejected with its whole batch in phase 2 (`unplaced`). A red half of two changes or
   more pins on nobody, so the red runs in a row of one halving count nothing until a change is ejected; each batch ejects a task at
   most once. The lane
   fires the tripwire at the moment of a task's SECOND pin, read from the earlier `eject` lines of `lane.jsonl` for that task, any
   batch (a repair's hand-in carries the task's id, so its red is the same task's): a repair's hand-in red again, or one task
   ejected from two batches. It then files no second repair: the batch stops, `make arbiter-ask SUBJECT=lane-<task>` is run by the
   lane with the two attempt files as its `FILES`, and the coordinator is owed one line (D7's table). A conflict ejection
   (`conflict`) is not a red and pins nothing. Each lane attempt runs `make land` with `L7R_LANE_BATCH` = the batch's id. The
   variable alone stands nothing down: `tree/state.rs`'s `second_red_gate` leaves a run to the lane's rule above only when the run
   is in the lane's tree (`L7R_LANE_TREE`) AND its batch id names a batch open in `lane.jsonl` (a `batch` line with no `landed` or
   `stop` after it), or the run was started by the runner holding `l7r-lane/lane.lock` (its pid the lock's holder or a child of
   it). A run outside the lane meets `second_red_gate` exactly as today, the variable set or not, so a by-hand `make land` with
   `L7R_LANE_BATCH` exported is no unrecorded escape (FR-008); the recorded escapes stay the arbiter's, as today. Label: the
   reviewer's reading of the tripwire (repeated reds on the same work), the pin rule the easier route. The tripwire keyed by change
   set was priced and dropped: a halving runs smaller subsets, the rest after an ejection is a new set, and a repair's hand-in has a
   new sha, so a set never comes back and the tripwire could never fire in the lane.
5. **No retry of a flake** (`LANE_RETRY` = 0, GUESS knob; Gas Town's `retry_flaky_tests` priced): a flake costs one halving step.

Runs after the batch's first red run, one bad change, the last survivors' gate counted (FR-008: nothing pushes ungated):

| n | where the bad change is | runs (sets run) | US4's bound ceil(log2 n) + 1 |
|---|---|---|---|
| any | attributed by the record | 1 (the rest) | - |
| 4 | first half [A B] | 3: [A B] red, [A] green, [C D] green; B ejected | 3 |
| 4 | second half [C D] | 2: [A B] green, [C] green; D ejected (or [C] red: C ejected, [D] green, 3) | 3 |
| 6 | first half [A B C] | 4: [A B C] red, [A] green, [B] green, [D E F] green; C ejected | 4 |
| 6 | second half [D E F] | 3 or 4: [A B C] green, [D] green, [E] green, F ejected; or [E] red, [F] green | 4 |

**Why.** US4 and FR-004, literally: "first by the gate's own report ... by bisection only where that names none". Label: borrowed
rule (bors, Gas Town, R1); the attribution map is the easier route. A re-run of a subset costs less than a whole gate because a
crate's kept result is reused where its key did not move (`rust/gate/CLAUDE.md`); each run's minutes go on the lane log, so the
cost is measured, not assumed. Alternatives priced: GitHub's remove-and-retest of the one failing PR (needs attribution, which is
step 2); a separate run of each change (n runs where halving needs about log2 n); the tripwire unchanged (the second step of any
halving would stop the lane), or an `ARBITER_OK` on every lane run (an escape on every run teaches every run to escape).

**By phase.** Attribution (step 2) and the tripwire by task (step 4) come in phase 2, with the lane itself: in phase 2 an
attributed red ejects its change and runs the rest, and a red the record cannot place ejects the WHOLE batch as one repair entry
naming every change (so no batch is formed again from the same hand-ins, and each of its tasks takes one pin). A repair whose
hand-in is red again pins its task a second time and fires the tripwire, so the tripwire is live from phase 2. The halving (step 3)
comes in phase 3 and replaces that whole-batch ejection.

### D7 - the repair: a queue entry a fresh builder takes (US4, US5)

**Decision.** An ejected change becomes a repair entry in `l7r-lane/repairs.jsonl`: its task, kind `fix`, the ejected done
commit, why (the attempt file, the red units, or the carry's conflict), and its batch. `make queue` and `make builder-next` read
these entries before `queue.txt`'s (`builder_queue/repairs.rs`, a new module of the shared queue), so the next free tree goes to
a repair first (`LANE_REPAIR_FIRST` = 1, a knob). The repair's `make builder-brief` carries the task's plan section, the ejected
commit and the attempt file's path (T308's rule: what a successor needs is durable when a builder ends). Its handout applies the
ejected commit onto `origin/main` without committing (D3's no-commit carry), so the fix is made on top; its hand-in SUPERSEDES the
ejected done ref. A conflict the lane's carry cannot merge (main moved after the hand-in) is a repair entry too, "conflict-
resolution task" in Gas Town's words (R1).

**Why.** US4: "The repair goes to a FRESH builder given the gate's output; no builder is kept past its report"; US5: "never a
standing integrator, never the coordinator's context". The coordinator dispatches the entry as any other, so its context gets one
queue line, not the conflict or the gate output. Label: borrowed rule (`assign_back`, R1); XVI reading (a) named for spec-fidelity.
Alternative priced: the lane launching a fresh headless agent itself through `page-session`'s launcher - a second launcher the
Agent guards never see (`agent_prefix_hooks` fires on Agent calls), its tokens booked to nothing (451 T513), and an unattended
permission surface; what would reopen it: repairs that queue behind builder work for longer than a builder's dispatch.
Where the repair entries live: a file in the common git directory, not `queue.txt` in the clone, so the lane never writes in the
coordinator's tree (FR-001's purpose) - the easier route.

**Every wake whose work is integration, and who does it.** The coordinator's act on any lane line is a dispatch or a command, never
the integration itself; the work goes to a fresh agent the coordinator dispatches for that batch:

| the line D9 wakes the coordinator with | the coordinator's one act | who does the work |
|---|---|---|
| a batch landed | reads it | nobody: done |
| a repair entry (red attributed, left last, a whole batch unplaced, a carry conflict) | `make builder-next`, `make builder-brief`, dispatch | a fresh builder, given the entry's attempt file or conflict |
| a green batch whose push failed twice (Risks, "Two writers of main") | as above | a fresh builder on a repair entry of kind `integrate`, `why` `push`, naming every change of the set and the push's output: it applies them onto current `origin/main` with the carry's rules, resolves what stopped the push, and hands in once, superseding them |
| the round arbiter owed (D6 step 4: a task's second pinned red) | dispatches the `round-arbiter` agent on the bundle the lane's `make arbiter-ask` wrote | the round arbiter rules; what its ruling asks of the work (continue with a fix, or a process fault to repair) is a repair entry the lane files once `make arbiter-ruled` records the ruling (the stopped batch waits on it), `why` `arbiter`, taken by a fresh builder; the coordinator carries the ruling's id, never the gate output |
| a US5 conflict the carry cannot merge | as for a repair entry | a fresh builder (the conflict entry above) |
| the runner dead | `make lane-start` | the runner, from its log (data-model.md, "Recovery") |

So the coordinator's context takes one line and one dispatch a wake, never a conflict, a gate's output or a push's. Label: the
reviewer's rule (a fresh agent for each integration wake), the routes the easier ones (the queue the builders already take).

### D8 - the lane's states and its log

**Decision.** States are computed, never typed, from the done refs, the hand-in scratch refs, `origin/main` and the lane's log,
as the queue's are (`builder_queue.rs`): a hand-in is `waiting`, `in batch <b>`, `landed`, `ejected -> repair <r>` or
`superseded`; a batch is `forming`, `carrying`, `gating <n>`, `halving`, `pushing`, `landed`, `stopped`. One JSON line a
transition in `l7r-lane/lane.jsonl` (shapes: `data-model.md`). The done ref of a landed change is deleted by the lane after its
push; "carried" (`builder_done::uncarried`) is asked against `origin/main` instead of the clone's HEAD once the lane is the route,
so `make builder-trees` lists what waits on the lane.

**Why.** The night's causes were "partly inferred: several attempts overwrote one log" (spec). Label: convention (the pool's log
and the queue's computed states). Alternative priced: a state file the runner rewrites (lost or stale on a crash, which a log
replayed is not).

### D9 - the coordinator's wake-up: one background command, one status line a batch (FR-005)

**Decision.** `make lane-wait`, run by the coordinator with `run_in_background: true`, blocks until the lane writes a line owed
to the coordinator past its read mark - a batch landed, a repair entry (a push failed twice among them), a US5 stop, an arbiter
owed, the runner dead - prints those lines and moves the mark; who does each one's work is D7's table, never the coordinator; the session's next prompt carries the notification. A landed batch's line is one line: `lane: 461 (an example line, its figures a GUESS)
batch 7 landed T12 T14 (2 runs, 11.4 min); T13 ejected -> repair r3 (rust/gate/crates/land test)`. It has no ceiling of its own,
so it wakes the session only for what FR-005 lists. `make lane` prints the same status on demand.

**The re-arm is the tooling's, not a remembered step.** The pool-idle Stop guard (`rust/guard/src/guards/pool_idle_hooks.rs`)
gains a rule: the main session's stop is refused while the lane holds a waiting hand-in or an open batch and no `make lane-wait`
of this clone runs, its message the exact command to start with `run_in_background: true`; it ships with its suite case and its
quiet case (XVIII). The prompt hook, which already runs `sync-in` each turn, prints any unread lane lines, so a wake-up command
killed early loses nothing.

**Why.** FR-005: "once per landed batch with a short status, and otherwise only for US5's cases". Label: TAKE (R1, the platform's
background command). Unknown, so measured in phase 2: how long a background command outlives the turn that started it; if the
platform ends it at a time limit, the Stop rule and the prompt hook above catch it, and a ceiling (`LANE_WAIT_MAX`, GUESS) would
be priced then as a wake FR-005 does not list, under XVI. Cost: each wake re-reads the coordinator's context (540k to 966k tokens (measured 2026-11-27 (the transcript's usage fields))
a call on the night, the spec's Why), one per batch, the floor the spec sets. Monitor priced: a wake per output line, a watch at (Claude Code's documented limits, CONVENTION)
most 30 minutes.

### D10 - FR-001's gate-write guard and 451 T405's tree check, by construction plus a fixture

**Decision.** Once landings run only in the lane tree (D11), no gate runs in the coordinator's clone, so FR-001 holds by where
gates run. The guard's reach is already right (451 T307 part 1, T406, T430: a write is held by the tree it lands in); this
feature adds the fixture that pins it for two trees - a commit, an Edit and a `make task-add` in the clone while the lane tree's
gate runs are let through, and the same aimed into the lane tree are held - in `gate_write_hooks/tests.rs` and the suite. T405
closes by its own option (C), "every landing gated in the landing worktree at its commit, the clone free to write": a test that
the lane's gate is not voided by the clone's plan stub, a measurement record's commit, or a fetch log's append in the clone. Its
options (A) and (B) are not built: neither is needed when nothing but the landing writes in the gated tree.

**Why.** Label: measured (T405's priced table, 451 plan). The lane's own writes during its gate: none - the runner waits on
`make land` and the landing's own records are already excused or committed by the landing.

### D11 - what retires, and when (451 T302 parts 1 and 4)

**Decision.** In phase 0, T302 part 1 is confirmed by reading: `alone_owed` is asked only by `make land`, and `land-alone.sh` is
run only by `alone.rs` (a `grep` over `rust/`, `scripts/` and the Makefile, recorded). In phase 4, after the lane has carried a
like window's landings (phase 3 in use): `make land` outside the lane tree is refused, naming `make lane-start`, escape
`LAND_HERE_OK="<reason>"` (recorded, for the lane's own failure); the dirty-clone route is retired - `alone.rs` and
`land-alone.sh`'s steps 1 to 6, among them its step 2 (the task's own sections committed apart) and step 3 (the attribution of
uncommitted files by the event log, the part T302 part 4 names) - and `make land` refuses an unclean tree, naming each file (T302
part 4). `land/writers.rs` STAYS: it is 451 T242's refusal of another writer's changes and the put-back of a tick whose commit
failed (its doc), which every landing, the lane's included, still needs (FR-008). The landing worktree itself is not dropped with
land-alone: D1 adopts it as the lane's tree, it stays as the lane's, and its cache is the lane's warm cache, so 451 T525's removal
of it (and the sweep taking its cache) is replaced; phase 4 closes T525 with a pointer to D1. KEPT from `land-alone.sh`: its step 7, the clone taking a tip with its uncommitted work kept piece by piece,
moved to `scripts/take-tip.sh` and run by `sync-in` where `git pull` would stop on a dirty sectioned file, because the
coordinator's clone still takes main after every lane push. The clone's own target directory is dropped only once phase 2's
measurement shows no gate builds in it (D1). `make carry` stays for a hand carry; `make land-tooling` is unchanged (out of scope).

**Why.** T302 part 4 retires land-alone; read whole, its step 7 is the one piece the clone still needs (`sync-in` is a plain
`git pull --no-rebase`, R2). Label:
the easier route. Retiring before the lane has carried real landings would leave no route at all.

### D12 - the measurement (FR-006, FR-007, FR-010)

**Decision.** One measurement script under `dev/measurements/<date>/landing-lane/`, of the kind `tree-idle.py` is, reads the same
sources over both windows:

| figure | source | night (R3) |
|---|---|---|
| tasks landed, builder hours, landed per builder hour | `make task-time` header; pool log's held spans | 130 tasks; tree hours from the busy shares 93/98/83% (measured 2026-11-27 (tree-idle.py)) |
| cross-blocking row (US1) | `make task-time` tasks' side | 32.3 min over 130 tasks (measured 2026-11-27 (make task-time)) |
| landings' side blocking | `make task-time` | 569.1 of 772.5 min (measured 2026-11-27 (make task-time)) |
| landings refused before a gate (US2) | lane log (after); update note (before) | 19 of 50 |
| tokens per landed task, by kind and actor (FR-006) | every transcript in the window summed by actor (builders, repair builders, review agents, the coordinator), over tasks landed; the per-task T512 booking a cross-check only | coordinator 0.58M output / 616M cache read; booked to tasks 6,179k output / 1,147M cache read (04:30Z on) (measured 2026-11-27 (the transcripts)) |
| task size beside each per-task figure (FR-007) | T512's test and non-test lines, median and total | from the kept table |
| concurrency (FR-010) | trees held time-weighted from the pool log; the machine's load: the median of the sampler's `load` field over the window, against the cores (`make sampler-report`'s load column) | three trees, 93/98/83% busy (measured 2026-11-27 (tree-idle.py)); the night's load median read in phase 0 |

A window is LIKE when it holds eight hours or more of builder work, its time-weighted trees held is within 0.5 of the night's
(a GUESS knob), and its median load is within the LOAD BAND of the night's median, which phase 0 reads from the sampler's file
(FR-010: trees held AND the machine's load). The load band is a ratio: the window's median load between 0.75 and 1.25 times the
night's (a GUESS knob, `LIKE_LOAD_BAND`, recorded beside the rule as the other knobs are). A window that misses either band is not
like: the script prints both concurrencies beside every figure, and where the loads differ (outside the band, or a like window's
loads not equal), both windows' median loads are stated beside each figure as well as both trees held, so no figure is read bare. **Why.** FR-006 counts a cost "where it
lands", and 451 T513 showed the coordinator's calls are booked to no task, so only window totals over every actor can count it.
T512's fill starts at 04:30Z, so the token comparison is over 04:30Z to 14:29Z of the night, said with the figure. The script is
written and run over the night IN PHASE 0, while the night's transcripts are on disk, so the before figure exists in the form the
after figure will take; the coordinator's 0.58M / 616M (02:00Z to 15:00Z, another agent's read) is a cross-check, not the
baseline. Label:
measured sources; the likeness bands, trees held and load, each a GUESS. Alternative priced: a new `make lane-report` target (a report crate for a one-off
comparison; it reopens if the process reviewer, the next feature, wants it standing).

### D13 - the coordinator's own commits go out before a builder builds on them

**Decision.** `make builder-tree` refuses a handout while the clone's HEAD holds commits `origin/main` lacks, printing
`scripts/sync-with-main.sh done` (the DIRECT route for spec-only commits: a locked fast-forward push, no gate). The handout base
is then `origin/main` and the clone's HEAD alike.

**Why.** A builder fills a plan stub `make task-add` wrote; if that stub is only in the clone's unpushed commit, the hand-in's
apply onto `origin/main` (D3) meets a section main lacks. Pushing the coordinator's filings DIRECT waits on no gate (US1: "nothing
it writes waits on a gate"). Label: the easier route. Alternative priced: the hand-in applying onto `origin/main` plus the clone's
unpushed commits (it would carry the coordinator's commits into the builder's done commit, landing them under another task's
name). The coordinator's own code changes go to a builder; it does not push engine code from its clone. In force from phase 2
(D3's base by phase).

**A premise this moves.** The coverage reversal of 2026-11-26 rests on builders going on "from the clone's HEAD, which already
holds the carried work" (`docs/process-decisions.md`). Under the lane, staged work sits in the lane, not the clone: a closing half
still builds on its first half (D14), but a queue entry with `waits=T<n>` on ANOTHER task waits until T<n> lands (the queue reads
"neither ticked nor carried", `builder_queue.rs`, and carried now means landed). That wait is a tree idle on a landing - the
cross-blocking row - and is the reversal's own reopening measurement ("repairs after a gate hold builders back"); phase 5 reports
it apart, the entries that waited named. Label: measured where it lands; not built around before it is seen.

### D14 - done refs, successors and repairs

**Decision.** A task's next handout (a closing half, a repair) no longer waits for its earlier done commit to be carried
(`handout_waits`): the handout applies that commit onto the base without committing, so the successor builds on it, and the
successor's hand-in supersedes the earlier ref (the lane logs `superseded`). One ref a task, so the rule where the earlier commit
sits in an OPEN batch: a batch reads its changes' shas when it forms (its `batch` line), so a later hand-in moving the ref changes
no batch; the later hand-in waits until that batch ends - if it landed the earlier commit, the later one is carried on top (its
earlier half already on main, the carry's empty hunks skipped as today); if it ejected it, the later one supersedes and the
ejected one's repair entry closes as superseded (`data-model.md`). **Why.** Under the lane "carried" means landed, which
may be a batch away; a closing half held for it would idle a tree. Label: the easier route (D3's no-commit carry reused).

### D15 - where the code lives

**Decision.** `rust/gate/crates/lane/` (builds on `land`, `task`, `core`): `lane.rs` (the command line), `runner.rs` (the loop),
`batch.rs` (D5), `attribute.rs` and `halve.rs` (D6), `log.rs` (D8), `wake.rs` (D9), `repairs.rs` (D7's writer). `land/hand_in.rs`
(D3, D4) with its tests in `land/hand_in/tests.rs`; `carry.rs` gains the no-commit form; `land.rs` gains the `--hand-in` arm only.
The shared queue reads repairs in `builder_queue/repairs.rs`. `rust/gate/CLAUDE.md` gets the crate's row; the Makefile the targets
`lane-start`, `lane`, `lane-wait`, `lane-stop`, and `builder-done` pointed at the hand-in.

## The phases - each usable on its own

The session lands by hand today; each phase leaves it a working route.

**Phase 0 - the record (no engine code).** R3's baseline kept (`baseline-task-time.txt`), D12's script written and run over the
night (the token totals by actor while the transcripts exist), the load median read from `make sampler-report` over the night
(the sampler's file holds 4,647 samples stamped 02:00Z to 14:59Z of 2026-11-27, observed 2026-11-27, method: `grep -c` over
`l7r-events/samples/mem-samples.jsonl` in the common git directory), T302 part 1 confirmed by reading (D11), the stale coverage words fixed in the Makefile's `land`
help and `long_runs.rs`'s line. Verify: the record's commands re-run; `make quick`. Usable: nothing changes for the session.

**Phase 1 - the hand-in (US2, FR-002; D3, D4, D14).** `make builder-done` applies the work onto the clone's HEAD (`HAND_IN_BASE`
= `clone`, D3) and runs the first pass before it commits. The coordinator still runs `make land` by hand, but every hand-in
arrives on what it lands on, with its conflicts and its bookkeeping answered by the builder. Verify: red first - a hand-in whose plan review is owed, whose ledger row is owed, or that conflicts with
main is refused with its command, in the land crate's scratch-clone tests; a fixture shows no coverage runs; one real hand-in of
this feature's next task. Measured: landings refused before a gate, against the night's 19 of 50.

**Phase 2 - the lane (US3, FR-003, FR-005; D1, D2, D6 steps 1, 2 and 4, D7, D8, D9, D13).** The runner, the adopted tree,
batches of hand-ins run through `make land` there, the one status line, the Stop rule that keeps `make lane-wait` armed;
`HAND_IN_BASE` = `origin` and D13 switched on. A red batch: an attributed change is ejected as a repair entry and the rest runs
again; a red the record cannot place ejects the whole batch as one repair entry (D6, "By phase"), so no batch re-forms from the
same hand-ins and each of its tasks takes one pin (D6 step 4). The coordinator dispatches repair entries like any other
and repairs nothing itself, so US1 holds from here (D7's table, a push failed twice included). Verify: the end-to-end test (two
hand-ins, one batch, one push, the refs deleted, the status line; an attributed red ejects one change and lands the other); red
first, the tripwire by task reached: that ejected task's repair handed in red again in a later batch stops the lane, files no
second repair and owes the round arbiter (its `make arbiter-ask` bundle written, one owed line), and a green batch whose push
fails twice files one `integrate` repair entry; red first, the stand-down's reach: a by-hand `make land` in the clone carrying
`L7R_LANE_BATCH` (outside the lane's tree, its batch id open or not) is still stopped on its second red by `second_red_gate`, and
a run in the lane's tree with a batch id `lane.jsonl` holds no open batch for is stopped too (in `tree/state.rs`'s tests and the
lane crate's end-to-end test); a real batch of this feature's tasks;
measured: the lane tree's first gate minutes (D1), a background command's lifetime (D9).

**Phase 3 - the whole red path (US4, US5, FR-004; D5, D6 step 3, D7's conflict entries, 451 T415).** The halving in place of the
whole-batch ejection, a carry conflict as a repair entry, the batch knobs. Verify: red first - a batch whose red the record
cannot place lands its good changes in at most ceil(log2 n) + 1 further runs (n = 4 and 6, D6's table); a carry conflict becomes a
repair entry; the tripwire by task, both ways: it stays quiet through the n = 6 halving of D6's table whose bad change is C (the
batch's first red run and then the red half [A B C], two reds in a row that pin no task, before C is ejected), and it fires when a task left last by one halving is left last
again by a later batch's halving (one task ejected twice), the lane stopped and the round arbiter owed.

**Phase 4 - the one route (FR-001, FR-008; D10, D11, 451 T302 part 4, T307, T405).** The guard fixture over two trees, T405's
option (C) test, `make land` refused outside the lane tree, the dirty-clone route retired, step 7 kept as `take-tip.sh`, the
`-land` worktree kept as the lane's tree with its cache (D1), the taken-over 451 tasks closed in 451 with a pointer here, and 451
T525 closed with a pointer to D1 (its removal replaced: the worktree stays as the lane's). Verify: the guard suite; `make hooks-test`; a landing refused in the clone
with its command; the lane's next batch green.

**Phase 5 - the after-measurement (FR-006, FR-007, FR-010; D12).** Over the first like window after phase 3 is the route, chosen by
D12's likeness test: the first span of eight hours or more of builder work whose trees held is within 0.5 of the night's AND whose
median load is within the load band of the night's (both GUESS knobs, D12). Every figure of D12's table beside the night's, with
both windows' trees held and median load stated beside each figure where they differ. Verify: the figures re-derived from their recorded command
outputs; the GM reads the comparison.

## What retires (451 T302 part 4) and when

| what | when | why then |
|---|---|---|
| `make builder-done`'s `make land` line and `make carry` as the usual route | phase 2 | the lane takes them |
| T415's proposed `make land` line | phase 3 | the lane runs the batch itself (D5) |
| `alone.rs`, `land-alone.sh` steps 1-6 (its attribution of uncommitted files, step 3, among them) | phase 4 | a clean-tree landing in the lane's tree is the only route |
| `make land` in a session clone | phase 4 | refused, `LAND_HERE_OK` for a broken lane |
| NOT retired: the `-land` worktree and its cache (451 T525's removal replaced) | stays | it is the lane's tree and the lane's warm cache (D1); phase 4 closes T525 with a pointer |
| the clone's own target directory | after phase 2's measurement | only if no gate builds there |

## The 451 parts this feature takes over

T302 parts 1 and 4 (D11), T307 parts 1-3 (part 1's guard built, its fixture D10; part 2's push table already in the first pass,
kept in both forms D4; part 3's one gate for several ready tasks is the lane's batch D5), T308's two-tier split (D3, D4: the fast
tier stays the builder's, the full gate the lane's; its "repaired by whoever is cheapest" replaced by D7, its builder coverage
replaced by none), T405 (D10), T415 (D5). Each is closed in 451 with a pointer here when this feature's tasks are written.
Not taken over but answered: 451 T525 (the `-land` worktree's removal when land-alone retires) is replaced by D1 - the worktree
stays as the lane's tree, its cache the lane's - and phase 4 closes it with a pointer.

## Risks

- **Two writers of main.** The lane's pushes and the coordinator's DIRECT pushes meet under the one lock; a `tasks.md` the
  coordinator filed into while the lane ticked can make the push's pull conflict, and the push then reverts its ticks (today's
  behavior). The lane fetches, brings its tree to the new main and runs the batch again once; a second failure files the set as
  one repair entry of kind `integrate` (`why` `push`, D7's table), whose line wakes the coordinator to dispatch a fresh builder for
  it; the coordinator does not push, carry or resolve it. Measured in phase 2 by the lane log.
- **The hand-in moves cost onto builders** (fetch, apply, first pass, conflict turns). FR-006 and FR-007 judge it; if builder
  minutes a task rise past what the coordinator saved, phase 5 says so.
- **A wrong attribution** ejects a good change: its repair builder's hand-in then passes at once, costing one builder dispatch;
  counted on the lane log as a repair whose hand-in changed nothing.
- **A wake that needs judgment** goes to a fresh agent the coordinator dispatches for that batch (D7's table: a repair builder, or
  the round arbiter on the lane's bundle); the coordinator's turns hold its line and its dispatch only.

## Found and left

- The Makefile's `land` help and `long_runs.rs`'s gate line say the changed modules' coverage runs beside the gate, which
  `long_runs.rs`'s own doc says is gone. Visible effect: a reader is told a check runs that does not. Fixed in phase 0.

## Project Structure

```text
specs/461-landing-lane/
├── spec.md, request.md
├── plan.md                 # this file
├── research.md             # R1 reuse, R2 code, R3 baseline
├── baseline-task-time.txt  # R3's recorded command output
├── data-model.md           # the lane's entries, batches, states, log line
├── quickstart.md           # the coordinator's and a builder's use, and how to test
└── contracts/lane-cli.md   # the commands and their exits

rust/gate/crates/lane/src/{lib.rs, lane.rs, runner.rs, batch.rs, attribute.rs, halve.rs, log.rs, wake.rs, repairs.rs}
rust/gate/crates/land/src/land/{hand_in.rs, hand_in/tests.rs, carry.rs (no-commit form), cheap.rs (the mode)}
rust/gate/crates/task/src/{builder_done.rs (uncarried against origin/main), builder_tree.rs (D13, D14)}
rust/gate/crates/tree/src/state.rs (a lane run left to the lane's tripwire by task, D6 step 4)
rust/guard/shared/src/builder_queue/repairs.rs; rust/guard/src/guards/gate_write_hooks/tests.rs (D10)
scripts/take-tip.sh (land-alone.sh step 7); Makefile (lane targets, builder-done)
```

**Structure Decision**: one new gate crate for the lane, the hand-in in the land crate (it builds on `task`), no new outside
dependency.

## Complexity Tracking

No Constitution Check violation; the three XVI readings above go to spec-fidelity's plan review.

## Knobs this plan takes (the record could not settle them)

| knob | value | label |
|---|---|---|
| `L7R_LANE_TREE` | `<clone>-land`, adopted | the easier route (D1) |
| `LANE_MAX` | 6 | GUESS, seeded from the two-tier ceiling; trial 458 resets it (D5) |
| `LANE_WAIT_S` | 0 | GUESS (D5) |
| `LANE_RETRY` | 0 | GUESS (D6) |
| `LANE_IDLE_S` | 3600 | GUESS (D2) |
| `HAND_IN_BASE` | `clone` in phase 1, `origin` from phase 2 | the easier route by phase (D3) |
| `LANE_WAIT_MAX` | none (no ceiling) | priced only if phase 2 measures a time limit on background commands (D9) |
| `LANE_REPAIR_FIRST` | 1 | GUESS (D7) |
| like-window band | trees held within 0.5 | GUESS (D12) |
| `LIKE_LOAD_BAND` | median load 0.75 to 1.25 times the night's | GUESS (D12) |

D9's Stop rule (the main session's stop refused while the lane holds a waiting hand-in or an open batch and no `make lane-wait` of this clone runs) lives in the guard's `pool_idle_hooks.rs`, with a case in its suite.

### T01 (D12's token figure, taken while the night's transcripts are on disk)

- **Approach**: A single measurement script, `dev/measurements/2026-11-27/461-t01-night-tokens/night-tokens.py`, of the same
  kind as `tree-idle.py`. It reads the coordinator's transcript and every subagent transcript under it, workflow agents
  included. It counts each call once, keyed by message id. It sums four kinds: output, fresh input, cache read and cache write.
  The advisor's own calls go in separate columns.
  - **Actors.** Builders, repair builders, review agents, the coordinator and page sessions.
  - **Booking.** A builder books to the feature and task in its `BUILDER-BRIEF` marker. An agent a builder dispatched books
    through its `parentAgentId` chain. Any other agent books to a task only where its description names exactly one feature
    and task. The coordinator books to no task.
  - **The task list.** The script takes a `make task-time` output and reads the window's landed tasks, with their test and
    non-test lines, from its T512 table.
  - **Two windows.** The headline is 04:30Z to 14:29Z (D12, T512's fill). The brief also asked for the spec's whole window,
    02:00Z to 14:29Z, so the script was run over that too.
  - **The 04:30Z figure.** In this window 120 tasks landed, and window totals per landed task are 44.5k output, 0.14k fresh
    input, 11.21M cache read and 172k cache write, of which builders account for 33.6k output and 7.08M cache read, review
    agents 7.2k and 0.18M, and the coordinator 3.6k and 3.95M (observed 2026-11-27, method: `night-tokens.py` over the
    transcripts, `output-0430-1429.txt`).
  - **The coordinator's share.** The coordinator carries 35.2% of the window's cache read and 8.2% of its output
    (observed 2026-11-27, method: that output's totals divided).
  - **No repair builders or page sessions.** None ran in either window (observed 2026-11-27, method: the script's
    classification, with its builder audit list printed).
  - **The record.** It is `results.md`, alongside both windows' outputs, the per-call extract `calls-0200-1429.tsv.gz` (no content,
    so the record re-derives once the transcripts are gone) and the kept cut of the 04:30Z `make task-time` run.
  - **The directory.** It follows the brief (`461-t01-night-tokens/`), not T01's line (`landing-lane/`). T02 extends this
    script where it is.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: a measurement, no engine or tooling code | - | - | - | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** Feature 461's before figure for FR-006 exists in the form phase 5's after figure will take.
   That form is tokens per landed task by actor and kind, as window totals over every actor, with the per-task booking beside
   it. It also has to exist while the night's transcripts are still on disk.
2. **The constraints.** FR-006 (a cost is counted where it lands), FR-007 (task size beside each per-task figure), D12 (one
   script, a window over every actor, T512 as a cross-check only, 04:30Z on) and R3 (the night's window and its 130 tasks).
3. **Where each comes from.** R: plan D12 and research R3. O: 451 T513's finding that most coordinator calls book to no task,
   and T512's fill starting at 04:30Z. G: none beyond the spec's.
4. **Do they describe the world here?** Yes, with checks.
   - Duplicate records of one message id carry identical usage, measured 2026-11-27 (every in-window record compared).
   - The top-level usage leaves out the advisor's iterations, measured 2026-11-27 (sample calls' iterations summed).
   - The coordinator's count agrees with the update note within 1.5%, at 1,016 calls, 0.589M output and 624.7M cache read
     over 02:00Z to 15:00Z, measured 2026-11-27 (the same dedupe over that span).
5. **The order.** Before T02, which extends this script with D12's other figures, and before any phase 1 edit.
6. **The exits.** Green: the outputs are written and the reconciliation holds for every actor (booked to a landed task, plus
   booked to a task not landed, plus unbooked, equals the total). Red: what failed is recorded and the task set down. A claim
   that it cannot be done is ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both windows' outputs are kept, and the totals re-derive from the extract with `results.md`'s `zcat |
   awk` line to within one call. The one-call difference is a message whose records fall on both sides of 04:30:00 (observed
   2026-11-27, method: that line run).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing to fix. A measurement changes no behavior.

**Found and left?** none. The per-task T512 booking is higher than this script's figure, at 5.62M output against 4.71M over
the same 120 tasks (observed 2026-11-27, method: the outputs' cross-check sections), a gap from T512's design, not a defect:
it adds the coordinator's booked calls and counts a builder's calls from before the window. It is stated in `results.md` as
a limit.

**Performance work?** Yes, as a `[perf]` measurement (451 FR-013). It measures where the tokens go, but it changes no
engine speed, so the performance checklist does not apply.



### T01 part B (2026-11-27T18:07Z)

1. **What exactly is refusing?** The landing gate's `hooks-test`: an unreviewed guard message, gate-write-hooks refuse (key
   07af561d8fed9177), rendered by 451 T530's new test case. The same rule both times: the two reds at 18:02:27Z and 18:03:02Z
   came 35 seconds apart on one fault (the round arbiter's ruling, red-gate@2026-11-27T18:03:02Z).
2. **A3 again, for that rule.** O: the gate's own output, read; the rule is the guard-message check (451 T170), every rendered
   message held to a recorded verdict.
3. **A4 again.** Yes: the message was new, and unreviewed - the rule describes the case.
4. **Is the next fix moving something placed earlier to suit something placed later?** No: the fix was the message's wording and
   its review, not T01's measurement.
5. **Tuning or changing?** Neither: one wording change at message-check's BREVITY finding, then ten renderings checked PASS.
6. **The one-sentence test.** "A new guard message is reviewed before it lands" - the GM would not ask why.
7. **The next step is a measurement.** `make hooks-test` over every suite with the new wording, green, before the next landing.
8. **Before offering routes.** None offered: the arbiter ruled `continue`.
9. **After a ruling.** The next step is the one it names: land once more with the shortened wording in place, and read any red
   before starting another landing; 461 T01 and T05 not queued behind an unread red.

<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
### T03 (D11: 451 T302 part 1, confirmed by reading before phase 4 retires land-alone)

- **Approach**: nothing changes; a grep over `rust/`, `scripts/` and the Makefile, kept as `dev/measurements/2026-11-27/461-t03-land-alone-callers/callers.sh`, its output `output.txt` beside it and read in `results.md` (read 2026-11-27 at f412c319b7, method: that script). `alone_owed` is asked once, in `Land::land`; `land-alone.sh` is run once, by `alone.rs`'s `SCRIPT`; `Land::land` is reached only by `make land` and `make land-batch` (the same command), the other arms of `land::cli` (`--carry`, `--stop`, `--unfinished`) returning before it; a builder lands nothing (`make builder-done` commits its tree, the session carries it). So only a session's own clone lands alone: T302 part 1 is closed, a pointer written on 451 T302's box, which stays open for parts 2 and 3 (part 4 is T30).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the read | n/a: nothing changed | n/a | n/a | n/a |

### T03 Approach (checklist part A)

1. **The goal, in the world.** The record says, with its command, that land-alone runs only from a session's own clone, so T30 retires it knowing every caller.
2. **The constraints.** D11; 451 T302 part 1; FR-008 (`land/writers.rs` stays, untouched here).
3. **Where each comes from.** G: the GM's confirmation of 2026-11-26 that every session has its own clone, quoted on 451 T302's line; O: the grep, `output.txt`.
4. **Do they describe the world here?** Yes: the grep was run over this tree at f412c319b7.
5. **The order.** Phase 0, before T30 (which retires what the grep found).
6. **The exits.** Green: the recorded grep re-run gives the same lines. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one grep, one read of `land::cli`.
8. **The budget.** One landing.
9. **Done, measured.** `bash dev/measurements/2026-11-27/461-t03-land-alone-callers/callers.sh | diff - dev/measurements/2026-11-27/461-t03-land-alone-callers/output.txt` is empty.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing: no code changes; not a defect.

**Found and left?**
- `scripts/gates/review-tree.sh` lines 109-110 read `land-alone.sh`'s `PYLIB` (its step 3, the attribution) and run its `split`; once T30 removes step 3, `make review-tree` dies "holds no PYLIB" - a review bundle that cannot be built. Not fixed here: it moves code T30 is about to retire, and where the split should live is that task's choice, not a read's. Filed as T36; lands before T30.

**Performance work?** no.

### T03 part B (2026-11-27T19:13Z)

1. **What exactly is refusing?** The batch gate's `static`, red twice in a row on two causes (the round arbiter's ruling,
   red-gate@2026-11-27T19:10:08Z): first coverage gaps in 461 T07's `hand_in.rs` and 451 T526's line; second one failure of the
   rustc crate's `drain::a_late_reader_with_no_holder_is_waited_for_not_cut` (451 T364's) under the coverage run.
2. **A3 again, for that rule.** O: the gate's output, read; the rule is the crate coverage bar and the crate's own tests.
3. **A4 again.** The coverage bar describes the case; the drain test's failure is in no file the batch touched - re-run only because
   the batch changed `core`, which the rustc crate builds on.
4. **Is the next fix moving something placed earlier to suit something placed later?** No: coverage repairs added tests; the flake
   is filed apart.
5. **Tuning or changing?** Neither: two repairs by builders in their own trees, the batch's coverage run clean before the gate.
6. **The one-sentence test.** "New code is covered by its own tests; a test that fails once on good work is filed" - no question.
7. **The next step is a measurement.** The next gate as the batch stands; the drain test run 5 of 5 alone at load 14 to 15 passed
   (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/rustc ONLY=` five times).
8. **Before offering routes.** None offered: the arbiter ruled `continue`.
9. **After a ruling.** The step it names: run the next gate; if the drain test goes red again, fix it before a third run; the observed
   failure filed as a 451 task with its hypothesis either way.

<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->

<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T10 to T43 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T11 to T22 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T23 to T23 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T30 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T30 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T31 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T31 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T35 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T35 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

<!-- plan-archive: T34 to T06 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T37 to T34 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T38 to T34 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T36 to T36 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T77 (an open batch kept a change a later hand-in superseded: 462 T278's closing half handed in cf6a3887ee over batch 462-2, stopped open holding 0075e5fa37, and the resumes at 03:12, 03:13 and 03:14Z, 2026-11-28, ran 0075e5fa37 again - `.git/l7r-lane/lane.jsonl` lines 37-49)

- **Approach**: `run::resume` (`rust/gate/crates/lane/src/runner/run.rs`) drops from the resumed batch each remaining change a later hand-in of its feature sharing a task supersedes - `l7r_shared::lane_log::superseded`, the predicate `state()`'s `superseded` already asked, factored out so the resume and the state read one rule - and hands the rest to `run_batch`; a batch left with none ends with its `landed` line, nothing landed (T24's `Run` starts with no `left`, so `next_set` names no set), and the next step forms the next batch, whose waiting hand-in is the newer one. `state()`'s order (`in batch` before `superseded`, 461 T53's labeled deviation) is unchanged: while a batch runs, a later hand-in still waits for it (D14); only a resume, the runner having stopped or died, drops it. No new log line: the dropped change reads `superseded` from the pool's log as before, and the `landed` line lists it neither as landed nor as ejected. A build half (461 T90) its closing half superseded is dropped the same way: the closing half's hand-in carries both halves (D14's one ref). REBUILT 2026-11-28 on T24's `Run` (the first build, 54c2711219, conflicted with it); the decisions are the first build's, unchanged. Red first: `runner::run::tests::landed::a_resumed_batch_drops_a_change_a_later_hand_in_superseded_and_the_next_batch_takes_the_newer` (the 462-2 shape: one change, the batch stopped open by a first-pass row naming no change, the same task handed in again, the batch resumed) failed on today's main - the resume landed the first change, `landed` `[one]` - measured 2026-11-28 by `make rust-test CRATE=rust/gate/crates/lane ONLY=runner::run::tests::landed` with the tests alone applied (3 of 3 new `landed` tests red, this one for T77); after, all 3 pass and `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean (test, lint, format).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Dropped at the resume, not at every attempt**: the task line names the resume, the one place the incident ran; a batch whose runner lives runs its own changes (D14, the `batch` line read once). Label: the literal route, the record silent on a live batch.
2. **No line for the drop**: the hand-in's state is computed (D8), `superseded` from the pool's log, so a line would record what the log already says. Label: the algorithmically easier route.
3. **Restated claims**: the lane_log module doc's `in batch` paragraph and run.rs's module doc ("a later hand-in moves no batch") now say a resumed batch drops a superseded change. Label: a claim restated to match the code (constitution XIV), data-model.md's Recovery silent on supersession, so unchanged.

### T77 Approach (checklist part A)

1. **The goal, in the world.** A batch the runner stopped open clears by the hand-in that answers it: the resume drops the superseded change and the next batch lands the newer one.
2. **The constraints.** T77's line in tasks.md; D14 (a running batch's changes fixed at its `batch` line), D8 (states computed), 461 T53's `in batch` before `superseded`, kept.
3. **Where each comes from.** O: batch 462-2's lines 32-49 of `.git/l7r-lane/lane.jsonl` (2026-11-28) and the red test reduced from them.
4. **Do they describe the world here?** Yes: the test is the 462-2 shape - one change, stopped open by a row naming no change, its task handed in again, then resumed.
5. **The order.** After T63 (the states in `lane_log`) and T24 (the halving's `Run`, on main); before T23, which it blocks. The edit here is `resume`'s filter alone; `state()` asks the factored predicate.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red test passes and the three crates' first tier is clean (test, lint, format), 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A stopped batch never cleared by the fix that answered it: 462-2 ran its superseded change three more times (2026-11-28).

**Found and left?** none

**Performance work?** no


### T79 (a batch's change whose task origin/main already ticks was ejected as a red: attempt 4 of batch 462-2 refused `T278 is already ticked` - T278 landed by hand from its closing half cf6a3887ee - and the lane filed repair r2 for 0075e5fa37, `.git/l7r-lane/attempts/462-2-4.log`, 2026-11-28T03:15Z; batch 462-4 stuck on the same case, 462 T321's build half in an open batch with T321 ticked)

- **Approach**: a hand-in whose every task `origin/main` ticks is read as LANDED, its commit carried or not: `log::landed_on` (`rust/gate/crates/lane/src/log.rs`) is `builder_done::held_by` plus those hand-ins, the ticks read by `l7r_shared::speckit::tasks::all_text_at` (new: tasks.md and the archived tasks, parts too, at a rev, by `git ls-tree` and `git show`, the one tasks reader `joined`/`archive::text`/`archived` over them) once a feature; every `World::on_main` the lane builds asks it (`run::step`, `wake::waiting_on`, `lane.rs`'s status), and `run_batch`'s drop of what the tree's HEAD (`origin/main`) holds asks it of HEAD for each set it runs - T24's halving sets too - so such a change is never carried or run, goes to the `Run`'s `landed` and the batch's `landed` line, and has its done ref deleted as a landed change's is; a hand-in `run::step` reads landed with no batch has its done ref deleted there too, so the Stop rule (`lane_wake::holds`, which asks no rev) never holds a waiting hand-in no batch will take. The repair entries (`l7r_shared::builder_queue::repairs::open`) gain rule 4, LANDED: an entry whose every task `origin/main` ticks closes - asked last, after T76's SUPERSEDED (a hand-in later than the ejected changes' own), of the entries rules 1-3 leave open, so a Stop with no open entry runs no git, and never of an arbiter's entry (`why` `arbiter`), whose ruling may ask a repair of the process that no tick answers. REBUILT 2026-11-28 on T24's `Run` and T76's rule 3 (the first build, 54c2711219, conflicted with both); the decisions are the first build's, unchanged. Red first, measured 2026-11-28 with the tests alone applied to today's main: `runner::run::tests::landed::a_resumed_change_whose_tasks_origin_main_ticks_is_read_as_landed_with_no_run_and_no_repair` (the old code carried, ran, attributed and ejected it: events `carry, run, attribute, eject, owed, landed, owed`) and `a_waiting_hand_in_whose_tasks_origin_main_ticks_forms_no_batch` (the old code formed a batch, `Ok(true)`) failed, 2 of the 3 new `landed` tests; `builder_queue::repairs::tests::a_repair_whose_tasks_origin_main_all_ticks_is_closed` failed on the old `repairs.rs` (open `r1..r5`, expected `r2, r3, r5`), 1 of 7 `builder_queue::repairs`; decision 8's `runner::run::tests::landed::a_halving_s_set_whose_tasks_were_ticked_mid_batch_is_dropped_and_its_sibling_runs` (a two-change batch red where the record places nothing, T01 ticked on `origin/main` during the first attempt) hung on the code without `Halving::landed` - killed by `timeout 150`, 2026-11-28 - and `halve::tests::a_set_landed_before_its_run_is_dropped_and_its_sibling_runs` pins the rule on indices; after, all pass and `make builder-checks` over the three crates clean (test, lint, format). The live case read 2026-11-28 from the tree: `origin/main` holds one `specs/462*` directory, its tasks.md ticks `- [x] T321 ` as `archived` reads it, and batch 462-4's one change 06520f6b3f is 462 T321's hand-in (its carry stopping on `under_load.rs` since 05:04Z), so the resume reads it landed with no carry.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Fed through `on_main`, `state()` unchanged**: `lane_log` does no git (the Stop rule asks it every turn); the callers widen what they hand it, the doc of `World::on_main` and the module saying so. Label: the algorithmically easier route.
2. **Every task of a bundle ticked, or not landed**: one task still open keeps the change on the lane (pinned in the step test). Label: a convention, the record silent.
3. **A ticked task's hand-in is read as landed even where its commit never reached `origin/main`**: the first pass refuses such a task (`already ticked`) whatever its code, so it can never land through the lane; its work, where any, landed under the commit that ticked it (462 T278's closing half). Cost: a hand-in of a task ticked by hand without its code is dropped - listed as landed on its batch's `landed` line where a batch held it, else shown `landed` by `make lane`. Label: a deliberate deviation from data-model.md's `landed` (its commit held), labeled at `log::landed_on`.
4. **The step deletes the done ref of a hand-in it reads landed**: `lane_wake::holds` asks no rev, so a hand-in landed by its ticks (or held by `origin/main`) whose done ref stood read as waiting to the Stop rule with no batch ever to take it - a hold with no end (confirmed by reading `holds_at`: it returns the first waiting hand-in in phase 2). The step now deletes that ref, as a batch's step 4 deletes a landed change's, and the Stop rule holds nothing (both pinned: the step test and the resume test). Label: a defect fixed (constitution XIV), the same deletion the landing makes.
5. **Rule 4 is never asked of an arbiter's entry**: its ruling may ask a repair of the process, not the task's code; pinned (`r5` in the repairs test). Label: the record (D7's `why` `arbiter`).
6. **Rule 4 reads `origin/main` as the clone last fetched it**: no fetch in a reader the Stop guard asks. Label: the algorithmically easier route, as `make lane` reads it.
7. **The HEAD check asked of each set, not once a batch**: T24's `run_batch` brings the tree to `origin/main` before every set (a halving's included), so a task ticked between sets is read landed at the next. Label: the algorithmically easier route, the check sitting where T24 put `held_by`.
8. **A halving's set wholly landed before its run is dropped, its sibling run** (found building decision 7, fixed here): `run_batch` skipped such a set without telling the halving, which answers an unrecorded set again (`halve.rs`'s `advance`), so the batch looped on `bring` forever - a defect `held_by` already had where `origin/main` came to hold a halving's set, made likelier by the ticks. `Halving::landed` now drops the set with no result and turns a waiting sibling `Unknown`, so it runs on the main it lands on, never inferred red from a run that never was. Label: a defect fixed (constitution XIV); `Unknown` over `Inferred` is D6's own reading of an untested half.
9. **The riders of a narrowed halving land with the set that landed** (repair r11, 2026-11-28, integrating onto 461 T78's riders, which landed after decision 8 was built): `Halving::landed` clears the riders, as a green run does - they rode with the dropped set, so `origin/main` holds them. Left set, they rode with every later set: `halve::tests::a_narrowed_set_landed_before_its_run_takes_its_riders_with_it` failed on the code without it (the sibling's run asked `[0, 2, 3]`, expected `[3]`). That decision 8's loop cannot come back on T78's and T109's code is pinned by `halve::tests::every_script_of_landed_green_and_red_answers_ends_the_halving` - every candidate set of 1 to 5 changes, each run answered landed, green or red by each of 729 scripts, done within 4 n + 2 steps (a bound read off the sweep, no claim's figure) with no change of a landed or green set asked for again; it failed on the code without the clearing (a landed rider asked for again) - and by reading `run_batch`'s loop arm by arm on today's `run.rs`: a set wholly landed tells the halving or empties `left`; a lost carry, a hold (T109) and a named refusal (T109) each end the halving and take changes from `left`; a red records or ejects; a green records; a failed push breaks at its second; an unnamed refusal is an error out of the loop. Label: a defect fixed (constitution XIV), the same reading as a green run's.
10. **A change is on its batch's `landed` line once** (repair r11, found reading the loop for decision 9): `run_batch` added a change read landed to the `Run`'s `landed` at every set holding it, and a halving asks again for a change read landed beside a sibling whose run was red (the set, red, is halved, and the landed change's half asked alone). It now adds a change once. Red first, 2026-11-28: `runner::run::tests::landed::a_change_read_landed_beside_a_red_sibling_is_on_the_landed_line_once` (four changes red where the record places nothing, T01 ticked during the first attempt) read `landed` as the one sha twice on the code without it; with decision 9's two, `make rust-test CRATE=rust/gate/crates/lane ONLY="halve::tests runner::run::tests::landed"` gave 14 passed, 3 failed with the tests alone, and all 17 pass after. Label: a defect fixed (constitution XIV).

### T79 Approach (checklist part A)

1. **The goal, in the world.** A change whose tasks are already ticked on `origin/main` is read as landed - never run, never ejected - and a repair entry whose tasks all landed is offered to no builder.
2. **The constraints.** T79's line in tasks.md; D7 (repair entries), D8 (states computed), the Stop rule's cost in `lane_wake.rs`, kept; 461 T76's supersession rule in `repairs.rs` untouched - rule 4 is placed after it.
3. **Where each comes from.** O: attempt 4 of batch 462-2 (`.git/l7r-lane/attempts/462-2-4.log`, `repairs.jsonl`'s r2, 2026-11-28) and the red tests reduced from it.
4. **Do they describe the world here?** Yes: the resume test is the shape of 462-2's fourth attempt (and of 462-4's: a change whose task another commit ticked) - the change's task ticked on `origin/main` by another commit; the repairs test reads tasks.md and an archived part at `origin/main`, not the clone's HEAD.
5. **The order.** After T63, T24, T76 and T77 (the same resume); before T23, which it blocks.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The three red tests pass and the three crates' first tier is clean (test, lint, format), 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Repair r2 was an open entry with nothing to repair, offered first to every free builder (2026-11-28T03:15Z), and its batch spent an attempt on a refusal; batch 462-4 stood stuck on the same case.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T81 to T81 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T82 to T82 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T83 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T83 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T84 to T22 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T86 to T86 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T75 to T90 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T78 to T78 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T80 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T80 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T96 to T96 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T91 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T91 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

### T107 (the GM's ask of 2026-11-28, after the lane sat idle from about 3am, quoted in T107's brief: batch 461-4's gate ran the lane crate's coverage test binary for 4 h 51 min, measured 2026-11-28 (the lane's `run` line, 06:42Z to 11:33Z), the lane's log silent and `make lane-wait` asleep)

- **Approach**: two halves. (1) A TEST RUN'S CEILING. `rust/gate/crates/rustc/src/rustc/alive.rs`: `Bound` takes `CEILING`, 15 minutes, a GUESS knob moved by `L7R_RUST_CEILING_MS` (why beside it, and in `dev/audits/test-run-ceiling.md`); its watch thread, after the record at `AFTER`, waits to the ceiling and there writes a second record, reads the run's process tree from `/proc` (`tree`), names each thread but a process's first (`running`: libtest names a test's thread after the test, cut to 15 characters by the kernel, observed 2026-11-27, method: 451 T463's records) and each process by its command line, and sends every pid of the tree `SIGKILL` (left.rs's `kill`, now `pub(super)`). `Watch::ended` returns `Caught { record, ceiling }`; `run.rs`'s `run_seen` makes a run with a ceiling line red (code 1) and puts that line LAST on its stderr, where the coverage run's shown tail (`tail`, 4,000 characters, a CONVENTION of `rustc.rs`) keeps it. The coverage run's test binary (`cover.rs`'s `run_one`, which ran through `run_in` UNWATCHED - the incident's path) now runs through `run_seen` with a `Bound`, so it is recorded past `AFTER` and killed at the ceiling as a built binary and a `cargo test` are. The ceiling's value: the slowest green crate test run took 757 s (`rust/guard/shared`, 2026-11-27T05:35Z, `make rust-test`) and the slowest green cover-run 160 s (`rust/gate/crates/land`, 2026-11-25), measured 2026-11-28 (jq over the clone's `l7r-events/*.jsonl` `test` and `cover-run` Phase lines, t1 less t0, code 0). Since 2026-11-27T18Z the slowest were 109 s and 66 s, measured 2026-11-28 (the same read). The two test runs of 24 and 25 minutes in that window (measure at 23:34Z, lane at 00:03Z) were hangs killed by hand, measured 2026-11-28 (their Phase lines' exit 143, their alive records' threads in `pipe_read`). A Phase line spans a crate's every binary, so one program is shorter still; the GUESS of 15 minutes is 1.2x the slowest honest crate, measured 2026-11-28 (757 s above). (2) THE COORDINATOR TOLD OF A STALLED BATCH. `rust/gate/crates/lane/src/wake.rs`: with the runner alive, each poll reads the lane's log, 56,221 bytes measured 2026-11-28 (`wc -c`), against the 5 s period (`WAIT_POLL_S`, a GUESS knob). `stalled` finds the open batch whose last line that is not `owed` is `STALL_S` old, a GUESS knob of 45 minutes moved by `LANE_STALL_S`, with no `stalled` line since. Its why: the lane's honest attempts ran 0.3 to 28.5 minutes, measured 2026-11-28 (the 15 `run` lines of `l7r-lane/lane.jsonl`, 02Z to 11Z), and the 16th, batch 461-4's, 290.5 minutes. The wait writes one `owed` line itself (`"why": "stalled"`, the batch, its silence, its state and its newest `attempts/<batch>-*.log`, `stalled_line`) and returns it - said once a silence, a re-armed wait quiet until the batch writes again. No new `Wait` seam but `stall_s`; the line carries `batch` and `why` only, keys `dead`, `unserved` and `mentions` do not read as theirs. The hangs of batch 461-4 themselves (`batch::tests` in `pipe_read`, `runner::run::tests` in `do_poll`) are in T77/T79's change, ejected as repair r5, which `make builder-next` hands out. Red first on the old code: `make rust-test CRATE=rust/gate/crates/rustc ONLY=rustc::tests::ceiling` 2 failed of 2, measured 2026-11-28 (each stand-in ran to 20.9 s, past the 15 s the tests allow, code 0); `make rust-test CRATE=rust/gate/crates/lane ONLY=wake::tests::a_batch_gating` 1 failed of 1, measured 2026-11-28 (the wait returned only its sentinel). Green: `make builder-checks CRATE="rust/gate/crates/rustc rust/gate/crates/lane"` 173 and 105 passed, lint and format clean, and `scripts/gates/l7r-gate.sh rust cover` over both named no line, measured 2026-11-28.
  - Deviation, labeled (the easier route): the task line's "the run's process group killed" is done as the process TREE read from `/proc` and killed. The run shares the gate's process group, which `make land-stop`'s TERM to every held group reaches (`land/stop.rs`); a group of its own would leave a stopped landing's test binary running. What escaped the tree first (reparented) is the leak pin's (`left.rs`), which kills what holds the run's `TMPDIR`. Cost: a process that left both the tree and the run's `TMPDIR` lives on, as before this task.
  - Deviation, labeled (the easier route): the stall is said by `make lane-wait`, not the stall watchdog: the wait is the coordinator's armed wake (the Stop rule keeps it armed over an open batch), the watchdog reads a session's processes, not the lane's log.
  - The repair of 2026-11-28 (the lane ejected the hand-in at a carry conflict; main had moved under it): a RESUMED batch's silence counts from its runner's last `start` line where that is later than the batch's last line, and a stall said before that start is not this one's (`wake.rs`'s `stalled`). A batch a stopped or killed runner left open - 461 T109 stops the runner so at a refusal before the ticks after a green gate - is resumed by a runner that writes no line of the batch until its carries end (`runner/run.rs`'s `resume`, read 2026-11-28), so a batch that lay stopped past `STALL_S` read as stalled at the resume's first tick and its line told the coordinator to end a healthy run. Red first 1 of 1 (`a_resumed_batch_counts_its_silence_from_the_runners_start`), measured 2026-11-28; the lane's states (`lane_log.rs`'s `state_of`) are unchanged since the hand-in, observed 2026-11-28, method: `git diff` of the file from the hand-in's parent to main, empty.
  - The red names threads as the kernel cuts them, not full test names: a full name would need the binary's `--list` run again at the kill (an instrumented binary writes a profile where it runs). The record beside it holds every thread's state and wait channel.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a test run past its ceiling killed and red, the coverage run's binary watched (`rustc/alive.rs`, `run.rs`, `cover.rs`, `left.rs`), red first 2 of 2, measured 2026-11-28 | n/a: tooling, no map drawn | n/a: tooling | none | n/a |
| a live runner's batch silent past `STALL_S` said once by `make lane-wait` (`lane/wake.rs`), red first 1 of 1, measured 2026-11-28 | n/a: tooling, no map drawn | n/a: tooling | none | n/a |

### T107 Approach (checklist part A)

1. **The goal, in the world.** A test that never ends is ended at the ceiling (`CEILING`, a GUESS knob) and its run is red, naming what still ran; a lane batch that goes silent past `STALL_S` (a GUESS knob) with its runner alive wakes the coordinator once, naming the batch and its attempt file. Neither waits for the GM to notice.
2. **The constraints.** T107's line and its brief (a GUESS knob recorded with its reason and in `dev/audits/`, long enough for tonight's slowest honest runs; `make lane-wait` or the watchdog says the stall once); 461 FR-005 (the wait's wakes; this one added at the GM's ask); the two tiers (first-tier checks, the brief's coverage run); constitution X clause 13 (each changed file under the 1,000-line bar).
3. **Where each comes from.** G: the GM's ask of 2026-11-28, quoted in T107's brief. O: the Phase-line spans and the lane's `run` minutes (the Approach); the alive record of T77's tree at 06:59Z (`l7r-events/alive/1795849220-rust-gate-crates-lane-1390460.txt`: `batch::tests::a` in `pipe_read`, `runner::run::te` in `do_poll`).
4. **Do they describe the world here?** Yes, observed 2026-11-28, method: the tests read - they drive the real paths, `answer` over a built binary and `uncovered_each` over the coverage run, each with a stand-in that would pass slowly, and the real `wait` over a lane log with an attempt file.
5. **The order.** After 451 T463 (the record this extends); before T108 (the found hang, which the ceiling makes red) and T35. It was to block 461 T23, which landed on 2026-11-28 while this change was ejected and repaired.
6. **The exits.** Green: the red-first tests pass, both crates' tests, lint, format and coverage clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the incident's alive record named the threads; the path with no watch (`cover.rs`) was read, not searched for.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests fail 2 of 2 and 1 of 1 on the old code and pass on the new; `make builder-checks` 173 and 105 passed, lint and format clean, coverage clean, measured 2026-11-28.
10. **Before moving a constant.** n/a: `CEILING` and `STALL_S` are new GUESS knobs, each with its why beside it.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A hung test run was a gate that never ended and a lane that never said so (batch 461-4, the Approach's figure); now it is a red at `CEILING` and a wake at `STALL_S`. No map changes.

**Found and left?**
- A `wake::tests` thread of the lane crate hung in `pipe_read` for 25 minutes, measured 2026-11-28 (diagram-backlog-b1's `make rust-test` Phase line, 00:03Z to 00:28Z, exit 143; its record `l7r-events/alive/1795824254-rust-gate-crates-lane-1852193.txt`). Not fixed here: the brief's one job is the ceiling and the wake, and that test is found by name only from that tree's code. Filed as T108; lands before T35.

**Performance work?** yes: a `[perf]` task (451 FR-013): it ends a hung gate that held the landing lane for hours and wakes the coordinator over a stall, so the landings go faster. It is not engine speed, so the performance checklist does not apply.

### T97 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T97 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T98 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T98 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T99 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T99 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T100 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T100 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T101 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T101 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T113 to T113 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T114 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T114 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T105 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T105 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T106 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T106 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T118 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T118 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T119 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T119 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T120 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T120 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T121 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T121 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T122 to T122 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T92 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T92 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T111 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T111 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T112 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T112 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T115 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T115 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T116 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T116 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T102 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T102 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>



### T117 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T117 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T123 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T123 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T124 (461 T122's own hand-in refused, 2026-11-28 about 15:30Z, on the coordinating session's escalation-check with no ledger row)

- **Approach**: a `ledger-owed --refuse` that is a hand-in's counts only the passes tied to the tasks handed in (`Side::Own`), leaves another open task's as before, and leaves the rest - the session's own - to the session's own push, said on a note line: T122's rule for a lane batch, extended. One rule in `reviews`' `ledger_passes` (`left/hand_in.rs`, `left::hand_in`, asked by `kept_of` in `ledger_passes.rs`, which reuses `left::split_lane`); `land` changes in a doc comment only, its ask (`cheap.rs` `ledger_refusal`, in process, the root the builder's tree) unchanged. A run is a hand-in's where it names its landing (`--landing --tasks`) and the ledger's repository is a builder's tree the pool's registry holds (canonical path, the lane's tree left out) for that feature's number and every task named; no variable is read. Measured 2026-11-28 (replay in this pool tree, held for 461 T124: the clone's pass log, the ledger as it stood at `0fe28d816c^` - before the session's hand-written rows - and `--refuse --landing 461-landing-lane --tasks <task>` as the first pass asks): asked as T124, exit 0, 3 passes left to the session's push (the two escalation-checks, and T122's plan review, its task since ticked); asked as T122, a task this tree is not held for, exit 1 on the same 3 - the refusal as it was.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a hand-in's refusal counts only its own tasks' passes | `left/hand_in/tests.rs`: 1 failed, 1 passed on the old code; 3 passed after | new | none (no engine code) | none |

### T124 Approach (checklist part A)

1. **The goal, in the world.** A builder's hand-in stops only on passes its own tasks owe; the coordinating session's own passes never stop a hand-in, and are still refused at the session's own push.
2. **The constraints.** The task line (only the handed-in task's passes refuse, the session's left to its own push); the brief (a hand landing in the session's clone unchanged; the variable alone counts for nothing - the tree must be the registry's for that task); T122's decisions D1 to D3; 451 T147, T157, T305 (who owes a pass).
3. **Where each comes from.** G: none beyond the task line. O: the replay above, and the session's report of T122's refused hand-in in the task line.
4. **Do they describe the world here?** Yes: the replay reproduced the refusal on the session's passes and read it lifted for the tree's own task alone.
5. **The order.** After T122 (the lane's rule, whose split it reuses) and 451 T305 (pool holds).
6. **The exits.** Green: the hand-in tests (`left/hand_in/tests.rs`) and the first tier of `reviews` and `land` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Measured 2026-11-28 (the commands' own result lines): `make rust-test CRATE=rust/gate/crates/reviews ONLY=reviews::ledger_passes::left::hand_in`: 3 passed (1 failed, 1 passed on the old code, the third test's functions not yet written); `make builder-checks` green on reviews (226 tests) and land (239).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A builder is no longer refused at `make builder-done` (its turn spent, the session interrupted to write rows, the hand-in rerun) on passes none of its tasks owes; the session's push still refuses them.

**Decisions.**
- D1: the rule lives in `reviews` beside T122's, not in `land`: one reading of whose a pass is (451 T231), and `land`'s ask is unchanged. Chosen over a `--hand-in` flag passed by `cheap.rs`, which would thread the pass's mode into `ledger_refusal` and be a second thing a run could claim.
- D2: no variable and no flag marks a hand-in; the registry does. The ask must name its landing, and the ledger's repository must be a tree the registry holds for that feature's number and every task named. So the property T122 pinned holds by construction: nothing a caller sets changes the refusal, and a tree held for another task, another feature, nobody or the lane refuses as before (each pinned).
- D3: the push is unchanged from every tree. It names no landing, so it is no hand-in: a `make land` run by hand inside a pool tree would have its first pass narrowed and still be refused on every pass at its push, so the rule opens no escape there.
- D4: the tasks named are a SUBSET of the tree's hold, not its equal: a bundle's tree (`T=a,b`) handing in one of its tasks is that task's hand-in; the bundle's other task's passes are left to it as another open task's already. A landing naming a task the tree does not hold is not a hand-in (pinned).
- D5: an Unowned pass is left, never refused, as under the lane (T122 D3): the builder cannot write it, and the session's push refuses it. A plan review of a task ticked since reads Unowned and goes the same way (the replay's third pass).
- D6: `Env` is unchanged (T122's D4 gave it the lane's field, touching `pages` and `measure`): the registry is read from the ledger's repository, so no crate outside `reviews` changes but `land`'s comment.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T125 to T125 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T126 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T126 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T129 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T129 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T127 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T127 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T143 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T143 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T144 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T144 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T108 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T108 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T109 to T109 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T110 to T110 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
