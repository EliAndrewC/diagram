# Implementation Plan: a develop branch - a standard layout in place of the session-named clone

**Branch**: none (main, in the session clone `diagram-backlog` until step 8 moves the coordinator out of it) | **Date**:
2026-12-01 | **Spec**: `specs/463-develop-branch-layout/spec.md`

**Input**: `spec.md` (FAITHFUL, 2026-11-28: the started-now amendment's round 2, after the first spec's round 3; amended
2026-12-01, its out-of-date line on origin restated, that amendment FAITHFUL in this cycle's round 1, 2026-12-01), and
`request.md`, read whole: the GM's words of 2026-11-28 and "The GM's request (2026-12-01)" - his go-ahead, verbatim: "Yeah,
let's definitely do the develop branch layout, with the ten open bug fixes interleaved beside it". The two other passages that
section quotes are fragments of ONE message of his, the same day, about feature 466's tasks, whole in
`specs/467-guard-hook-correctness/request.md`: "Looking over the tasks moved to 466 I want those done as well. However, I worry
that that is too many tasks for a single feature. because I think that we can run into issues when features grow too large. So
why don't you actually split the feature into many features ..." - his remedy for 466 was the split into 467 to 474, not a
form of `tasks.md` - and, in it, of this feature: "I would expect that you might need to give priority to the develop branch
refactor just because there might be challenges to having literally anything else worked while that is in progress. And I do
think that that one is a higher priority than the rest, but other than that, you can work things in whatever priority order
the scheduler and existing prioritization mechanisms indicate" (D9 and Q3 carry the priority, The sizing and Q2 the size).

## Summary

Today every tool stands on one shape: `/diagram` is a mirror of `main`, the coordinating session works in a clone named for the
session (`/diagram/.clones/diagram-backlog`), and the builder pool, the correctness tier and the lane are worktrees of that clone,
`<clone>-b<N>`, `<clone>-check`, `<clone>-land`. The clone's git directory is the store the tiers move by compare-and-swap
(`staging`, `develop`, `refs/l7r/*`) and the home of every log, the lane's among them. The spec's layout (FR-002, variant (b),
the GM's choice): `/diagram` the one checkout, clean on `main`; every worktree off it; no clone.

Git cannot hand a worktree from one repository to another, and the tiers' swaps need ONE ref store, so the move is made in
three kinds of step, in this order:

1. **The tools learn both shapes** (steps 2 to 6): one resolver answers "the main checkout", "the git common directory", "the
   coordinator's tree" and "where a tree of a role is made", from git and the pool's registry, never from a name. Under today's
   shape it answers what the tools answer now, so each of these steps lands and moves nothing on disk.
2. **The move** (steps 7 and 8, last, by FR-008): the new trees are made off `/diagram` and warmed while the old pipeline runs
   (additive); then ONE short cutover, with the lane held between batches and the old pool's trees free, fetches the refs, copies
   the state into `/diagram`'s git directory and rewrites the registry, so the next hand-in lands from the new trees.
3. **The rest on the new ground** (steps 9 to 13): task branches in place of the done refs, the documents, the old shape's arms
   removed, the clone parked, and last the park deleted.

**The sizing.** A builder's brief is one task, at most three jobs (`CLAUDE.md`), and a task past about three files is split
(`docs/process-decisions.md`, the brief's sizing, decided 2026-11-26). The census below names 147 code files and about 230 test
files that hold the old shape, and one more code file by its git call (`no_branch_hooks/main_push.rs`; 47 others that ask git
for the common directory or the tree's top need no unit, each named with why in FR-004's list), so a step is not a task: each step lists its UNITS, each unit one task of at most three files (with
those files' own tests) and at most three jobs, each tagged `research: rendering` (tooling). The units of a step run in the pool at once,
but for the chains a step names (units of one module, which share a suite, land in order), beside the ten open bug fixes (the GM,
2026-12-01, `request.md`). Steps 7, 8, 12 and 13 are operations
the coordinator runs with the migration's command (D6), each one unit, each landing a commit (its record) through the route.

**From steps to tasks: a rolling `tasks.md`, the session's own measure.** The units come to 152 tasks (counted 2026-12-01,
method: the units this plan's steps list, one task each; 151 before step 4's unit S0 was added the same day; step 10's "D14 onward" not counted, its number step 1's to set - at
most 8, the 24 `dev/audits/` files three to a unit). The GM's "too many tasks for a single feature" (2026-12-01) was said of
feature 466's tasks, and his remedy there was a split into features (Input); it is not answered here. `tasks.md`, written after
this plan's review is FAITHFUL (not now), is a ROLLING plan - the session's own measure, not his: it limits how many of 463's
tasks are open at once, not the feature's size, which stays 152 tasks under one plan (step 10's "D14 onward" not counted). Whether 463 is to be split as 466 was is
put to him (Q2); filing a feature needs his approval (feature 377), so the session neither splits it nor reads his words as met.
The rule: step N's tasks are written when step N's precondition stands, and every step not yet due has one task line, "write
step N's tasks when step N's precondition stands". Written first: step 1, whose precondition stands, and - the session's
choice, step 2's precondition being step 1's one unit - step 2 (U1, L0, G1 to G8, H1 to H15: 25 tasks). Steps 3 and 4 come due
together when L0 lands (their precondition, not all of step 2), 34 tasks more; step 5 when steps 2 to 4 have all landed; each later step when its own
precondition stands. A cap of about 30 open tasks (a GUESS knob, the session's figure) yields wherever a precondition allows
more, as at L0's landing. The plan stays whole: every step's units stay named here, and each step's tasks are written from them
when its line comes due.

**The pause.** Step 8 is the only step that stops anything, and in two places, both the same pause: its cutover, and its
restore, which runs under D7's precondition mirrored (every NEW tree free, the lane held). In each, handouts pause until the
trees it needs free are free (D7) and the lane is held between batches for its minutes. It is named here as the one exception
to "no step leaves the lane or the builder pool unable to run", for spec-fidelity to rule on; its minutes are recorded.

## Technical Context

**Language/Version**: Rust (the workspace's pinned toolchain, `rust/Cargo.toml`); bash for the Makefile and the scripts.

**Primary Dependencies**: the guard's `rust/guard/shared` (`session.rs`, `tiers.rs`, `builder_pool.rs`, `tree.rs`) and its guards
(`no_branch_hooks.rs`, `main_tree_hooks.rs`, `clone_sync_hooks.rs`, `builder_pool_hooks.rs`, `scratch_sweep_hooks`); the gate's
crates `task` (`builder_tree.rs`, `builder_done.rs`), `land` (`branches.rs`'s `advance`, `carry.rs`, `backup.rs`), `lane` (the
runners), `measure` and the other readers of the common directory (the units below); the scripts `sync-with-main.sh`,
`scripts/gates/l7r-gate.sh`, `scripts/hooks/l7r-guard.sh`, `scripts/hooks/lib/tool-source.sh`, `take-tip.sh`, `state-sync.sh`,
`land-tooling.sh`. No outside dependency is added and no crate: the migration's command is a module of the `task` crate (D6).

**Storage**: files in the git common directory, today `/diagram/.clones/diagram-backlog/.git`, after the cutover `/diagram/.git`:
the lane's log `l7r-lane/` (`lane.jsonl` 3,407 rows, `repairs.jsonl` 103, `findings.jsonl` 175, observed 2026-12-01, method:
`wc -l`), the registry `builder-pool.json`, the refs `refs/heads/{staging,develop}` and `refs/l7r/*`, and the rest of its entries
(logs, locks, caches; step 1's inventory lists every one). Host state in `/diagram/.clones/`'s dot entries (`.sync.lock`,
`.session-clones/`, `.tools/`, `RESEARCH-CLAIMS.md`, the render-sync status files). The migration's record:
`specs/463-develop-branch-layout/migration.md`, begun by step 1 and appended by each step before the step lands.

**Testing**: each changed crate's tests at 100% line coverage, red first (`make rust-test CRATE=<dir>`); each changed guard's
suite (`tests/hooks/test-<guard>.sh`, `make hooks-test`); scratch worlds in both shapes - today's (a mirror, a clone, pool trees)
and the new (a checkout with `.worktrees/` off it) - built as the lane crate's `runner/run/tests/switch.rs` builds its world, with
a local bare `origin`.

**Target Platform**: the Linux container the sessions run in.

**Project Type**: the project's own tooling (guard, gate binary, scripts, Makefile targets, documents).

**Performance Goals**: none of throughput: the spec closes on no threshold (US2). What the move costs is counted: the drain at the
cutover (minutes the pool took no handout), the lane's held minutes, the cold builds of each new tree (FR-007).

**Constraints**: `main` moves only on a green run of the full gate over exactly what lands (FR-005); no history rewritten - no
rebase, squash, amend or force push, every ref carried fast-forward only (US3); a hand-in that conflicts or fails its own checks
never reaches `develop`; no tree removed while it holds work found nowhere else; `/diagram` stays clean on `main` (`git -C
/diagram status --porcelain` empty) at every step; `/diagram`'s `origin` remote left as it stands (`docs/session-clones.md`,
stop-work step 4, the GM 2026-10-03); render-sync keeps writing `/diagram`'s renders in place.

**Scale/Scope**: one coordinating session; the pool's builder count 6 (`dev/switches.json`, `builders`) and 8 registered trees
(6 builders', the lane's, the correctness tier's), 10 worktrees in all with the clone and `-review` (observed 2026-12-01, method:
`git worktree list`, `builder-pool.json`). Several coordinating sessions at once: out of scope (spec).

**Single-artifact target**: N/A - no generator change, nothing draws a map. The two-step rule's analogue: every move is run on a
scratch world first (step 6) and on the live layout second (steps 7, 8, 12, 13), each its own task with its own verification.

**Performance bookends**: N/A - no engine stage with a work budget is touched (`make work-budget` counts the map stages).

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XI**: N/A - no pool content, no setting prose, no kanji.
- **IV, V**: PASS - no SOURCE block is added or moved; no task edits `request.md` here or in 466 (both the GM's writing).
- **VI**: PASS - every step names its verification; a code unit's is its files' tests red first and the guard suites, then the
  gate at its landing; a move step's is the migration's check (`make layout-check`) before and after, FR-007's checks, `git -C
  /diagram status --porcelain` empty on `main`, and the next hand-in landing through the route then in force (SC-006).
- **X**: PASS - new code owes 100% of its lines from its own tests (the project's CONVENTION); no function past 100 lines; the
  resolver is a new file (`rust/guard/shared/src/layout.rs`) and the migration's command a new module (`builder_tree/layout/`), so
  no census file grows past 1,000 lines by this feature - a unit that would says so in its task. Every knob is a named constant or
  a switch-record knob with its label beside it (D1, D5, step 13).
- **XII**: N/A - nothing a generator asserts about the world; every task is `research: rendering`. Each tooling decision below is
  labeled (measured / observed / CONVENTION / GUESS knob / the easier route).
- **XIII**: PASS - the baseline before the first edit, in a detached worktree (`git worktree add --detach`), never a stash: `make
  rust-test CRATE="rust/guard rust/gate/crates/task rust/gate/crates/land rust/gate/crates/lane"` and `make hooks-test
  HOOKS_ALL=1`, their counts recorded by step 1 in `migration.md` (not yet taken: the number is step 1's, before any edit). What
  each change is held to: its tests, its callers (the coordinator's commands, the lane and the tiers landing as before), the guard
  suites in both shapes, and FR-007's checks; a different path in a log line is not a regression.
- **XIV**: PASS - found while reading, each to be fixed where found (none misbehaves today; each would in the new shape):
  `main_tree_hooks.rs`'s `mirror` cuts the tree's top at `/.clones/`, so in a tree under `/diagram/.worktrees/` it would take the
  tree itself for the mirror (unit H1); `tiers::clone_of` reads the switch record from the common directory's parent, which after
  the cutover is `/diagram`, the clean `main` checkout, not the coordinator's tree - a wrong base read, against FR-006 (unit G1);
  `builder_pool::across` reads `<dir>/.git/builder-pool.json`, which is a file in a worktree (unit G2); the carry's rule "ONLY IN
  THE CLONE" (`land/carry.rs`, 451 T404) means the common directory's main worktree, which after the cutover is `/diagram` - the
  carry would run nowhere it may (unit T7); the lane crate's `snapshot.rs` takes the common directory's parent for the clone in
  `tools()`, which after the cutover would run `/diagram`'s `tool-source.sh` against `/diagram` (unit T28; found by spec-fidelity,
  2026-12-01); `scripts/gates/verify_wait.sh` reads `$root/.git/verify-gate.log`, and in a worktree `.git` is a file (unit S6).
- **XV**: PASS - the units of steps 2 to 6 are each usable alone (they move nothing on disk); a blocked unit stops only what
  depends on it.
- **XVI**: PASS, with the readings named for spec-fidelity's plan review (each the session's, none the GM's): (a) D1 - the trees
  under `/diagram/.worktrees/`, the coordinator's named `coordinator`; (b) D1 - the coordinator's tree detached, not on `develop`,
  a departure from the answer he heard before his "Okay, that sounds good" (2026-11-28), disclosed in D1 with why;
  (c) D2 - FR-004's "a guard and the layout it guards change in the same step" met by construction: every guard and tool reads the
  layout from one record (the registry), so the cutover changes the record and they follow at once; where a guard's rule itself
  changes (H2's name routing, B3's task branches in step 9), the rule and its layout land in one unit or come into force by
  one switch (`hand-in-ref`); (d) D4 - the
  builders' trees made anew off `/diagram`, their caches cold and counted, where keeping the old paths would keep the session's
  name in every tree; (e) D5 - "No feature branches" (the GM 2026-07-27) stands for a session; only the pool's handout makes a task
  branch; (f) D7 - the cutover waits for the old pool's trees to be free, US3's "or the move waits for it", and its restore for
  the new trees, the one pause in its two places (Summary); (g) D8 - a clone other than the coordinator's is parked only when its
  work is found elsewhere, else the GM is told; the pages clone's role moves to a worktree; (h) The sizing - `tasks.md` rolling,
  each step's tasks written when its precondition stands, the session's own measure of the tasks open at once, NOT an answer to
  his "too many tasks for a single feature" (2026-12-01, said of 466's tasks), which is put to him as Q2; the cap of about 30 a
  GUESS. None drops a requirement. D9 settles nothing: the priority he gave 463 against the scheduler's class lines is his (Q3).
- **XVII**: N/A - no README.
- **XVIII**: PASS - each new refusal (the handout paused for the cutover, an edit in the parked clone, a hand-made `task/` branch, a
  removal of a tree holding work, a `layout-move` whose precondition fails) ships with a test that fails when the refusal is
  deleted, and the gate runs it.
- **XIX**: N/A - nothing placed on a map.

No gate is DEFERRED.

## Design decisions

### D1 - the layout's names (FR-002)

| what | today | after |
|---|---|---|
| the checkout | `/diagram`, a mirror of `main` | `/diagram`, the one checkout, clean on `main`; common dir `/diagram/.git` |
| the coordinator's workspace | `/diagram/.clones/<session name>`, a clone | `/diagram/.worktrees/coordinator`, a worktree, detached |
| a builder's tree | `<clone>-b<N>` (and `-t269` to `-t271`, adopted), detached, a done ref at hand-in | `/diagram/.worktrees/b<N>`, on `task/<feature>-<tasks>` while held (D5) |
| the correctness tier | `<clone>-check` | `/diagram/.worktrees/check` |
| the lane (`develop` to `main`) | `<clone>-land` | `/diagram/.worktrees/land` |
| the review trees | `<clone>-review` | `/diagram/.worktrees/review` |
| the page sessions' workspace | `/diagram/.clones/diagram-backlog-pages`, a clone whose remote `backlog` is the session clone | `/diagram/.worktrees/pages`, a worktree, detached; the clone parked at step 12 (D8) |
| host state | `/diagram/.clones/.<name>` | `/diagram/.worktrees/.<name>`, each moved in the step that moves its last reader |

`.worktrees/` is gitignored as `.clones/` is, by unit S1 (step 4), so `/diagram` stays clean when step 7 makes the first tree
there. The directory and the coordinator's name are constants of `layout.rs`, `TREES_DIR` (`.worktrees`) and `COORDINATOR`
(`coordinator`), read there only. Label: CONVENTION (the spec leaves the name to the plan). `.worktrees/` over keeping
`.clones/`: an outside reader (US1) would read `.clones/` as clones. The role over a branch name: the tree is on no branch.

The coordinator's tree is detached, as the clone's HEAD is today: `main` is checked out in `/diagram`, and git refuses a branch
checked out in two worktrees; `staging` and `develop` are moved by `update-ref` swaps (`land/branches.rs`, `advance`), which leave
a worktree with the branch checked out on a stale index. Filing stays `make file-staged` (464 T61). Label: the easier route
(today's rule kept).

**A departure, disclosed.** The answer the GM heard before his "Okay, that sounds good" (2026-11-28, `request.md`, "What the
session had answered between the second and third") was: "one worktree named `develop` on the `develop` branch is the
coordinator's workspace" (the spec's Decisions quote that passage with these words cut by an ellipsis). This plan builds a tree
named `coordinator`, detached, not that one. Why: that answer came before the three-branch decision (461 FR-012, his "let's go
with option 3", that evening). Under it `develop` is moved only by the correctness tier's `update-ref` swap, after a green
run, and the coordinator files onto `staging`; a workspace with `develop` checked out would stand on a stale index after every
swap, and a commit made there would put work on `develop` past the tier that guards it. A tree named `develop` on no `develop`
branch would mislead the reader US1 serves. It is a narrowing of his approved words, for spec-fidelity to rule on and for the
session to name to him.

### D2 - one resolver, `rust/guard/shared/src/layout.rs` (FR-004)

One module answers, for a path: the main checkout; the git common directory (read from the `.git` file's `gitdir` and the
worktree's `commondir`, no process started, as `Session::main` walks today); the coordinator's tree (the registry's reserved
entry `coordinator`, D3; where none, the common directory's parent - today's clone); the switch record's home (the coordinator's
tree); "the tree the carry runs in" (the coordinator's tree, where today's rule says the clone); and where a tree of a role is
made (`<clone>-<role>` today; `<checkout>/.worktrees/<role>` once the registry names the checkout's trees). The guard and the gate
both read it (the guard reaches no gate crate; the gate already depends on `l7r_shared`). Each unit of steps 2 to 4 switches its
files' derivations - `split("/.clones/")`, `common.parent()`, `join(".git")`, `format!("{name}-b{n}")`, `<clone>-land`, "only in
the clone" - to the resolver, and adds its files' new-shape cases to their tests. Label: the easier route - the both-shape answer
lives in one file, and step 11 deletes its old arm there.

### D3 - the registry names the coordinator's tree

`builder-pool.json` gains a third reserved holder, `coordinator` (beside `lane` and `check`, 461 D1 and D20): never free, never
handed out, outside the cap, kept by the sweep. No entry is written before step 8, which writes it as
`/diagram/.worktrees/coordinator`; until then the fallback (the common directory's parent) answers today's clone. The guard's name routing (`Session::clone_dir`, unit G1)
answers the registry's coordinator tree first and the claim map (`.clones/.session-clones/<id>`) only where the registry has
none, so a session needs no particular name once step 8 has run (US1).

### D4 - trees made anew off `/diagram`, caches cold and counted (FR-007)

A builder's cache is `~/.cache/l7r-cargo-target/<the tree's directory name>` (`scripts/gates/l7r-gate.sh`, `TARGET`), and cargo's
fingerprints hold the absolute path: a moved tree goes cold, its tool build 0.11 s to 66.5 s and the guard's test build 0.08 s to
41.7 s (measured 2026-11-26, method: the header of `rust/guard/shared/src/builder_pool.rs`); a first closing-checks run cold took
14 to 30 minutes against about one warm (observed 2026-11-26, method: `docs/process-decisions.md`, "Two code builders at once").
The old trees cannot be moved into `/diagram`'s repository in any case, so the new ones are made with `git -C /diagram worktree
add --detach`, and step 7 warms each (the tool build and the guard's test build) BEFORE the cutover, while the old pool still
lands. The record states, per tree, the two builds' minutes and the disk its cache took, before step 7 lands (US3). Keeping the
old paths (`/diagram/.clones/diagram-backlog-b1` as a worktree of `/diagram`) would keep the caches warm and the session's name
in every builder's path; not taken, by US1. Disk: 200 GB free on `/diagram`'s volume (observed 2026-12-01, method: `df -h`); the
caches observed 2026-11-27 were 39 GB (`-land`), 16 GB (`-b1`) and 104 GB (the clone's) (461 plan D1, method: `du -sh`); step 1
measures every cache, and step 7 warms trees in turn, each only where the sweep's disk floor still stands after it, the rest
warmed on first use and counted.

### D5 - task branches in place of the done refs (FR-002, step 9)

The handout (`make builder-tree`) makes `refs/heads/task/<feature>-<tasks>` at the base the knob sets (`start-base`) and checks it
out in the tree; `make builder-done` commits on it where it wrote `refs/l7r/done/<feature>-<task>`; the hand-in, the correctness
tier and the lane read the branch, and still read done refs while any stands, so nothing in flight at the switch is dropped. The
branch is deleted where the done ref is deleted today: at the carry's verified end (`land/carry.rs`, the function that deletes
the refs `make builder-done` kept), when the work is in the history it was carried onto or returned as a repair. The builder's own
commit is then reachable from no ref, as a done commit is today - the hand-in is a new application of its diff (461 plan D3),
so the work is on `main`, not that commit. The switch-record knob `hand-in-ref` (`branch` | `done-ref`, added to
`tiers.rs`'s `KNOBS`, set by `make tiers SET=hand-in-ref=<value> REASON="<why>"`; it lands at `done-ref` and is set to
`branch` once step 9's units have landed) is the rollback:
`done-ref` returns the handout to today's form, and the reader of both stays. The no-branch guard allows a `task/` branch made
by the handout's own command and keeps refusing a branch a session makes by hand (`NO_BRANCH_OK` still its escape): "No feature
branches" (the GM 2026-07-27) is a session's rule and stands. Label: the easier route; the knob is a switch, with no number to
guess.

FR-006 holds through it: the base stays the `start-base` and `hand-in-base` knobs in the switch record, read from the
coordinator's tree (D2) in every shape.

### D6 - the migration's command: `make layout-check`, `make layout-move STEP=<s>`, `make layout-restore STEP=<s>`

A module of the `task` crate beside the pool's code (`builder_tree/layout/`), the pool being the one writer of trees (451 T285).
`STEP` is `trees` (step 7), `cutover` (step 8) or `park` (step 12). `layout-check` writes nothing: it prints every precondition
of the next step with its state and fix, every action it would take, and FR-007's checks as they stand. `layout-move` refuses,
nothing written, while any precondition does not stand (the form of `make tiers-staged`'s refusals). `layout-restore` undoes a
step while its park stands. Every ref it carries is fetched without `+` (a non-fast-forward is refused, never forced); every
file it moves is checked by rows and SHA-256 before the old copy is renamed `<name>.moved-463` (never deleted) and made
read-only, so no writer appends to it. Each run writes a `layout` line on the lane's log.

### D7 - the cutover's preconditions, and the drain (US3, FR-007)

`layout-move STEP=cutover` runs only when: the lane is held (`make lane-hold`) with no batch open; the correctness tier has no
run in flight; every tree of the old registry but the reserved ones is free (no task holds it) - so every builder's work is
either handed in (its done ref waiting, carried by the fetch) or not yet begun; the clone's own tree is clean (the coordinator
files or commits first); the new trees of step 7 exist; no ref of the same name in `/diagram` points elsewhere. To reach "every
tree free", the coordinator pauses handouts (`make layout-pause`; `make builder-tree` then refuses, naming the cutover, until
`make layout-unpause` or the cutover's end) and the held trees finish their tasks - the bug fixes in flight among them. The
minutes the pool took no handout are the drain's cost, recorded. Label: US3's "or the move waits for it"; its length is unknown
before it is run (GUESS: under one task's length, about an hour, a figure to be replaced by the measured one).

### D8 - clones other than the coordinator's (SC-002)

`/diagram/.clones/diagram-research` holds 34 commits not on its `origin/main` as last fetched (observed 2026-12-01, method: `git
log --oneline origin/main..HEAD | wc -l`; its remote-tracking ref may be stale), and `/diagram/.clones/diagram-backlog-pages` is a
clone whose remote `backlog` is the session clone. Step 1 settles, for each, whether its work is reachable from `origin`. A clone
whose work all is is parked with the session clone (step 12); one that holds work found nowhere else is named to the GM in step
1's record and left standing until he rules - parked, never deleted, by this feature. For `diagram-research` the question is
put to him now (Open questions, below).

The pages clone is not kept as a clone (FR-002's "no clone at all", SC-002): its role, the page sessions' workspace
(`scripts/pages/page-session.sh` runs them in the tree it is started from), moves to a worktree, `/diagram/.worktrees/pages`
(D1), made by step 7 and taken up at step 8; `page-session.sh` and `pull-queue.sh` are pointed at it by units S5 and S6. A page queue,
`pull-queue.sh`'s `<clone>-<n>` clone today, is not kept a clone either: S6 makes it a worktree, `/diagram/.worktrees/queue-<n>`,
whose commits `pull-queue.sh` merges from its HEAD in the one repository (no queue clone stands today, observed 2026-12-01,
method: `ls -d /diagram/.clones/*/`). Label: the easier route, for the same reason. The
clone is then read by nothing and is parked at step 12 by this section's rule: only when all its work is reachable from
`origin` or `/diagram` (it held 19 commits not on its `backlog/main` as last fetched, observed 2026-12-01, method: `git log
--oneline backlog/main..HEAD | wc -l` in that clone; step 1 settles where each is), else named to the GM and left standing.
Label: the easier route - the one reading that needs no exception to FR-002.

### D9 - handout priority: 463 first, as far as the record ranks it; the rest is his to rule (Q3)

Every handout path asks one ranking, `ranked` (`rust/guard/shared/src/builder_queue/policy.rs`), set by
`dev/builder-policy.txt`, whose lines "Only the GM's words set". Its rank: a class first (`class perf`, then `class bugfix`),
then a feature's form, then the caller's own feature, then the features' name order. The file has no line for 463 (observed
2026-12-01, method: reading it). So, as the record stands: name order puts 463's tasks ahead of the unclassed tasks of 467 to
474; but every open `[perf]` and `[bugfix]` task outranks every 463 task - 9 `[perf]` and 6 `[bugfix]` in 467 to 474
(measured 2026-12-01 at `2b6fedf7c6` by spec-fidelity and again by the drafter at `2b6fedf7c6` and `05cd019b01`, method:
`grep` of the `- [ ]` lines of each `tasks.md` as committed there), beside the ten bug fixes of 462 he asked be interleaved.

His two sets of words stand against each other there: 2026-11-28, the `class bugfix` line's "performance fixes and
process-based bugfixes get priority over everything else regardless of what feature they are attached to"; 2026-12-01, of 463,
"I do think that that one is a higher priority than the rest, but other than that, you can work things in whatever priority
order the scheduler and existing prioritization mechanisms indicate". The plan does not settle which governs: it is put to him
(Q3). Until he rules, the record stands as it is (the session writes no line of it), and 467's SC-002 ("no task of this feature
takes a builder while a ready task of 463 waits for one") is not met by the scheduler for 467's class tasks. What follows from
each answer: if 463 is to rank above the class lines, `ranked` has no form for that today, so a task of this feature adds one,
red first, with a line carrying his words; if the class lines stand, a line `463 all note=<his 2026-12-01 words>` ranks 463
first among the features' forms, and 467's SC-002 needs 467's own amendment for its class tasks. Either line is written only with
his words. Label: his to decide; nothing here is the session's reading of which words govern.

## FR-007's four places

| what | before | after | the check that shows it came through |
|---|---|---|---|
| the lane's log | `/diagram/.clones/diagram-backlog/.git/l7r-lane/` (`lane.jsonl`, `repairs.jsonl`, `findings.jsonl`, `attempts/`, `read-mark`, `backup-push.json`) | `/diagram/.git/l7r-lane/` | rows and SHA-256 of each file equal after the copy, before a runner starts; the old directory renamed `l7r-lane.moved-463`, read-only; feature 461's US7 counts (`make tier-counts`) over a window ending at the cutover give the same numbers before and after it, and over a window spanning it count each row once |
| the pool's trees | registry `/diagram/.clones/diagram-backlog/.git/builder-pool.json`; trees `/diagram/.clones/diagram-backlog-{b1,b2,b3,t269,t270,t271,check,land}` | registry `/diagram/.git/builder-pool.json`; trees `/diagram/.worktrees/{b1..b6,check,land,coordinator}` | at the cutover every old builder tree is free (D7); an old tree is parked (step 12) only when `git status --porcelain` is empty and its HEAD is reachable from a ref of `/diagram` or `origin` - else the step waits and names it |
| the build caches | `~/.cache/l7r-cargo-target/diagram-backlog{,-b1,...}` | `~/.cache/l7r-cargo-target/{coordinator,b1,...}` | cold by D4: each new tree's two builds' minutes and its cache's size in `migration.md` before step 7 lands; each tree's first closing-checks minutes read from the gate's record after |
| the hand-ins in flight | `refs/l7r/{done,hand-in,base,held,kept,fixup-ended,batch}/*` and `refs/heads/{staging,develop}` in the clone (11 done refs, observed 2026-12-01, method: `git for-each-ref refs/l7r`) | the same names in `/diagram/.git` | `git for-each-ref refs/l7r refs/heads/staging refs/heads/develop` in both lists the same names at the same commits; at step 8's close each done ref carried has reached `main` or a `repairs.jsonl` row |

The rest of the common directory's state moves by the same rule. 22 of its entries have a namesake in `/diagram/.git` (among
them `check-passes.jsonl`, `checks-open.json`, `escalation-state.json`, `l7r-cache`, `l7r-events`, `pairing-state.json`,
`tool-usage.jsonl`; observed 2026-12-01, method: `comm -12` of the two listings), and some of `/diagram`'s are written today too
(`l7r-events` at 06:31 and `tool-usage.jsonl` at 08:17 that day, observed by `stat`), by hooks run from `/diagram`. So no single
rule is assumed: step 1 lists every entry with its rule - an append-only log both copies write is merged (the clone's rows
appended to `/diagram`'s, the count after the sum of the two), a state file only the clone writes is moved in (`/diagram`'s
renamed `<name>.pre-463` and kept), a dead log is left - and nothing is dropped by step 8.

## The steps

Each step: its precondition, its units (each a task), verification, how the pipeline runs after, rollback. "Lands" means:
through the route to `main` in force at the time - today a hand-in onto `staging`, the correctness tier, the lane. The rollback
of every code unit is a revert filed onto `staging` (`make file-staged`), never a rewrite; a guard that passes its self-check
but refuses good work is stood aside by its escape (`MAIN_TREE_OK`, `NO_BRANCH_OK`, each with a reason) until the revert lands,
built from `develop` within minutes (464 T62).

### Step 1 - the baseline and the inventory (one unit, records only)

- **Precondition**: FR-008's - a hand-in has passed `staging`, `develop` and `main`. Observed 2026-12-01 (method: the lane's
  log): the hand-in `7409c9b13b` (358 T08 T15, on `staging`) was the correctness tier's snapshot `check-479` at 12:06:56Z, its
  run green and `develop` moved at 12:07:44Z, the lane's batch `lane-66` (mode `snapshot`) at 12:18:39Z and landed on `main` at
  13:17:15Z (`git merge-base --is-ancestor 7409c9b13b origin/main`). The unit writes that trace in `migration.md` (SC-006).
  No precondition on the research-pointer check's fix, 467 T28: it landed at `74f7853c7d` and cured the check's misread of the
  gate's research crate's source path (`rust/gate/crates/research/src`) as the retired research page directory, so the lists
  of steps 1, 10 and 11 may write that path with or without its trailing slash.
- **Unit U1** (three jobs): (1) the XIII baselines in a detached worktree, and all four of FR-004's commands (below) re-run, their
  counts recorded, and every hit in no unit of steps 2 to 4 given, before step 2 starts, either a unit (a new one, or a file
  added to a unit with room) or a reason named with it, as FR-004's list names the 47 git calls' (so that a file landed between
  the plan and step 1 does not escape the migration, as `research_pointers.rs` first did); (2) the inventory: every entry of the clone's git directory and of `/diagram/.clones/`'s dot entries with its rule
  (FR-007), every cache's size, the disk free, and each census document classed current or history; (3) the other clones (D8),
  each with its finding.
- **Verification**: `migration.md` holds each figure with its date and method, and each of the four commands' hits in no unit
  with the unit it was given or its reason; this plan's lists of steps 2 to 4 hold every unit so given (an edit of the plan, in
  the unit; where these are recorded is the drafter's choice, not the reviewer's words); the spec lint clean.
- **Pipeline after**: unchanged. **Rollback**: a revert (a record).

### Step 2 - the resolver, and the guard on it (D2, D3)

- **Precondition**: step 1 landed. L0 first; the other units after L0 lands, at once but for one chain: H3, H13, H14 (the
  sweep, one suite) land in that order.
- **Unit L0**: `layout.rs` with its tests in both shapes, and the reserved holder `coordinator` among the registry's holders. It
  writes no entry: until step 8 writes one, the resolver's fallback (the common directory's parent) answers today's clone.
- **Units** (each: its files' derivations switched to the resolver, their tests' new-shape cases red first; at most three files); `shared/` is `rust/guard/shared/src/`, `guards/` is `rust/guard/src/guards/`, and step 3's paths start at
  `rust/gate/crates/`):

  - **G1**: `shared/session.rs`, `shared/tiers.rs`
  - **G2**: `shared/builder_pool.rs`
  - **G3**: `shared/tree.rs`, `shared/tree/verdict.rs`, `shared/tree/written.rs`
  - **G4**: `shared/builder_queue.rs`, `shared/builder_queue/facts.rs`, `shared/builder_queue/policy.rs`
  - **G5**: `shared/guards/event_log_hooks.rs`, `shared/guards/event_log_hooks/fields.rs`, `shared/guards/set_down_hooks.rs`
  - **G6**: `shared/lane_wake.rs`, `shared/parked.rs`, `shared/records.rs`
  - **G7**: `shared/checks.rs`, `shared/consulted.rs`, `shared/usage.rs`
  - **G8**: `shared/builder_queue/repairs.rs`, `shared/speckit/marks.rs` (`main_top`) - each takes the common directory's parent
    for the clone
  - **H1**: `guards/main_tree_hooks.rs`, `guards/no_branch_hooks.rs`, `guards/no_branch_hooks/main_push.rs` (the clone taken as
    the script's grandparent, and its `--git-common-dir` read)
  - **H2**: `guards/clone_sync_hooks.rs`, `guards/clone_sync_hooks/settings.rs`
  - **H3**: `guards/builder_pool_hooks.rs`, `guards/scratch_sweep_hooks/sweep/evict.rs`, `guards/scratch_sweep_hooks/sweep/cargo.rs` -
    the sweep keeps the trees and caches `/diagram`'s registry names, as it keeps the clone's (`evict.rs`'s `kept` and `active`
    read the registries under `.clones/` only today), so step 7's warm caches are not taken before step 8
  - **H4**: `guards/agent_model_hooks.rs`, `guards/archive_first_hooks.rs`, `guards/blocked_fetch_hooks.rs`
  - **H5**: `guards/builder_brief_hooks.rs`, `guards/builder_stop_hooks.rs`, `guards/case_tables/repo_safety.rs`
  - **H6**: `guards/check_bundle_hooks.rs`, `guards/context_cap_hooks.rs`, `guards/coordinator_hooks.rs`
  - **H7**: `guards/engine_freeze_hooks.rs`, `guards/escalation_hooks.rs`, `guards/escalation_hooks/promise/defer.rs`
  - **H8**: `guards/finished_run_hooks.rs`, `guards/finished_run_hooks/runs.rs`, `guards/gate_write_hooks.rs`
  - **H9**: `guards/gm_tree_hooks.rs`, `guards/guard_file_hooks.rs`, `guards/idle_tests_hooks.rs`
  - **H10**: `guards/pair_hooks.rs`, `guards/pair_hooks/dropped.rs`, `guards/measure_hooks.rs`
  - **H11**: `guards/new_file_hooks.rs`, `guards/phase_source_hooks.rs`, `guards/pool_idle_hooks.rs`
  - **H12**: `guards/readme_hooks.rs`, `guards/research_switch_hooks.rs`, `guards/review_round_hooks.rs`
  - **H13**: `guards/scratch_sweep_hooks.rs`, `guards/scratch_sweep_hooks/sweep/trees.rs` (with its test fixture
    `sweep/trees/fixture.rs`), `guards/scratch_sweep_hooks/sweep/leftovers.rs`
  - **H14**: `guards/scratch_sweep_hooks/disk.rs`, `guards/scratch_sweep_hooks/disk/audit.rs`, `guards/stall_watchdog_hooks/pass.rs`
  - **H15**: `guards/workflow_hooks.rs`, `rust/guard/src/suite_tools/messages/worst.rs`

- **Verification**: `make rust-test CRATE=rust/guard` and each unit's guard suites (`tests/hooks/test-<guard>.sh`), against step
  1's counts; today's cases unchanged and green.
- **Pipeline after**: unchanged on disk; the guards answer as before.

### Step 3 - the resolver in the gate's crates

- **Precondition**: L0 landed (the units need no other unit of step 2). One chain: T10, T11, T12 (the lane's `runner/run`,
  one test module) land in that order.
- **Units** (as step 2's):

  - **T1**: `arbiter/src/arbiter/home.rs`, `archive/src/store.rs`, `author/src/claim.rs`
  - **T2**: `checks/src/checks/documents/claude_md_quotes.rs`, `checks/src/checks/documents/one_root_claude_md.rs`, `checks/src/checks/file_scale.rs`
  - **T3**: `checks/src/checks/house_style_delta.rs`, `checks/src/checks/spec_lint.rs`, `checks/src/checks/stale_dirs.rs`
  - **T4**: `ci/src/ci/config.rs`, `ci/src/ci/switches.rs`, `checks/src/checks/research_pointers.rs` (`from_root`, at its
    line 123, counts a path as starting from the repository's root under `.../diagram/.clones/<name>/` only; it also counts
    the new layout's `.../diagram/.worktrees/<name>/`, so that a pointer written from a worktree is still read; found by
    spec-fidelity's round 2 of the plan, 2026-12-01, the file added by 467 T28 at `74f7853c7d`)
  - **T5**: `claims/src/claims/flight.rs`, `claims/src/claims/silent.rs`, `cohort/src/speckit_todo/report.rs`
  - **T6**: `core/src/record/repo.rs`, `diffrun/src/reuse.rs`, `downloads/src/record/downloads/add.rs`
  - **T7**: `land/src/land.rs`, `land/src/land/carry.rs`, `land/src/land/eject_revert.rs`
  - **T8**: `land/src/land/parity.rs`, `land/src/land/route.rs`, `land/src/land/hand_in.rs` (the common directory's parent
    at its line 737)
  - **T9**: `lane/src/end/carry.rs`, `lane/src/review.rs`, `lane/src/runner.rs`
  - **T10**: `lane/src/runner/run.rs`, `lane/src/runner/run/bring.rs`, `lane/src/runner/run/eject.rs`
  - **T11**: `lane/src/runner/run/fixup/stuck.rs`, `lane/src/runner/run/held.rs`, `lane/src/runner/run/other_route.rs`
  - **T12**: `lane/src/runner/run/snapshot.rs`, `lane/src/runner/run/snapshot/alone.rs`, `lane/src/runner/run/snapshot/filings.rs`
  - **T13**: `lane/src/tiers.rs`, `lane/src/tiers/switch.rs`
  - **T14**: `measure/src/measure/audit.rs`, `measure/src/measure/events.rs`, `measure/src/measure/feature_report.rs`
  - **T15**: `measure/src/measure/gatecost.rs`, `measure/src/measure/maps_moved.rs`, `measure/src/measure/sampler.rs`
  - **T16**: `measure/src/measure/task_time.rs`, `measure/src/measure/tool_yield/records.rs`, `measure/src/measure/where_time/columns.rs`
  - **T17**: `owed/src/record/owed/answers.rs`
  - **T18**: `pages/src/research_claims.rs`, `pages/src/runner.rs`, `pages/src/runner/work.rs`
  - **T19**: `plan/src/plan/approach.rs`, `pool/src/maps.rs`
  - **T20**: `record/src/record/reserve.rs`, `record/src/record/sources.rs`
  - **T21**: `reviews/src/reviews/gm_review/listing.rs`, `reviews/src/reviews/ledger_passes/trace.rs`, `reviews/src/reviews/snapshot.rs`
  - **T22**: `reviews/src/reviews/owed.rs`, `reviews/src/reviews/owed/discharged.rs`
  - **T23**: `task/src/builder_tree.rs`, `task/src/builder_tree/standing.rs`, `task/src/set_down.rs`
  - **T24**: `task/src/builder_done.rs`, `task/src/builder_done/whole.rs`
  - **T25**: `task/src/task_add.rs`, `task/src/task_add/held.rs`, `task/src/task_add/released.rs`
  - **T26**: `tree/src/stamp.rs`, `tree/src/state.rs`
  - **T27**: `trials/src/measure/model_trial.rs`, `trials/src/measure/model_trial/case.rs`, `trials/src/measure/popup_rounds.rs`
  - **T28**: `lane/src/end.rs`, `lane/src/snapshot.rs` (each takes the common directory's parent for the clone; `tools()`, Constitution
    Check XIV), `lane/src/runner/clone_of.rs` (the common directory read as "the clone" a hand-in starts in)

- **Verification**: `make rust-test CRATE=<the unit's crates>`, red first for each new-shape case; the lane crate's `switch.rs`
  world unchanged and green.
- **Pipeline after**: unchanged.

### Step 4 - the scripts and the Makefile

- **Precondition**: L0 landed. S0 first; S1 to S6 after S0 lands.
- **Amendment, 2026-12-01 (the coordinating session's ruling on the tasks' draft, for spec-fidelity): unit S0, the resolver
  through the gate binary.** Why: step 4's units are shell scripts and the Makefile, and they cannot call `layout.rs`, a Rust
  module of `l7r_shared` (D2); without a command each would derive the layout in shell again, the derivation D2 puts in one
  file. The ruling: "Add one unit before step 4: the resolver exposed through the gate binary (e.g. `l7r-gate.sh layout <name>`
  printing the resolved path, for the common dir, the coordinator tree, the pool root and the other paths the resolver names),
  with its tests. Step 4's six units wait on it and call it."
  - **S0**: `rust/gate/src/lib.rs` (the `layout` arm), `rust/gate/src/layout.rs` (new), its tests: `l7r-gate.sh layout <name>`
    prints, for the tree it runs in, the answer of each name L0's interface has - `common`, `main-checkout`, `coordinator`,
    `switch-home`, `carry-tree`, `role-tree <role>`, `shape` - read through `l7r_shared::layout` alone, each in both shapes.
    The command's form is the ruling's example, taken as written; the file names are the drafter's choice. The
    ruling's "pool root" is no name of L0's interface (where a builder's tree is made is `role-tree b<N>`); a name for it is
    left to the session, not added here. Verification:
    `make rust-test CRATE=rust/gate`, red first for each name.
  - S1 to S6 each call `l7r-gate.sh layout <name>` where they derive a path today.
- **Units**:

  - **S1**: `Makefile`, `scripts/container/builder-brief.md`, `scripts/container/setup-dev-env.sh`
  - **S2**: `scripts/gates/l7r-gate.sh`, `scripts/gates/review-tree.sh`, `scripts/hooks/lib/failed-open-log.sh`
  - **S3**: `scripts/hooks/lib/tool-source.sh`, `scripts/land-tooling.sh`, `scripts/sync-with-main.sh`
  - **S4**: `scripts/git-askpass-token.sh`, `scripts/take-tip.sh`, `scripts/state-sync.sh`
  - **S5**: `scripts/hooks/l7r-guard.sh`, `scripts/records-move.sh`, `scripts/pages/page-session.sh` (its target: the page
    sessions run in `/diagram/.worktrees/pages`, D8, named like that tree for the clone-sync hooks' routing)
  - **S6**: `scripts/pages/pull-queue.sh` (a queue's clone read as `<clone>-<n>`, beside the clone, and its `.git` as a
    directory; made the worktree `/diagram/.worktrees/queue-<n>`, D8), `scripts/gates/verify_wait.sh` (`$root/.git/` read as a
    directory)

- **S1** also adds `.worktrees/` to `.gitignore` (beside the `.clones/` line). **S3**'s `sync-with-main.sh` keeps the mirror
  step (fetch into `/diagram`'s `origin/main`, fast-forward, under the lock), which in the new shape updates the one
  `origin/main` every tree shares. **S4** sets the push credentials per worktree (`extensions.worktreeConfig`, as the clone has
  it today), so `/diagram`'s `origin` is not changed.
- **Verification**: the scripts' suites (`tests/hooks/test-sync-with-main.sh`, `test-land-tooling.sh`, `test-state-sync.sh`,
  `test-l7r-gate.*.sh`) in both shapes; `make static`.
- **Pipeline after**: unchanged.

### Step 5 - the new shape end to end, on a scratch world (one unit)

- **Precondition**: every unit of steps 2 to 4 landed.
- **Unit E1** (two jobs): (1) a scratch world of the new shape (a checkout, `.worktrees/{coordinator,b1,check,land}` off it, a
  bare `origin`): a handout, a hand-in onto `staging`, the correctness tier moving `develop`, the lane landing `main`, a red
  hand-in kept off `develop`, the checkout's stand-in left clean; (2) the guards' suites run with that world's trees as their cwd.
- **Verification**: the new test fails at the commit before step 2's first unit and passes after step 4's last.
- **Pipeline after**: unchanged.

### Step 6 - the migration's command, on a scratch world (D6, D7)

- **Precondition**: step 5 landed.
- **Unit M1**: `layout-check` and `layout-move STEP=trees` with its restore; the handout pause (`layout-pause`, `layout-unpause`)
  and its refusal's test.
- **Unit M2**: `STEP=cutover` and its restore, on a world shaped like today's (a mirror, a clone, pool trees, a lane log with rows,
  done refs, a namesake state file under each of step 1's rules): every check of FR-007's table asserted; a restore after a
  hand-in landed post-cutover carries that hand-in's refs and rows back.
- **Unit M3**: `STEP=park` and its restore; the parked clone's refusal (an edit in it names the coordinator's tree) and its test.
- **Verification**: `make rust-test CRATE=rust/gate/crates/task`; the parked-clone refusal's guard suite.
- **Pipeline after**: unchanged (the command is unused until step 7).

### Step 7 - the move, part 1: the new trees made and warmed (one unit, additive)

- **Precondition**: step 6 landed; S1's `.gitignore` line and H3's sweep rule (the new trees' caches kept) on `main`; `make layout-check` clean for `trees`; the record's line
  stating each tree's expected cold builds and disk (D4) landed first.
- **Unit V1** (three jobs): (1) `make layout-move STEP=trees`: `/diagram/.worktrees/{coordinator,b1..b6,check,land,review,pages}` made
  off `/diagram`, detached at `origin/main`, written in `/diagram`'s registry, which no tool reads yet; (2) each warmed in turn
  (D4), its minutes and size measured; (3) the record appended.
- **Verification**: `make layout-check` lists the trees and caches; `git -C /diagram status --porcelain` empty, on `main`; the
  old pipeline lands its next hand-in (a lane row).
- **Pipeline after**: the old pipeline, unchanged; the new trees stand idle.
- **Rollback**: `make layout-restore STEP=trees` removes the new trees (empty by construction) and their caches.

### Step 8 - the move, part 2: the cutover (one unit; the one pause, in its cutover and in its restore)

- **Precondition**: D7's, each shown by `make layout-check`; handouts paused and the drain complete.
- **Unit V2** (three jobs): (1) `make layout-move STEP=cutover`: the refs carried into `/diagram` (FR-007's last row); the common
  directory's state moved by step 1's rules (the lane's log first); the registry in `/diagram/.git` naming the new trees, with
  `coordinator`, `lane` and `check` reserved; the coordinator's tree checked out at the clone's HEAD (its unfiled commits
  carried); the page sessions' role moved to `/diagram/.worktrees/pages` (D8), the pages clone's HEAD fetched into `/diagram`
  without `+` under a ref the record names, so its commits are reachable there; the old clone marked parked-pending (an edit there refused, naming the
  coordinator's tree); (2) `make lane-start` from the coordinator's tree, handouts unpaused, the session's work moved to
  `/diagram/.worktrees/coordinator`; (3) FR-007's checks run and the record written - the drain's and the lane's held minutes -
  and filed through the NEW route (`make file-staged` from the coordinator's tree).
- **Verification**: FR-007's four checks; `git -C /diagram status --porcelain` empty, on `main`; a hand-in from a new builder
  tree lands on `main` (the lane's log); every done ref carried has reached `main` or a repair.
- **Pipeline after**: the new layout; the old trees and the clone stand untouched, read by nothing.
- **Rollback**: `make layout-restore STEP=cutover`, under D7's precondition mirrored - the lane held, no batch open, every NEW
  tree free (else it waits, as the cutover did): the refs `/diagram` moved since are carried back into the clone fast-forward
  only, the rows appended since are appended to the clone's log, the registry and the marker restored, the runners restarted in
  the old trees. Proven by M2. This wait is the same pause as the cutover's (Summary, The pause), and its minutes are recorded
  as the cutover's are.

### Step 9 - task branches in place of the done refs (D5)

- **Precondition**: step 8 done and a hand-in landed through it.
- **Unit B1**: the handout makes and checks out `task/<feature>-<tasks>` (`task/src/builder_tree.rs`), `make builder-done`
  commits on it (`task/src/builder_done.rs`), and the knob `hand-in-ref` (`shared/tiers.rs`).
- **Unit B2**: the readers - the hand-in, the correctness tier and the lane read the branch and still the done refs; the carry
  deletes the branch where it deletes the done ref (`land/src/land/carry.rs`, `lane/src/runner/run/bring.rs`,
  `shared/builder_queue.rs`'s `DONE_REFS` readers).
- **Unit B3**: `no_branch_hooks.rs` allows the handout's own `task/` branch and refuses a hand-made one, its suite red first.
- **Order**: B2, then B3, then B1, each landing alone; B1 adds `hand-in-ref` at `done-ref`, so no task branch is made until
  `make tiers SET=hand-in-ref=branch REASON="<why>"` after all three have landed - the guard's rule (B3) and the layout it
  guards (the branches) in force from the one switch.
- **Verification**: the task, land and lane crates' tests red first; `tests/hooks/test-no-branch-hooks.sh`; E1's world run with
  branches; the next real hand-in lands from a task branch.
- **Pipeline after**: builders on task branches. **Rollback**: `make tiers SET=hand-in-ref=done-ref REASON="<why>"`, then a revert
  if wanted; a branch in flight still lands, its reader kept.

### Step 10 - the documents (US1)

- **Precondition**: step 9 landed. Only the documents step 1 classed current; a history line is kept and marked as history.
- **Units** (each: the files' text restated to the checkout, its worktrees and the three branches by name, with no session-named
  clone or private ref as a stage of landing):
  - **D1**: `CLAUDE.md`, `docs/session-clones.md` (renamed `docs/worktrees.md`, a pointer left at the old name), `docs/guards.md`.
  - **D2**: `docs/container.md`, `docs/process-decisions.md`, `docs/spec-kit-and-reviews.md`.
  - **D3**: `docs/reviews.md`, `docs/iteration-loop.md`, `docs/efficiency-tooling.md`.
  - **D4**: `docs/diff-run.md`, `docs/research-doctrine.md`, `docs/make-targets.html` (regenerated where it is generated).
  - **D5**: `scripts/CLAUDE.md`, `rust/guard/CLAUDE.md`, `rust/gate/CLAUDE.md`.
  - **D6**: `l7r/diagram/CLAUDE.md`, `.claude/skills/speckit-specify/SKILL.md`, `.claude/settings.json`.
  - **D7 to D9**: `.claude/agents/` - `escalation-check.md`, `glyph-check.md`, `perf-audit.md`; `spec-amend.md`, `spec-cycle.md`,
    `spec-fidelity-verify.md`; `spec-fidelity.md`, `tier-cycle.md`.
  - **D10**: `.specify/extensions.yml`, `.specify/scripts/bash/common.sh`, `.specify/extensions/git/scripts/bash/create-new-feature.sh`.
  - **D11**: `scripts/container/builder-report-format.md`, `scripts/container/page-session-rules.md`, `dev/guard-messages.tsv`.
  - **D12**: `dev/cache.md`, `dev/gate.md`, `dev/loop.md`.
  - **D13**: `dev/review-ledger.md`, `dev/timings.md`, and `docs/gm-rulings.md` if step 1 classes it current.
  - **D14 onward**: the `dev/audits/` files step 1 classes current, three to a unit.
- **Verification**: the narrow census (below) finds no current document; `make static`'s document checks.
- **Pipeline after**: unchanged.

### Step 11 - the old shape's arms removed

- **Precondition**: step 10 landed; nothing has read the clone since step 8 (the guard's and the lane's logs show no path in it),
  shown by `make layout-check`.
- **Units R-G1 to R-G8, R-H1 to R-H15, R-T1 to R-T28, R-S1 to R-S6**: one for each unit of steps 2 to 4, the same files: their
  old-shape test cases removed and their test worlds built in the new shape.
- **Units R-X1 to R-X10**: the tests no unit owns - `tests/hooks/` (27 suites that build an old-shaped world, by suite, three to
  a unit) and `tests/tooling/` (3) (measured 2026-12-01 at `2b6fedf7c6` and again at `05cd019b01`, method: the code-file
  census's pattern, below, as `git grep -l` over `tests/hooks/*.sh` and over `tests/tooling`, `| wc -l`; the four
  `tests/hooks/fixtures/` files are dated records of past sessions, kept as history; step 1 recounts).
- **Unit R0, LAST**: `layout.rs`'s old-shape answers and the claim map's routing deleted (an old-shape path then refused, naming
  the migration), with their old-shape cases. It lands only after every other unit of the step, since until then the old-shape
  worlds those units move still need the old arm; each unit before it lands green because the resolver still answers both.
- **Verification**: the narrow census finds only the files step 1 classed history; every suite green against step 1's counts.
- **Pipeline after**: unchanged. **Rollback**: a revert (step 8's restore then works again).

### Step 12 - the clone and the old trees parked (one unit)

- **Precondition**: step 11 landed (a clone the GM has not ruled on, `diagram-research` among them until he answers Open
  questions' Q1, is left standing and does not hold the step); for each old tree and each clone D8 parks, `make layout-check`
  shows its tree clean and its every commit reachable from a ref of `/diagram` or `origin`.
- **Unit V3** (three jobs): (1) `make layout-move STEP=park`: each old worktree removed from the clone (`git worktree remove`, its
  work everywhere else by the precondition), the clone's `.git` moved to `/diagram/.worktrees/.parked/diagram-backlog.git`, the
  clone's directory removed; (2) the old caches left to the sweep's dead-tree rule, the host state of `/diagram/.clones/` moved to
  `/diagram/.worktrees/`, the pages clone parked beside the session clone's `.git` by D8's rule, `.clones/` emptied but for
  clones the GM has not ruled on (D8); (3) the record.
- **Verification**: `git -C /diagram worktree list` the whole layout; `git -C /diagram status --porcelain` empty, on `main`; a
  hand-in lands after.
- **Pipeline after**: the new layout alone (SC-002). **Rollback**: `make layout-restore STEP=park` puts the parked `.git` back and
  re-makes the old worktrees at their commits (cold caches, counted); the tools read the old shape again only once step 11's
  units are reverted too (R0 first), and step 8's restore after that.

### Step 13 - the park deleted (one unit; the point of no return)

- **Precondition**: a day of landing on the new layout since step 12 (GUESS: 24 hours, the constant `PARK_DAYS` = 1 in
  `layout.rs`); `make layout-check` shows every ref and every commit of the park reachable from `/diagram`'s refs or `origin`.
- **Unit V4** (two jobs): (1) the park deleted; (2) the record closed with FR-007's final counts (SC-005).
- **Verification**: the checks above, then `git -C /diagram fsck --connectivity-only` clean.
- **Pipeline after**: unchanged. **Rollback**: none - which is why the precondition reads every ref first; a restore would need
  only a clone of `origin`, which holds every commit.

## Open questions

- **Q1, for the GM - `diagram-research`'s 34 commits (SC-002).** `/diagram/.clones/diagram-research` holds 34 commits not on
  its `origin/main` (observed 2026-12-01, method: `git log --oneline origin/main..HEAD | wc -l` in that clone; its `origin/main`
  last fetched 2026-11-24, so some may since have reached `main`). SC-002's "no session clone exists" is met only once that clone
  is gone, and D8 parks it only when its work is found elsewhere. The question to him: what becomes of the commits that are found
  nowhere else, and so of that clone - parked once they are kept somewhere, or left standing with SC-002 read as met without it?
  The session puts it to him. It blocks no step: step 1 settles which of the 34 are found elsewhere, and step 12 parks the
  session clone and leaves this one standing until he rules.
- **Q2, for the GM - is 463 to be split as 466 was?** His "I worry that that is too many tasks for a single feature" (2026-12-01)
  was said of 466's tasks, and he split 466 into 467 to 474. 463 comes to 152 tasks under one plan (The sizing). The rolling
  form is the session's own measure of the tasks open at once; it does not make the feature smaller. The question to him:
  does his worry stand for 463 too, so that its steps are filed as features of their own, or does 463 stay one feature? Filing
  one needs his approval (feature 377), so the session does neither on its own. It blocks no step: step 1 is the same either way.
- **Q3, for the GM - does 463 rank above the scheduler's class lines (D9)?** His 2026-11-28 `class bugfix` line ranks
  performance and process bugfixes "over everything else regardless of what feature they are attached to"; his 2026-12-01 words
  call 463 "a higher priority than the rest, but other than that, you can work things in whatever priority order the scheduler
  and existing prioritization mechanisms indicate". Under the record as it stands, 467 to 474's 9 `[perf]` and 6 `[bugfix]` open
  tasks take a free builder before any 463 task. The question to him: do 463's tasks come before those, or do the class lines
  stand above 463 as above every feature? It blocks no step; it sets which task a free builder takes.

## Project Structure

### Documentation (this feature)

```text
specs/463-develop-branch-layout/
├── request.md     # the GM's words (never edited)
├── spec.md        # FAITHFUL 2026-11-28; amended 2026-12-01, that amendment FAITHFUL 2026-12-01
├── plan.md        # this file
├── migration.md   # the migration's record, begun by step 1, appended by each step before it lands
└── tasks.md       # from this plan, once its review is FAITHFUL; rolling (the session's measure): each step's tasks when its precondition stands
```

### Source code (repository root)

```text
rust/guard/shared/src/layout.rs                  # new: the resolver (D2)
rust/gate/crates/task/src/builder_tree/layout/   # new: the migration's command (D6)
the units' files (steps 2 to 4, 9 to 11)         # each named in its unit
```

**Structure Decision**: the project's own tooling, in the crates and scripts that hold the layout today; one new module in the
guard's shared crate and one in the task crate.

## Complexity Tracking

None: no Constitution Check violation.

## FR-004's list

Four commands, all run at the top of the tree the coordinator works in (today the clone); the first two with the same
exclusions, the last two over the code alone. Each
exclusion is a record of what happened, not a guard, script or document in force: `specs/` and `research/` (features' and
research's history), `**/archive/**` (archived records), `dev/measurements`, `dev/session-records`, `dev/idle-log`,
`dev/rust-gate` (dated run records). Neither is cut short.

**The wide census** - every file that names the layout, the old shape or a name that stays (FR-004's list, made at plan time,
2026-12-01). It walks outward from the functions the layout passes through: `hand_in_base` (both, `builder_pool.rs` and
`tiers.rs`), the session clone's resolver (`Session::main`'s `/.clones/` cut, `clone_dir`, the claim map `.session-clones`),
`no_branch_hooks.rs` and `main_tree_hooks.rs` by their names; their callers by the names they pass (`clone_dir`, `clone_of`, the
`<clone>-<role>` forms); and the files that hold a name as a string (`.clones`, `diagram-backlog`, `refs/l7r/done`,
`sync-with-main`, `/.git/`, `join(".git")`), and the derivations of the clone from git's answers (the common directory's
parent, `git-common-dir`, `show-toplevel`; the parent added after spec-fidelity's round 1 of the plan, 2026-12-01):

```sh
git grep -l -E '\.clones|session[ _-]clones?|clone_dir|clone_of|clones_dir|no_branch|NO_BRANCH|main_tree|refs/l7r/done|HAND_IN_BASE|hand_in_base|<clone>|\$\{?CLONE|diagram-backlog|sync-with-main|\{name\}-b|"-(land|check|review|tooling|pages)"|join\("\.git"\)|/\.git/|git-common-dir|show-toplevel|common(_dir)?(\(\))?\??\.parent\(\)|common\(\)\.parent\(\)' -- . ':!specs' ':!research' ':!**/archive/**' ':!dev/measurements' ':!dev/session-records' ':!dev/idle-log' ':!dev/rust-gate'
```

**The narrow census** - the old shape only, without the names that stay (`hand_in_base`, `no_branch`, `sync-with-main`, ...):
the target steps 10 and 11 bring to "history only". 437 files (measured 2026-12-01 at `1f2cc74959`, method: the command,
`| wc -l`; 436 at `05cd019b01`, the one added `research_pointers.rs`, by `diff` of the two lists); the code
files among them are the units of steps 2 to 4, by the third command below:

```sh
git grep -l -E '\.clones|clone_dir|clone_of|diagram-backlog|refs/l7r/done|DONE_REFS|<clone>-|session-clones|join\("\.git"\)|"-(land|check|review|tooling|pages)"|\{name\}-b|ONLY IN THE CLONE' -- . ':!specs' ':!research' ':!**/archive/**' ':!dev/measurements' ':!dev/session-records' ':!dev/idle-log' ':!dev/rust-gate'
```

**The code files** - the narrow pattern, with the common directory's parent taken for the clone (spec-fidelity's round 1,
2026-12-01, which found it in five files no unit held), over the Rust, the scripts and the Makefile, test files and comment
lines left out: 147 files (measured 2026-12-01 at `1f2cc74959`, method: the command, `| wc -l`; 142 without the parent),
every one a unit's file above. It was 146 at `2b6fedf7c6` and again at `05cd019b01` (141 without the parent); the one added,
by `diff` of the two lists, is `checks/src/checks/research_pointers.rs`, from 467 T28 (`74f7853c7d`), now in T4. The test files that hold the old shape, about 230 (observed 2026-12-01, the
narrow pattern over the test paths alone), are step 1's to recount by unit:

```sh
git grep -n -E '\.clones|clone_dir|clone_of|diagram-backlog|refs/l7r/done|DONE_REFS|<clone>-|session-clones|join\("\.git"\)|"-(land|check|review|tooling|pages)"|\{name\}-b|ONLY IN THE CLONE|linked worktree|common(_dir)?(\(\))?\??\.parent\(\)|common\(\)\.parent\(\)' -- 'rust/**/*.rs' 'scripts/**' Makefile | grep -vE '^[^:]*((^|/)tests?(/|\.rs:)|_tests\.rs:|/tests/|/fixtures/|testkit)' | grep -vE '^[^:]+:[0-9]+:\s*(//|#)' | cut -d: -f1 | sort -u
```

**The git calls** - the code that asks git for the common directory or the tree's top, test files and comment lines left out
(the narrow census has neither; added after spec-fidelity's round 1 of the plan, 2026-12-01): 85 files (measured 2026-12-01 at
`05cd019b01` and again at `1f2cc74959`, method: the command, `| wc -l`), 37 of them a unit's file above, and one a document of step 10 (D11,
`scripts/container/builder-report-format.md`):

```sh
git grep -n -E 'git-common-dir|show-toplevel' -- 'rust/**/*.rs' 'scripts/**' Makefile | grep -vE '^[^:]*((^|/)tests?(/|\.rs:)|_tests\.rs:|/tests/|/fixtures/|testkit)' | grep -vE '^[^:]+:[0-9]+:\s*(//|#)' | cut -d: -f1 | sort -u
```

The other 47 need no unit, each for the reason named with it (read 2026-12-01 at each hit line and the lines after it; a file
whose answer is then turned into the clone, by a parent or a `<clone>-<n>` sibling, is in a unit instead, as `clone_of.rs`
(T28), `pull-queue.sh` and `verify_wait.sh` (S6) are):

- **It reads an entry of the git common directory itself, never the directory's parent.** Every worktree of one repository shares
  that directory, so a tree's answer is the clone's `.git` today and `/diagram/.git` after step 8, whose rules (step 1's
  inventory) move the entry; the answer stays right in both shapes. `claims/src/claims/triage/kept.rs`, `cohort/src/push.rs`,
  `core/src/codeid.rs`, `land/src/land/backup.rs`, `land/src/land/inproc.rs`, `land/src/land/ready.rs`,
  `land/src/land/take_main.rs`, `land/src/land/writers.rs`, `lane/src/lane.rs`, `measure/src/measure/feature_report/sources.rs`,
  `measure/src/measure/tier_findings.rs`, `measure/src/measure/where_time.rs` (also its tree's top, as below),
  `owed/src/record/delta.rs`, `reviews/src/reviews.rs`, `reviews/src/reviews/ledger_passes.rs`, `task/src/lib.rs` (also its
  tree's top), all under `rust/gate/crates/`; `rust/guard/shared/src/checks/handle.rs`, `rust/guard/shared/src/checks/rounds/cap.rs`,
  `rust/guard/shared/src/guards/set_down_hooks/idle.rs`, `rust/guard/src/guards/agent_prefix_hooks.rs`; and
  `scripts/gates/claims-gate.sh`, `cohort-gate.sh`, `entry-gate.sh`, `review-gate.sh`, `closing-checks.sh` (each also its tree's
  top).
- **It reads the top of the tree it runs in, for that tree's own files or name.** A clone's top and a worktree's are each the
  tree itself, so the answer is the same kind of path in both shapes. `checks/src/checks/documents/derived_quick.rs` (a message's
  text), `claims/src/claims.rs`, `lane/src/hold.rs` (the tree named in a message), `measure/src/measure/spec/hamlets.rs`,
  `measure/src/measure/stepback_bundle.rs`, `owed/src/record/entry.rs`, `owed/src/record/owed.rs`, `pages/src/coord.rs`,
  `record/src/record.rs`, `record/src/record/apply_edits.rs`, the `research` crate's `tools.rs` (`tree_of`),
  `reviews/src/reviews/checkpoint.rs`, `reviews/src/reviews/owed/cli.rs`, `reviews/src/reviews/owed/deferred.rs`,
  `task/src/task_add/quick.rs`, `task/src/tick.rs`, all under `rust/gate/crates/`;
  `rust/guard/shared/src/guards/feature_approval_hooks.rs`, `rust/guard/src/guards/ledger_hooks.rs`,
  `rust/guard/src/guards/static_runs_hooks.rs`, `rust/guard/src/suite_tools/messages.rs`; and `scripts/gates/plan-gate.sh`,
  `scripts/measure/inline-census.sh`.

The wide census, 681 files (measured 2026-12-01 at `1f2cc74959`, method: the command, `| wc -l`; 680 at that commit without
the parent, which adds one file, `shared/src/builder_queue/repairs.rs`; the listing first made held 677, and the tree has since
added `lane/src/runner/clone_of.rs` and its `tests.rs`, then, after `05cd019b01`'s 680, `checks/src/checks/research_pointers.rs`
by 467 T28 at `74f7853c7d`, by `diff` of the two lists):
`rust/guard/src` 114, `rust/gate/crates/lane` 73, `rust/guard/shared` 65, `tests` 61, `rust/gate/crates/land` 60, `rust/gate/crates/measure` 45, `rust/gate/crates/task` 40,
`dev` 30, `scripts` 29, `rust/gate/crates/reviews` 25, `docs` 13, `plan` 12, `checks` 13, `.claude` 10, `core` 9, `record` 8,
`pages` 8, `claims` 7, `ci` 6, `trials` 5, `tree` 5, `owed` 5, `rustc` 4, `cohort` 4, `arbiter` 4, `.specify` 4, the root 4,
`downloads` 3, `diffrun` 3, `author` 3, `pool` 2, one each in `rust/guard/CLAUDE.md`, `uncited`, `semantic`, `research`,
`bundle`, `rust/gate`, `l7r`. Of them 345 are tests and fixtures (a path with `tests`, `_tests.rs` or `fixtures`, counted by
`grep -cE` over the list, the same day): each guard's
and crate's own suite, migrated with it. The list whole, by directory (count, then the files):

```text
.claude/agents/ (8): escalation-check.md glyph-check.md perf-audit.md spec-amend.md spec-cycle.md spec-fidelity-verify.md
    spec-fidelity.md tier-cycle.md
.claude/ (1): settings.json
.claude/skills/speckit-specify/ (1): SKILL.md
./ (4): .gitattributes .gitignore CLAUDE.md Makefile
.specify/ (1): extensions.yml
.specify/extensions/git/scripts/bash/ (1): create-new-feature.sh
.specify/memory/ (1): constitution.md
.specify/scripts/bash/ (1): common.sh
dev/audits/ (24): backup-push.md build-slot.md builder-count-auto.md builder-count.md builder-done.md builder-prewarm.md
    compile-noop-threshold.md declined-build-levers.md declined-shallow-clones.md disk-budget.md hand-in-base.md
    hand-in-tries.md landing-first-pass-push-table.md lane-end-carry-tries.md memory-sampler.md plan-review-merge-driver.md
    review-tree.md spawn-tries.md started-task-mark-per-tree.md take-main-tries.md task-progress.md tooling-state.md
    under-load.md unfinished-carry-over.md
dev/ (6): cache.md gate.md guard-messages.tsv loop.md review-ledger.md timings.md
docs/ (12): container.md diff-run.md efficiency-tooling.md gm-rulings.md guards.md iteration-loop.md make-targets.html
    process-decisions.md research-doctrine.md reviews.md session-clones.md spec-kit-and-reviews.md
docs/records/ (1): perf-log.md
l7r/diagram/ (1): CLAUDE.md
rust/gate/ (1): CLAUDE.md
rust/gate/crates/arbiter/src/arbiter/bundle/ (1): tests.rs
rust/gate/crates/arbiter/src/arbiter/ (1): home.rs
rust/gate/crates/arbiter/src/arbiter/tests/ (1): home.rs
rust/gate/crates/arbiter/src/checks_door/ (1): tests.rs
rust/gate/crates/author/src/ (1): claim.rs
rust/gate/crates/author/src/claim/ (1): tests.rs
rust/gate/crates/author/src/trial/ (1): tests.rs
rust/gate/crates/bundle/src/record/helpers/ (1): tests.rs
rust/gate/crates/checks/src/checks/audit_register/ (2): detect.rs tests.rs
rust/gate/crates/checks/src/checks/documents/ (3): claude_md_quotes.rs derived_quick.rs one_root_claude_md.rs
rust/gate/crates/checks/src/checks/ (5): file_scale.rs house_style_delta.rs research_pointers.rs spec_lint.rs stale_dirs.rs
rust/gate/crates/checks/src/checks/file_scale/ (1): tests.rs
rust/gate/crates/checks/src/checks/house_style_delta/ (1): tests.rs
rust/gate/crates/checks/src/checks/spec_lint/ (1): tests.rs
rust/gate/crates/ci/src/ci/ (3): config.rs features.rs switches.rs
rust/gate/crates/ci/src/ci/config/ (1): tests.rs
rust/gate/crates/ci/src/ci/gated/ (1): tests.rs
rust/gate/crates/ci/src/ci/switches/ (1): tests.rs
rust/gate/crates/claims/src/ (1): claims.rs
rust/gate/crates/claims/src/claims/commands/ (1): tests.rs
rust/gate/crates/claims/src/claims/ (3): flight.rs silent.rs tests.rs
rust/gate/crates/claims/src/claims/triage/ (2): kept.rs tests.rs
rust/gate/crates/cohort/src/ (1): push.rs
rust/gate/crates/cohort/src/push/ (1): tests.rs
rust/gate/crates/cohort/src/speckit_todo/ (2): report.rs tests.rs
rust/gate/crates/core/src/ (2): codeid.rs kit_tests.rs
rust/gate/crates/core/src/logs/ (2): guard.rs tests.rs
rust/gate/crates/core/src/measure/ (1): tool_inventory.rs
rust/gate/crates/core/src/measure/tool_inventory/ (1): tests.rs
rust/gate/crates/core/src/record/bundle/ (1): tests.rs
rust/gate/crates/core/src/record/ (1): repo.rs
rust/gate/crates/core/src/record/repo/ (1): tests.rs
rust/gate/crates/diffrun/src/ (3): reuse.rs reuse_tests.rs tests.rs
rust/gate/crates/downloads/src/record/downloads/ (3): add.rs ingest.rs tests.rs
rust/gate/crates/land/ (1): Cargo.toml
rust/gate/crates/land/src/ (1): land.rs
rust/gate/crates/land/src/land/ (18): backup.rs carry.rs carry_done.rs cheap.rs file_staged.rs hand_in.rs inproc.rs parity.rs
    pull_archive.rs ready.rs route.rs take_main.rs take_tip.rs taken_ids.rs tests.rs ticks.rs unfinished.rs writers.rs
rust/gate/crates/land/src/land/carry/fixtures/t101-ledger/ (4): ledger.md.base ledger.md.ours ledger.md.resolved
    ledger.md.theirs
rust/gate/crates/land/src/land/carry/fixtures/t134-tasks/ (3): tasks.md.base tasks.md.commit tasks.md.parent
rust/gate/crates/land/src/land/carry/fixtures/t240-tasks/ (4): tasks.md.base tasks.md.ours tasks.md.resolved tasks.md.theirs
rust/gate/crates/land/src/land/carry/ (3): ledger.rs pull_tasks.rs tests.rs
rust/gate/crates/land/src/land/carry/tests/ (1): no_commit.rs
rust/gate/crates/land/src/land/carry_done/ (1): tests.rs
rust/gate/crates/land/src/land/cheap/ (1): tests.rs
rust/gate/crates/land/src/land/cheap/tests/ (2): hand_in.rs push_parity.rs
rust/gate/crates/land/src/land/eject_revert/ (1): tests.rs
rust/gate/crates/land/src/land/file_staged/ (1): tests.rs
rust/gate/crates/land/src/land/hand_in/decisions/ (1): tests.rs
rust/gate/crates/land/src/land/hand_in/review_again/ (1): tests.rs
rust/gate/crates/land/src/land/hand_in/ (1): tests.rs
rust/gate/crates/land/src/land/hand_in/tests/ (4): fix.rs fixup.rs integrate.rs staged.rs
rust/gate/crates/land/src/land/long_runs/ (1): tests.rs
rust/gate/crates/land/src/land/phase/ (1): tests.rs
rust/gate/crates/land/src/land/ready/ (1): tests.rs
rust/gate/crates/land/src/land/route/ (1): tests.rs
rust/gate/crates/land/src/land/take_main/base/ (1): tests.rs
rust/gate/crates/land/src/land/take_main/ (1): tests.rs
rust/gate/crates/land/src/land/tests/ (4): bundle.rs fix.rs mixed.rs tickless.rs
rust/gate/crates/land/src/land/unfinished/ (1): tests.rs
rust/gate/crates/land/src/land/writers/ (1): tests.rs
rust/gate/crates/lane/src/ (10): attribute.rs end.rs hold.rs lane.rs review.rs runner.rs snapshot.rs tiers.rs tree_lock.rs
    wake.rs
rust/gate/crates/lane/src/attribute/ (1): tests.rs
rust/gate/crates/lane/src/end/ (2): carry.rs tests.rs
rust/gate/crates/lane/src/hold/ (1): tests.rs
rust/gate/crates/lane/src/hold/tests/ (1): hand.rs
rust/gate/crates/lane/src/lane/stop/ (1): tests.rs
rust/gate/crates/lane/src/lane/ (1): tests.rs
rust/gate/crates/lane/src/moot/ (1): tests.rs
rust/gate/crates/lane/src/review/ (1): tests.rs
rust/gate/crates/lane/src/runner/ (6): built.rs clone_of.rs on_lane_tests.rs run.rs start_tests.rs tests.rs
rust/gate/crates/lane/src/runner/clone_of/ (1): tests.rs
rust/gate/crates/lane/src/runner/check/ (3): moved.rs start_tests.rs tests.rs
rust/gate/crates/lane/src/runner/check/moved/ (1): tests.rs
rust/gate/crates/lane/src/runner/run/ (6): bring.rs eject.rs held.rs other_route.rs snapshot.rs tests.rs
rust/gate/crates/lane/src/runner/run/fixup/ (1): stuck.rs
rust/gate/crates/lane/src/runner/run/snapshot/ (2): alone.rs filings.rs
rust/gate/crates/lane/src/runner/run/snapshot/recheck/ (1): tests.rs
rust/gate/crates/lane/src/runner/run/snapshot/red/ (1): tests.rs
rust/gate/crates/lane/src/runner/run/tests/ (11): busy_gate.rs conflict.rs fixup.rs flaky.rs gate_wait.rs landed.rs mixed.rs
    other_route.rs outrun.rs snapshot.rs switch.rs
rust/gate/crates/lane/src/runner/run/tests/fixup/ (3): halved.rs limits.rs rows.rs
rust/gate/crates/lane/src/runner/run/tests/snapshot/ (4): alone.rs filings.rs red.rs review.rs
rust/gate/crates/lane/src/runner/run/tests/snapshot/red/ (3): own.rs recheck.rs spec_cut.rs
rust/gate/crates/lane/src/runner/run/tests/snapshot/review/ (2): beside.rs first_pass.rs
rust/gate/crates/lane/src/snapshot/ (2): direct.rs tests.rs
rust/gate/crates/lane/src/snapshot/tests/ (2): direct.rs pin.rs
rust/gate/crates/lane/src/tiers/ (2): switch.rs tests.rs
rust/gate/crates/lane/src/tiers/switch/ (1): tests.rs
rust/gate/crates/lane/src/wake/ (1): tests.rs
rust/gate/crates/lane/src/wake/tests/ (1): heartbeat.rs
rust/gate/crates/measure/src/measure/ (11): audit.rs events.rs feature_report.rs gatecost.rs maps_moved.rs push_check_times.rs
    sampler.rs stepback_bundle.rs task_time.rs tier_findings.rs where_time.rs
rust/gate/crates/measure/src/measure/audit/ (3): fixtures.rs runs.rs tests.rs
rust/gate/crates/measure/src/measure/event_log/phase/ (1): tests.rs
rust/gate/crates/measure/src/measure/event_log/ (1): tests.rs
rust/gate/crates/measure/src/measure/events/ (1): tests.rs
rust/gate/crates/measure/src/measure/feature_report/ (1): sources.rs
rust/gate/crates/measure/src/measure/gatecost/ (1): tests.rs
rust/gate/crates/measure/src/measure/guard_log/ (1): tests.rs
rust/gate/crates/measure/src/measure/maps_moved/ (1): tests.rs
rust/gate/crates/measure/src/measure/runstats/ (1): tests.rs
rust/gate/crates/measure/src/measure/sampler/adjust/ (1): tests.rs
rust/gate/crates/measure/src/measure/sampler/report/ (1): tests.rs
rust/gate/crates/measure/src/measure/sampler/ (1): tests.rs
rust/gate/crates/measure/src/measure/spec/ (1): hamlets.rs
rust/gate/crates/measure/src/measure/spec/runs/ (1): tests.rs
rust/gate/crates/measure/src/measure/task_time/book/ (3): lane.rs lane_tests.rs tests.rs
rust/gate/crates/measure/src/measure/task_time/ (7): cross_unit_tests.rs held_tests.rs program.rs sized_tests.rs tests.rs
    tier_tests.rs tiers.rs
rust/gate/crates/measure/src/measure/task_time/progress/ (1): tests.rs
rust/gate/crates/measure/src/measure/tier_counts/ (1): tests.rs
rust/gate/crates/measure/src/measure/tier_findings/ (1): tests.rs
rust/gate/crates/measure/src/measure/tool_yield/ (1): records.rs
rust/gate/crates/measure/src/measure/tool_yield/records/ (1): tests.rs
rust/gate/crates/measure/src/measure/where_time/ (1): columns.rs
rust/gate/crates/measure/src/measure/where_time/columns/ (2): ran.rs scratch_tests.rs
rust/gate/crates/owed/src/record/ (3): delta.rs entry.rs owed.rs
rust/gate/crates/owed/src/record/owed/ (2): answers.rs tests.rs
rust/gate/crates/pages/src/ (3): coord.rs research_claims.rs runner.rs
rust/gate/crates/pages/src/research_claims/ (1): tests.rs
rust/gate/crates/pages/src/runner/ (2): tests.rs work.rs
rust/gate/crates/pages/src/runner/watch/ (1): tests.rs
rust/gate/crates/pages/src/runner/work/ (1): tests.rs
rust/gate/crates/plan/src/ (1): plan.rs
rust/gate/crates/plan/src/plan/ (5): approach.rs elsewhere.rs merge.rs status.rs tests.rs
rust/gate/crates/plan/src/plan/approach/ (1): tests.rs
rust/gate/crates/plan/src/plan/bundle/fixtures/ (1): 451-t42.md
rust/gate/crates/plan/src/plan/history/ (1): tests.rs
rust/gate/crates/plan/src/plan/tests/ (3): parse.rs shared.rs tier.rs
rust/gate/crates/pool/src/ (1): maps.rs
rust/gate/crates/pool/src/maps/ (1): tests.rs
rust/gate/crates/record/src/ (1): record.rs
rust/gate/crates/record/src/record/ (3): apply_edits.rs reserve.rs sources.rs
rust/gate/crates/record/src/record/apply_edits/tests/ (1): rounds.rs
rust/gate/crates/record/src/record/merge_answers/ (1): tests.rs
rust/gate/crates/record/src/record/reserve/ (1): tests.rs
rust/gate/crates/record/src/record/sources/ (1): tests.rs
rust/gate/crates/research/src (1): tools.rs
rust/gate/crates/reviews/src/ (1): reviews.rs
rust/gate/crates/reviews/src/reviews/ (6): checkpoint.rs ledger_passes.rs owed.rs prereq.rs snapshot.rs tests.rs
rust/gate/crates/reviews/src/reviews/checkpoint/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/closing/landing/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/glyph/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/gm_review/ (1): listing.rs
rust/gate/crates/reviews/src/reviews/gm_review/listing/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/ledger_passes/ (4): left.rs rows.rs tests.rs trace.rs
rust/gate/crates/reviews/src/reviews/ledger_passes/left/ (2): pool.rs tests.rs
rust/gate/crates/reviews/src/reviews/owed/ (4): cli.rs deferred.rs discharged.rs tests.rs
rust/gate/crates/reviews/src/reviews/prereq/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/prereq/tree/ (1): tests.rs
rust/gate/crates/reviews/src/reviews/snapshot/ (1): tests.rs
rust/gate/crates/rustc/src/rustc/ (4): drain.rs kept.rs prewarm.rs runlock.rs
rust/gate/crates/semantic/src/cli/ (1): tests.rs
rust/gate/crates/task/src/builder_brief/ (1): tests.rs
rust/gate/crates/task/src/ (9): builder_done.rs builder_tree.rs closing_split.rs lib.rs set_down.rs task_add.rs task_tag.rs
    tests.rs tick.rs
rust/gate/crates/task/src/builder_done/ (2): tests.rs whole.rs
rust/gate/crates/task/src/builder_done/tests/ (3): marks.rs repairs.rs whole.rs
rust/gate/crates/task/src/builder_queue/ (1): tests.rs
rust/gate/crates/task/src/builder_tree/ (6): check.rs env.rs pushed.rs settled.rs standing.rs tests.rs
rust/gate/crates/task/src/builder_tree/tests/ (5): check.rs credentials.rs develop.rs lane.rs repair.rs
rust/gate/crates/task/src/closing_split/ (1): tests.rs
rust/gate/crates/task/src/set_down/ (1): tests.rs
rust/gate/crates/task/src/task_add/ (4): held.rs quick.rs released.rs tests.rs
rust/gate/crates/task/src/task_start/bundle/ (1): tests.rs
rust/gate/crates/task/src/task_start/ (1): tests.rs
rust/gate/crates/task/src/task_unstart/ (1): tests.rs
rust/gate/crates/task/src/task_withdraw/ (1): tests.rs
rust/gate/crates/task/src/tick/ (2): refusal.rs tests.rs
rust/gate/crates/task/src/tick/refusal/ (1): tests.rs
rust/gate/crates/tree/src/delta/ (1): tests.rs
rust/gate/crates/tree/src/ (2): stamp.rs state.rs
rust/gate/crates/tree/src/stamp/ (1): tests.rs
rust/gate/crates/tree/src/state/ (1): tests.rs
rust/gate/crates/trials/src/measure/ (2): model_trial.rs popup_rounds.rs
rust/gate/crates/trials/src/measure/model_trial/ (2): case.rs tests.rs
rust/gate/crates/trials/src/measure/work_budget_bundle/ (1): tests.rs
rust/gate/crates/uncited/src/ (1): testkit.rs
rust/guard/ (1): CLAUDE.md
rust/guard/shared/src/ (13): builder_pool.rs builder_queue.rs checks.rs consulted.rs lane_wake.rs parked.rs records.rs
    session.rs speckit.rs tiers.rs tool.rs tree.rs usage.rs
rust/guard/shared/src/builder_queue/ (4): facts.rs policy.rs repairs.rs tests.rs
rust/guard/shared/src/builder_queue/policy/ (1): tests.rs
rust/guard/shared/src/builder_queue/repairs/ (1): tests.rs
rust/guard/shared/src/builder_queue/repairs/tests/ (2): alone.rs staged.rs
rust/guard/shared/src/checks/ (2): handle.rs tests.rs
rust/guard/shared/src/checks/handle/ (1): tests.rs
rust/guard/shared/src/checks/rounds/ (1): cap.rs
rust/guard/shared/src/consulted/ (1): tests.rs
rust/guard/shared/src/guards/conflict_marker_hooks/ (1): tests.rs
rust/guard/shared/src/guards/ (3): event_log_hooks.rs feature_approval_hooks.rs set_down_hooks.rs
rust/guard/shared/src/guards/event_log_hooks/ (4): buckets.rs fields.rs filed.rs tests.rs
rust/guard/shared/src/guards/event_log_hooks/tests/ (3): booked.rs named.rs pool.rs
rust/guard/shared/src/guards/feature_approval_hooks/ (1): tests.rs
rust/guard/shared/src/guards/house_style_hooks/ (1): tests.rs
rust/guard/shared/src/guards/set_down_hooks/ (2): idle.rs tests.rs
rust/guard/shared/src/guards/set_down_hooks/tests/ (1): stalls.rs
rust/guard/shared/src/lane_hold/ (1): tests.rs
rust/guard/shared/src/lane_wake/heartbeat/ (1): tests.rs
rust/guard/shared/src/lane_wake/ (1): holds_tests.rs
rust/guard/shared/src/lane_wake/owed/ (1): tests.rs
rust/guard/shared/src/make/ (1): tests.rs
rust/guard/shared/src/parked/ (1): tests.rs
rust/guard/shared/src/session/ (1): tests.rs
rust/guard/shared/src/speckit/ (2): marks.rs tests.rs
rust/guard/shared/src/speckit/marks/ (1): tests.rs
rust/guard/shared/src/tiers/ (1): tests.rs
rust/guard/shared/src/tree/ (5): bind.rs program.rs tests.rs verdict.rs written.rs
rust/guard/shared/src/tree/program/ (2): tests.rs uses.rs
rust/guard/shared/src/tree/py_c/ (1): tests.rs
rust/guard/shared/src/tree/tests/ (4): binds.rs builds.rs quotes.rs spelled.rs
rust/guard/src/ (2): guards.rs lib.rs
rust/guard/src/guards/ (34): agent_model_hooks.rs agent_prefix_hooks.rs archive_first_hooks.rs blocked_fetch_hooks.rs
    builder_brief_hooks.rs builder_pool_hooks.rs builder_stop_hooks.rs check_bundle_hooks.rs clone_sync_hooks.rs
    context_cap_hooks.rs coordinator_hooks.rs engine_freeze_hooks.rs escalation_hooks.rs finished_run_hooks.rs
    gate_write_hooks.rs gm_tree_hooks.rs guard_file_hooks.rs idle_tests_hooks.rs ledger_hooks.rs main_tree_hooks.rs
    make_only_hooks.rs measure_hooks.rs new_file_hooks.rs no_branch_hooks.rs pair_hooks.rs phase_source_hooks.rs
    pool_idle_hooks.rs readme_hooks.rs repo_safety_hooks.rs research_switch_hooks.rs review_round_hooks.rs
    scratch_sweep_hooks.rs static_runs_hooks.rs workflow_hooks.rs
rust/guard/src/guards/agent_model_hooks/ (1): tests.rs
rust/guard/src/guards/archive_first_hooks/ (1): tests.rs
rust/guard/src/guards/blocked_fetch_hooks/ (1): tests.rs
rust/guard/src/guards/builder_brief_hooks/ (1): tests.rs
rust/guard/src/guards/builder_pool_hooks/ (1): tests.rs
rust/guard/src/guards/case_tables/ (1): repo_safety.rs
rust/guard/src/guards/clone_sync_hooks/ (2): settings.rs tests.rs
rust/guard/src/guards/clone_sync_hooks/settings/ (1): tests.rs
rust/guard/src/guards/context_cap_hooks/band/ (1): tests.rs
rust/guard/src/guards/context_cap_hooks/ (2): named.rs tests.rs
rust/guard/src/guards/context_cap_hooks/tests/ (1): resume.rs
rust/guard/src/guards/coordinator_hooks/ (1): tests.rs
rust/guard/src/guards/discard_hooks/ (1): tests.rs
rust/guard/src/guards/engine_freeze_hooks/ (1): tests.rs
rust/guard/src/guards/escalation_hooks/ (2): owed.rs tests.rs
rust/guard/src/guards/escalation_hooks/owed/ (1): tests.rs
rust/guard/src/guards/escalation_hooks/promise/ (2): defer.rs tests.rs
rust/guard/src/guards/escalation_hooks/promise/defer/ (1): tests.rs
rust/guard/src/guards/finished_run_hooks/ (2): runs.rs tests.rs
rust/guard/src/guards/finished_run_hooks/runs/ (1): tests.rs
rust/guard/src/guards/gate_write_hooks/ (1): tests.rs
rust/guard/src/guards/gm_tree_hooks/ (1): tests.rs
rust/guard/src/guards/guard_file_hooks/ (1): tests.rs
rust/guard/src/guards/idle_tests_hooks/ (1): tests.rs
rust/guard/src/guards/ledger_hooks/ (1): tests.rs
rust/guard/src/guards/main_tree_hooks/ (1): tests.rs
rust/guard/src/guards/make_only_hooks/ (2): interp.rs tests.rs
rust/guard/src/guards/measure_hooks/ (1): tests.rs
rust/guard/src/guards/new_file_hooks/ (1): tests.rs
rust/guard/src/guards/no_branch_hooks/ (4): descent.rs main_push.rs tests.rs tiers.rs
rust/guard/src/guards/no_branch_hooks/main_push/ (1): tests.rs
rust/guard/src/guards/no_poll_hooks/ (1): tests.rs
rust/guard/src/guards/pair_hooks/ (2): dropped.rs tests.rs
rust/guard/src/guards/pair_hooks/dropped/ (1): tests.rs
rust/guard/src/guards/pair_hooks/state/ (1): tests.rs
rust/guard/src/guards/phase_source_hooks/ (1): tests.rs
rust/guard/src/guards/pool_idle_hooks/ (1): tests.rs
rust/guard/src/guards/readme_hooks/ (1): tests.rs
rust/guard/src/guards/record_edit_gate/ (1): tests.rs
rust/guard/src/guards/research_switch_hooks/ (1): tests.rs
rust/guard/src/guards/review_round_hooks/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/ (2): disk.rs tests.rs
rust/guard/src/guards/scratch_sweep_hooks/disk/ (2): audit.rs tests.rs
rust/guard/src/guards/scratch_sweep_hooks/disk/audit/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/disk/low/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/ (4): cargo.rs evict.rs leftovers.rs trees.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/evict/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/leftovers/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/tmp/ (1): tests.rs
rust/guard/src/guards/scratch_sweep_hooks/sweep/trees/ (2): fixture.rs tests.rs
rust/guard/src/guards/stall_watchdog_hooks/ (1): pass.rs
rust/guard/src/guards/stall_watchdog_hooks/pass/ (1): tests.rs
rust/guard/src/guards/static_runs_hooks/order/ (1): tests.rs
rust/guard/src/guards/workflow_hooks/ (1): tests.rs
rust/guard/src/suite_tools/ (2): deps.rs messages.rs
rust/guard/src/suite_tools/deps/ (2): own.rs tests.rs
rust/guard/src/suite_tools/deps/own/ (1): tests.rs
rust/guard/src/suite_tools/messages/ (1): worst.rs
rust/guard/src/suite_tools/trace/ (1): tests.rs
scripts/ (7): CLAUDE.md git-askpass-token.sh land-tooling.sh records-move.sh state-sync.sh sync-with-main.sh take-tip.sh
scripts/container/ (4): builder-brief.md builder-report-format.md page-session-rules.md setup-dev-env.sh
scripts/gates/ (9): claims-gate.sh closing-checks.sh cohort-gate.sh entry-gate.sh l7r-gate.sh plan-gate.sh review-gate.sh
    review-tree.sh verify_wait.sh
scripts/hooks/ (3): finished-run-hooks.sh l7r-guard.sh l7r-hook
scripts/hooks/lib/ (2): failed-open-log.sh tool-source.sh
scripts/measure/ (1): inline-census.sh
scripts/pages/ (2): page-session.sh pull-queue.sh
scripts/reviews/ (1): layout_carry.sh
tests/hooks/fixtures/ (4): bash-parse-corpus-2026-09.json command-window-2026-09-13.json guard-refusals-2026-09.json
    main-tree-refusals-2026-09.json
tests/hooks/ (54): hookrun.sh parts.sh test-blocked-fetch-hooks.sh test-builder-brief-hooks.sh test-builder-pool-hooks.sh
    test-builder-stop-hooks.sh test-check-bundle-hooks.sh test-checks-hooks.sh test-claims-file-hooks.sh test-claims-gate.sh
    test-clone-sync-hooks.sh test-closing-checks.sh test-cohort-gate.sh test-conflict-marker-hooks.sh test-context-cap-hooks.sh
    test-coordinator-hooks.sh test-discard-hooks.sh test-engine-freeze-hooks.sh test-entry-gate.sh test-escalation-hooks.sh
    test-event-log-hooks.sh test-feature-approval-hooks.sh test-finished-run-hooks.sh test-gate-hooks.sh
    test-gate-write-hooks.sh test-gm-tree-hooks.sh test-idle-tests-hooks.sh test-l7r-gate.1.sh test-l7r-gate.3.sh
    test-l7r-gate.5.sh test-l7r-guard.sh test-land-tooling.sh test-ledger-hooks.sh test-main-tree-hooks.sh
    test-make-only-hooks.sh test-measure-hooks.sh test-new-file-hooks.sh test-no-branch-hooks.sh test-pair-hooks.sh
    test-parts.3.sh test-phase-source-hooks.sh test-plan-gate.sh test-pool-idle-hooks.sh test-readme-hooks.sh
    test-record-edit-gate.sh test-review-gate.sh test-review-round-hooks.sh test-review-tree.sh test-set-down-hooks.sh
    test-stall-watchdog-hooks.sh test-state-sync.sh test-static-runs-hooks.sh test-sync-with-main.sh test-workflow-hooks.sh
tests/tooling/fixtures/brief_load/ (3): g1-check-a.md owed-buildings-1.md s-write.md
```


### T37 (<why: the finding or measurement that files it>)

- **Approach**: a suite each, `tests/hooks/test-records-move.sh` and `tests/hooks/test-page-session.sh`, on a fixture tree with a stub `scripts/gates/l7r-gate.sh` answering `layout shape|common|role-tree pages` (T073's hand check, 2026-12-01), and the hooks-test roster in the `Makefile` naming the two scripts so the suites run.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T37 Approach (checklist part A)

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



### T39 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T39 Approach (checklist part A)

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

### T40 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T40 Approach (checklist part A)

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


### T76 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T76 Approach (checklist part A)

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

<!-- plan-archive: T75 to T75 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T77 to T77 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
### T78 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T78 Approach (checklist part A)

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


### T79 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T79 Approach (checklist part A)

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

### T81 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T81 Approach (checklist part A)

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

### T82 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T82 Approach (checklist part A)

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

### T84 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T84 Approach (checklist part A)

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

### T86 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T86 Approach (checklist part A)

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

### T87 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T87 Approach (checklist part A)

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

### T85 (T073 found it: the two scripts' two-shape cases were run by hand on a stub gate, 2026-12-01, and nothing pins them)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T85 Approach (checklist part A)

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

### T88 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T88 Approach (checklist part A)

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



### T94 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T94 Approach (checklist part A)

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

### T90 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T90 Approach (checklist part A)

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

### T93 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T93 Approach (checklist part A)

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

### T95 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T95 Approach (checklist part A)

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

### T96 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T96 Approach (checklist part A)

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

### T104 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T104 Approach (checklist part A)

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


### T107 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T107 Approach (checklist part A)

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

