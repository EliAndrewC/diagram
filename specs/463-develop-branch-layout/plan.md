# Implementation Plan: a develop branch - a standard layout in place of the session-named clone

**Branch**: none (main, in the session clone `diagram-backlog` until this plan's step 8 moves the coordinator out of it) |
**Date**: 2026-12-01 | **Spec**: `specs/463-develop-branch-layout/spec.md`

**Input**: `spec.md` (FAITHFUL at round 3 of its started-now amendment, 2026-11-28), `request.md` (the GM's words of 2026-11-28,
read whole), and the GM's go-ahead of 2026-12-01, recorded in feature 466's `request.md` ("The GM's request"), verbatim: "Yeah,
let's definitely do the develop branch layout, with the ten open bug fixes interleaved beside it." That go-ahead is not in this
feature's `request.md`; this plan does not add it there (the session's to file).

## Summary

Today every tool stands on one shape: `/diagram` is a mirror of `main`, the coordinating session works in a clone named for the
session (`/diagram/.clones/diagram-backlog`), and the builder pool, the correctness tier and the lane are worktrees of that clone,
`<clone>-b<N>`, `<clone>-check`, `<clone>-land`. The clone's git directory is the store the tiers move by compare-and-swap
(`staging`, `develop`, `refs/l7r/*`) and the home of every log (the lane's among them). The spec's layout (FR-002, variant (b),
the GM's choice): `/diagram` the one checkout, clean on `main`; every worktree off it; no clone.

Git cannot hand a worktree from one repository to another, and the tiers' swaps need ONE ref store, so the plan does the move in
three kinds of step, in this order:

1. **The tools learn both shapes** (steps 2 to 6): one resolver answers "the main checkout", "the git common directory", "the
   coordinator's tree" and "where a tree of a role is made", from git and the pool's registry, never from a name. Under today's
   shape it answers what the tools answer now; each step lands and changes nothing on disk.
2. **The move** (steps 7 and 8, last by FR-008): the new trees are made off `/diagram` and warmed while the old pipeline runs
   (additive); then ONE short cutover, with the lane held between batches and the old pool's trees free, fetches the refs and copies
   the state into `/diagram`'s git directory and rewrites the registry, so the next hand-in lands from the new trees.
3. **The rest on the new ground** (steps 9 to 13): task branches in place of the done refs, the documents, the old shape's arms
   removed, the clone parked, and last the park deleted.

Each step is one task for one builder (at most three jobs, each named), carries `research: rendering` (tooling), lands green on
its own through the route to `main` in force at the time, and names its rollback. The steps of kind 1 and 3 are pool tasks built
beside the ten open bug fixes (466's request); steps 7, 8, 12 and 13 are operations the coordinator runs with the migration's
command and records, each still landing a commit (its record) through the route.

## Technical Context

**Language/Version**: Rust (the workspace's pinned toolchain, `rust/Cargo.toml`); bash for the Makefile and the scripts.

**Primary Dependencies**: the guard's `rust/guard/shared` (`session.rs`, `tiers.rs`, `builder_pool.rs`, `tree.rs`) and its guards
(`no_branch_hooks.rs`, `main_tree_hooks.rs`, `clone_sync_hooks.rs`, `builder_pool_hooks.rs`, `scratch_sweep_hooks`); the gate's
crates `task` (`builder_tree.rs` and `builder_tree/`), `land` (`branches.rs`'s `advance`, `hand_in`, `backup.rs`,
`file_staged`), `lane` (the runners), `measure` and the other readers of the common directory (the census below); the scripts
`sync-with-main.sh`, `scripts/gates/l7r-gate.sh`, `scripts/hooks/l7r-guard.sh`, `scripts/hooks/lib/tool-source.sh`,
`take-tip.sh`, `state-sync.sh`, `land-tooling.sh`. No outside dependency is added; no new crate (the migration's command is a
subcommand of the `task` crate's pool code, D6).

**Storage**: files in the git common directory, today `/diagram/.clones/diagram-backlog/.git`, after the cutover `/diagram/.git`:
the lane's log `l7r-lane/` (`lane.jsonl` 3,407 rows, `repairs.jsonl` 103, `findings.jsonl` 175, observed 2026-12-01, method:
`wc -l`), the registry `builder-pool.json`, the refs `refs/heads/{staging,develop}` and `refs/l7r/*`, and the rest of its entries
(logs, locks, caches; step 1's inventory lists every one). Host state in `/diagram/.clones/`'s dot entries (`.sync.lock`, `.session-clones/`, `.tools/`,
`RESEARCH-CLAIMS.md`, the render-sync status files). The migration's record: `specs/463-develop-branch-layout/migration.md`,
begun by step 1 and appended by each step before the step lands.

**Testing**: each changed crate's tests at 100% line coverage, red first (`make rust-test CRATE=<dir>`); each changed guard's
suite (`tests/hooks/test-<guard>.sh`, `make hooks-test`); scratch worlds in both shapes - today's (a mirror, a clone, pool trees)
and the new (a checkout, `.worktrees/` off it) - built as the lane crate's `runner/run/tests/switch.rs` builds its world, with a
local bare `origin`.

**Target Platform**: the Linux container the sessions run in.

**Project Type**: the project's own tooling (guard, gate binary, scripts, Makefile targets, documents).

**Performance Goals**: none of throughput: the spec closes on no threshold (US2). What the move costs is counted: the drain at the
cutover (minutes the pool took no handout), the cold builds of each new tree (FR-007), the pause of the lane (minutes held).

**Constraints**: `main` moves only on a green run of the full gate over exactly what lands (FR-005); no history rewritten - no
rebase, squash, amend or force push, every ref fetched fast-forward only (US3); a hand-in that conflicts or fails its own checks
never reaches `develop`; no tree removed while it holds work found nowhere else; `/diagram`'s `origin` remote left as it stands
(`docs/session-clones.md`, stop-work step 4, the GM 2026-10-03); render-sync keeps writing `/diagram`'s renders in place.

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
- **VI**: PASS - every step below names its verification; a code step's is its crates' tests red first and the guard suites, then
  `make land`'s gate at its landing; a move step's is the migration's check (`make layout-check`) before and after, the counts of
  FR-007's table, and the next hand-in landing through the new route (SC-006).
- **X**: PASS - new code owes 100% of its lines from its own tests (the project's CONVENTION); no function past 100 lines; the
  resolver is a new file (`rust/guard/shared/src/layout.rs`) and the migration's command a new module (`builder_tree/layout/`),
  so no file in the census grows past 1,000 lines by this feature - a step that would says so in its task. Every knob is a named
  constant with its label beside it (D2, D3).
- **XII**: N/A - nothing a generator asserts about the world; every task is `research: rendering`. Each tooling decision below is
  labeled (measured / observed / CONVENTION / GUESS knob / the easier route).
- **XIII**: PASS - the baseline before the first edit, in a detached worktree (`git worktree add --detach`), never a stash: `make
  rust-test CRATE="rust/guard rust/gate/crates/task rust/gate/crates/land rust/gate/crates/lane"` and `make hooks-test
  HOOKS_ALL=1`, their counts recorded by step 1 in `migration.md` (not yet taken: the number is step 1's, before any edit). What
  each change is held to: its tests, its callers (the coordinator's commands, the lane and the tiers landing as before), the guard
  suites in both shapes, and FR-007's counts; a different path in a log line is not a regression.
- **XIV**: PASS - found while reading, and fixed where found: `main_tree_hooks.rs`'s `mirror` cuts the tree's top at `/.clones/`,
  so in a tree under `/diagram/.worktrees/` it would take the tree itself for the mirror (step 2); `tiers::clone_of` reads the
  switch record from the common directory's parent, which after the cutover is `/diagram`, the clean `main` checkout, not the
  coordinator's tree (step 2); `builder_pool::across` reads `<dir>/.git/builder-pool.json`, which is a file, not a directory, in a
  worktree (step 2). Each would refuse good work or read a wrong knob in the new shape; none misbehaves today.
- **XV**: PASS - steps 2 to 6 are each usable alone (they change nothing on disk); a blocked step stops only the ones after it.
- **XVI**: PASS, with the readings named for spec-fidelity's plan review (each the session's, none the GM's): (a) D1 - the trees
  under `/diagram/.worktrees/`, the coordinator's named `coordinator`; (b) D1 - the coordinator's tree detached, not on `develop`;
  (c) D4 - the builders' trees made anew off `/diagram` (git cannot move them between repositories), their caches cold and counted,
  where keeping the old paths would keep the session's name in every tree; (d) D5 - "No feature branches" (the GM 2026-07-27)
  stands for a session; only the pool's handout makes a task branch; (e) D7 - the cutover waits for the old pool's trees to be free,
  US3's "or the move waits for it"; (f) D8 - a clone other than the coordinator's is parked only when its work is found elsewhere,
  else the GM is told. None drops a requirement.
- **XVII**: N/A - no README.
- **XVIII**: PASS - each new refusal (the handout paused for the cutover, an edit in the parked clone, a hand-made `task/` branch, a
  removal of a tree holding work) ships with a test that fails when the refusal is deleted, and the gate runs it.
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
| host state | `/diagram/.clones/.<name>` | `/diagram/.worktrees/.<name>`, each moved in the step that moves its last reader |

`.worktrees/` is gitignored as `.clones/` is (step 10 adds the line; the `.gitignore` the census names). The directory and the
coordinator's name are knobs, `L7R_TREES_DIR` (`.worktrees`) and `L7R_COORDINATOR_TREE` (`coordinator`), read in `layout.rs`
only. Label: CONVENTION (the spec leaves the name to the plan). `.worktrees/` over keeping `.clones/`: an outside reader (US1)
would read `.clones/` as clones. The coordinator's role over a branch name: its tree is not on a branch (below).

The coordinator's tree is detached, as the clone's HEAD is today: `main` is checked out in `/diagram`, and git refuses a branch
checked out in two worktrees; `staging` and `develop` are moved by `update-ref` swaps (`land/branches.rs`, `advance`), which leave
a worktree that has the branch checked out with a stale index. Filing stays `make file-staged` (464 T61). Label: the easier
route (today's rule kept).

### D2 - one resolver, `rust/guard/shared/src/layout.rs` (FR-004)

One module answers, for a path: the main checkout, the git common directory (read from the `.git` file's `gitdir` and the
worktree's `commondir`, no process started, as `Session::main` walks today), the coordinator's tree (the registry's reserved
entry `coordinator`, D3; where none, the common directory's parent - today's clone), the switch record's home (the coordinator's
tree), and where a tree of a role is made (`<clone>-<role>` today; `<checkout>/<L7R_TREES_DIR>/<role>` once the registry names
the checkout's trees). The guard and the gate both read it (the guard reaches no gate crate; the gate already depends on
`l7r_shared`). Every census entry that derives one of the five by a name - `split("/.clones/")`, `common.parent()`,
`join(".git")`, `format!("{name}-b{n}")`, `<clone>-land` - is switched to it, and no such derivation is left (a test greps the
crates for the five forms, as 451's `pools` test reads the registry and not a name).

Why a resolver first: the spec's "a guard and the layout it guards change in the same step" is met by construction - the guards
and the tools read the layout from one record (the registry), so the cutover changes the record and every reader follows at
once. Where a guard's RULE must change (the session-name routing of `clone_sync_hooks.rs`), the new rule lands in step 2 and
answers today's shape as the old one did. Label: the easier route.

### D3 - the registry names the coordinator's tree

`builder-pool.json` gains a third reserved holder, `coordinator` (beside `lane` and `check`, 461 D1 and D20): never free, never
handed out, outside the cap, kept by the sweep. Step 2 registers today's clone root under it (a write of the registry, no tree
moved); step 8 rewrites it to `/diagram/.worktrees/coordinator`. The guard's name routing (`Session::clone_dir`) answers the
registry's coordinator tree first and the claim map (`.clones/.session-clones/<id>`) only where the registry has none, so a
session needs no particular name once step 8 has run (US1).

### D4 - trees made anew off `/diagram`, caches cold and counted (FR-007)

A builder's cache is `~/.cache/l7r-cargo-target/<the tree's directory name>` (`scripts/gates/l7r-gate.sh`, `TARGET`), and cargo's
fingerprints hold the absolute path: a moved tree goes cold, its tool build 0.11 s to 66.5 s and the guard's test build 0.08 s to
41.7 s (measured 2026-11-26, method: the header of `rust/guard/shared/src/builder_pool.rs`); a first closing-checks run cold took
14 to 30 minutes against about one warm (observed 2026-11-26, method: `docs/process-decisions.md`, "Two code builders at once").
The old trees cannot be moved into `/diagram`'s repository in any case, so the new ones are made with `git -C /diagram worktree
add --detach`, and step 7 warms each (the tool build and the guard's test build) BEFORE the cutover, while the old pool still
lands. The record states, per tree, the two builds' minutes and the disk each cache took, before step 7 lands (US3). Keeping the
old paths (`/diagram/.clones/diagram-backlog-b1` as a worktree of `/diagram`) would keep the caches warm and the session's name
in every builder's path; not taken, by US1. Disk: 200 GB free on `/diagram`'s volume (observed 2026-12-01, method: `df -h`);
the caches observed 2026-11-27 were 39 GB (`-land`), 16 GB (`-b1`) and 104 GB (the clone's) (461 plan D1, method: `du -sh`);
step 1 measures every cache, and step 7 warms trees in turn, each only where the sweep's disk floor still stands after it,
the rest warmed on first use and counted.

### D5 - task branches in place of the done refs (FR-002)

The handout (`make builder-tree`) makes `refs/heads/task/<feature>-<tasks>` at the base the knob sets (`start-base`) and checks it
out in the tree; `make builder-done`'s hand-in reads the branch's tip where it read `refs/l7r/done/<feature>-<task>`; the lane and
the correctness tier read both forms while any done ref stands, so nothing in flight at the switch is dropped; the branch is
deleted at the tree's release, after its work is on `main` or returned as a repair (its commits are reachable from `main` or kept
under the repair's ref - nothing lost). The knob `L7R_HAND_IN_REF` (`branch` | `done-ref`, default `branch` from step 9) is the
rollback: `done-ref` returns the handout to today's form, and the reader of both stays. The no-branch guard allows a `task/`
branch made by the handout's own command and keeps refusing a branch a session makes by hand (`NO_BRANCH_OK` still its escape):
"No feature branches" (the GM 2026-07-27) is a session's rule and stands. Label: the easier route; the knob is a switch, with
no number to guess.

FR-006 holds through it: the base stays the `start-base` and `hand-in-base` knobs in the switch record (`make tiers SET=...`),
read from the coordinator's tree (D2) in every shape.

### D6 - the migration's command: `make layout-check`, `make layout-move STEP=<s>`, `make layout-restore STEP=<s>`

A module of the `task` crate beside the pool's code (`builder_tree/layout/`), the pool being the one writer of trees (451 T285).
`STEP` is `trees` (step 7), `cutover` (step 8) or `park` (step 12). `layout-check` writes nothing: it prints every precondition
of the next step with its state and fix, every action it would take, and the counts of FR-007's table as they stand. `layout-move`
refuses, nothing written, while any precondition does not stand (the form of `make tiers-staged`'s refusals). `layout-restore`
undoes a step whose park still stands. Every ref it carries is fetched without `+` (a non-fast-forward is refused, never forced);
every file it copies is checked by rows and SHA-256 before the old copy is renamed `<name>.moved-463` (never deleted) and made
read-only, so no writer appends to the old one. Each run writes a `layout` line on the lane's log.

### D7 - the cutover's preconditions, and the drain (US3, FR-007)

`layout-move STEP=cutover` runs only when: the lane is held (`make lane-hold`) with no batch open; the correctness tier has no
run in flight; every tree of the old registry other than the reserved ones is free (no task holds it) - so every builder's work
is either handed in (its done ref waiting, carried by the fetch) or not yet begun; the clone's own tree is clean (the coordinator
files or commits first); the new trees of step 7 exist; no ref of the same name in `/diagram` points elsewhere. To reach "every
tree free", the coordinator pauses handouts (`make builder-tree` refused, naming the cutover, until it runs or is called off,
`make layout-pause` / `make layout-unpause`) and the held trees finish their tasks - the ten bug fixes in flight among them
(466's request). The minutes the pool took no handout are the drain's cost, recorded. Label: US3's "or the move waits for it";
the length is unknown before (GUESS: under one task's length, about an hour, to be measured).

### D8 - clones other than the coordinator's (SC-002)

`/diagram/.clones/diagram-research` holds 34 commits not on its `origin/main` as last fetched (observed 2026-12-01, method: `git
log --oneline origin/main..HEAD | wc -l`, its remote-tracking ref possibly stale) and `/diagram/.clones/diagram-backlog-pages` is
a clone whose remote `backlog` is the session clone. Step 1 settles, for each, whether its work is reachable from `origin`; a
clone whose work is all reachable is parked with the session clone (step 12); one that holds work found nowhere else is named
to the GM in step 1's record and left standing until he rules - parked, never deleted, by this feature. The pages clone's
remote is re-pointed at `/diagram` in step 8 (its role kept; whether it becomes a worktree is step 1's finding to state).

## FR-007's four places

| what | before | after | the check that shows it came through |
|---|---|---|---|
| the lane's log | `/diagram/.clones/diagram-backlog/.git/l7r-lane/` (`lane.jsonl`, `repairs.jsonl`, `findings.jsonl`, `attempts/`, `read-mark`, `backup-push.json`) | `/diagram/.git/l7r-lane/` | rows and SHA-256 of each file equal after the copy, before a runner starts; the old directory renamed `l7r-lane.moved-463`, read-only; feature 461's US7 counts (`make task-time`) over a window ending at the cutover give the same numbers before and after, and over a window spanning it count each row once |
| the pool's trees | registry `/diagram/.clones/diagram-backlog/.git/builder-pool.json`; trees `/diagram/.clones/diagram-backlog-{b1,b2,b3,t269,t270,t271,check,land}` | registry `/diagram/.git/builder-pool.json`; trees `/diagram/.worktrees/{b1..b6,check,land,coordinator}` | at the cutover every old builder tree is free (D7); an old tree is parked (step 12) only when `git status --porcelain` is empty and its HEAD is reachable from a ref of `/diagram` or `origin` - else the step waits and names it |
| the build caches | `~/.cache/l7r-cargo-target/diagram-backlog{,-b1,...}` | `~/.cache/l7r-cargo-target/{coordinator,b1,...}` | cold by D4: each new tree's two builds' minutes and its cache's size in `migration.md` before step 7 lands; each tree's first closing-checks minutes read from the gate's record after |
| the hand-ins in flight | `refs/l7r/{done,hand-in,base,held,kept,fixup-ended,batch}/*` and `refs/heads/{staging,develop}` in the clone (11 done refs, observed 2026-12-01, method: `git for-each-ref refs/l7r`) | the same names in `/diagram/.git` | `git for-each-ref refs/l7r refs/heads/staging refs/heads/develop` in both lists the same names at the same commits; at step 8's close each done ref fetched has reached `main` or a `repairs.jsonl` row |

The other state of the common directory moves with the lane's log by the same rule. 22 of its entries have a namesake already in
`/diagram/.git` (`arbiter-owed.json`, `check-passes.jsonl`, `checks-open.json`, `escalation-state.json`, `gate-phases`,
`l7r-agent-prompts`, `l7r-cache`, `l7r-events`, `l7r-said`, `pairing-key`, `pairing-state.json`, `semantic-id-cache.json`,
`tool-usage.jsonl` and nine more, observed 2026-12-01, method: `comm -12` of the two listings): the clone's copy is the live one
and is moved in; `/diagram`'s is renamed `<name>.pre-463` and kept. Step 1 lists every entry with its rule (move, keep, drop as a
dead log) in `migration.md`; nothing is dropped by step 8.

## The steps

Each step: precondition, the change (and the guard that changes with it), its jobs, verification, how the pipeline runs after,
rollback. "Lands" means: through the route to `main` in force at the time - today a hand-in onto `staging`, the correctness tier,
the lane.

### Step 1 - the baseline and the inventory (records only)

- **Precondition**: FR-008's - a hand-in has passed `staging`, `develop` and `main`. Observed 2026-12-01 (method: the lane's
  log): 35 `landed` rows of snapshot batches (`lane-<n>`) with a change landed, the first `lane-1` at 2026-11-28T18:57:48Z, and
  the correctness tier's `moved` rows (`"tier":"check"`); the step traces one hand-in's commit through the three by its rows and
  writes it in `migration.md` (SC-006).
- **Jobs**: (1) the XIII baselines in a detached worktree and the census command below re-run, its count recorded; (2) the
  inventory: every entry of the clone's git directory and of `/diagram/.clones/`'s dot entries with its rule (FR-007's table),
  every cache's size, the disk free; (3) the other clones' state (D8), each with its finding.
- **Verification**: `migration.md` holds each figure with its date and method; `make stale-terms F=463` and the spec lint clean.
- **Pipeline after**: unchanged. **Rollback**: none needed (a record); revert the commit if wrong.

### Step 2 - the resolver in the guard (D2, D3)

- **Precondition**: step 1 landed.
- **Jobs**: (1) `layout.rs` with its tests in both shapes; `Session::main` and `Session::clone_dir` read it (the registry's
  coordinator first, D3), `tiers::clone_of`'s readers read the switch record from the coordinator's tree; (2) `main_tree_hooks.rs`'s
  `mirror` and `tree.rs`'s `classify` read the checkout from it, so a tree under the trees directory is a tree, not the mirror;
  `builder_pool::across` and `pools` read each registry through the common directory; (3) `clone_sync_hooks.rs`'s name routing
  and claim backstop read the coordinator's tree from the registry (today the clone, registered by this step's one write).
- **Guard with it**: each guard's suite gains its new-shape cases red first; today's cases unchanged and green.
- **Verification**: `make rust-test CRATE=rust/guard`; `make hooks-test HOOKS_ALL=1`; counts against step 1's baseline.
- **Pipeline after**: unchanged on disk; the guards answer as before (built from `develop` within minutes, 464 T62).
- **Rollback**: a revert filed onto `staging` (`make file-staged`); a guard that passes its self-check but refuses good work is
  stood aside by its escape (`MAIN_TREE_OK`, `NO_BRANCH_OK`, each with a reason) until the revert lands.

### Step 3 - the resolver in the gate's crates

- **Precondition**: step 2 landed.
- **Jobs**: (1) `task`: `builder_tree.rs`'s `<clone>-b<N>` and `standing.rs`'s role suffixes made by `layout`'s "where a tree of a
  role is made", `check.rs`'s and `standing.rs`'s `worktree` calls run in the common directory's owner; (2) `land` and `lane`: every
  path to the common directory, the backup push, `file_staged`, the runners' trees, through `layout`; (3) the other crates of the
  census that read `<clone>/.git` (`measure`, `reviews`, `plan`, `checks`, `record`, `pages` and the rest), through `layout`.
- **Verification**: `make rust-test CRATE="rust/gate/crates/task rust/gate/crates/land rust/gate/crates/lane"` and the other
  crates touched, red first for each new-shape case; the lane crate's `switch.rs` world passes unchanged.
- **Pipeline after**: unchanged. **Rollback**: a revert filed onto `staging`.

If job (3) proves too large for one builder (the census names 26 of the gate's crates), it is its own task, 3b, by the same rules.

### Step 4 - the scripts and the Makefile

- **Precondition**: step 3 landed.
- **Jobs**: (1) `l7r-gate.sh` and `l7r-guard.sh`: `TREE` and the cache key read the tree's top as git gives it (unchanged names
  today); `tool-source.sh`'s build home `.clones/.tools` through `L7R_TREES_DIR`'s parent rule; (2) `sync-with-main.sh` (the
  mirror step: fetch into `/diagram`'s `origin/main` and fast-forward, under the lock - in the new shape `origin/main` is one ref
  shared by every tree), `take-tip.sh`, `state-sync.sh`, `land-tooling.sh`, `git-askpass-token.sh` (credentials set per worktree,
  `extensions.worktreeConfig`, so `/diagram`'s `origin` is not changed); (3) the Makefile targets that name a clone.
- **Verification**: the scripts' suites (`tests/hooks/test-sync-with-main.sh`, `test-land-tooling.sh`, `test-state-sync.sh`,
  `test-l7r-gate.*.sh`) in both shapes; `make static`.
- **Pipeline after**: unchanged. **Rollback**: a revert filed onto `staging`.

### Step 5 - the new shape end to end, on a scratch world

- **Precondition**: steps 2 to 4 landed.
- **Jobs**: (1) a scratch world of the new shape (a checkout, `.worktrees/{coordinator,b1,check,land}` off it, a bare `origin`):
  a handout, a hand-in onto `staging`, the correctness tier moving `develop`, the lane landing `main`, a red hand-in kept off
  `develop`; (2) the guards' suites run with that world's trees as their cwd.
- **Verification**: the new test fails before steps 2 to 4 (run against their parent commit) and passes after.
- **Pipeline after**: unchanged. **Rollback**: a revert.

### Step 6 - the migration's command, on a scratch world (D6, D7)

- **Precondition**: step 5 landed.
- **Jobs**: (1) `layout-check` and `layout-move STEP=trees`; (2) `STEP=cutover` and its restore, on a world shaped like today's (a
  mirror, a clone, pool trees, a lane log with rows, done refs, a namesake state file): every check of FR-007's table asserted,
  and a restore after a hand-in landed post-cutover carries that hand-in's refs back; (3) `STEP=park` and its restore, and the
  handout pause (`layout-pause`).
- **Guard with it**: the pause's refusal and the parked clone's refusal (an edit in it names the coordinator's tree) each with a
  test that fails when the refusal is deleted.
- **Verification**: `make rust-test CRATE=rust/gate/crates/task`; the guard suite of the parked-clone refusal.
- **Pipeline after**: unchanged (the command is unused until step 7). **Rollback**: a revert.

### Step 7 - the move, part 1: the new trees made and warmed (additive)

- **Precondition**: step 6 landed; `make layout-check` clean for `trees`; the record states each tree's expected cold builds
  and disk (D4) and is landed first.
- **Jobs**: (1) `make layout-move STEP=trees`: `/diagram/.worktrees/{coordinator,b1..b6,check,land,review}` made off `/diagram`,
  detached at `origin/main`, written in `/diagram`'s registry, which no tool yet reads; (2) each warmed in turn (D4), the minutes
  and sizes measured; (3) the record appended.
- **Verification**: `make layout-check` lists the trees and their caches; the old pipeline lands its next hand-in (a lane row).
- **Pipeline after**: the old pipeline, unchanged; the new trees stand idle.
- **Rollback**: `make layout-restore STEP=trees` removes the new trees (empty by construction) and their caches.

### Step 8 - the move, part 2: the cutover

- **Precondition**: D7's, each shown by `make layout-check`; handouts paused (`make layout-pause`) and the drain complete.
- **Jobs**: (1) `make layout-move STEP=cutover`: the refs fetched into `/diagram` (FR-007's last row); the common directory's state
  copied by D6's rule (the lane's log first); the registry in `/diagram/.git` naming the new trees, `coordinator`, `lane` and
  `check` reserved; the coordinator's tree checked out at the clone's HEAD (its unfiled commits carried); the pages clone's remote
  re-pointed (D8); the old clone marked parked-pending (an edit there is refused, naming the coordinator's tree); (2) `make
  lane-start` from the coordinator's tree, handouts unpaused, the session's work moved to `/diagram/.worktrees/coordinator`;
  (3) FR-007's checks run and the record written - the drain's minutes, the lane's held minutes - and filed through the NEW route
  (`make file-staged` from the coordinator's tree), so its landing is the first hand-in through it.
- **Verification**: FR-007's four checks; a hand-in from a new builder tree lands on `main` (the lane's log); every done ref
  fetched has reached `main` or a repair.
- **Pipeline after**: the new layout; the old trees and the clone stand untouched, read by nothing.
- **Rollback**: `make layout-restore STEP=cutover` (lane held): the refs `/diagram` moved since are fetched back into the clone
  fast-forward only, the rows appended since are appended to the clone's log, the registry and the marker restored, the runners
  restarted in the old trees. Proven in step 6.

### Step 9 - task branches in place of the done refs (D5)

- **Precondition**: step 8 done and a hand-in landed through it.
- **Jobs**: (1) the handout makes and checks out `task/<feature>-<tasks>`, the release deletes it; (2) the hand-in, the correctness
  tier and the lane read the branch, and still the done refs; (3) `no_branch_hooks.rs` allows the handout's own branch, refuses a
  hand-made one - the guard and the layout it guards in this one step.
- **Verification**: the task crate's and the lane's tests red first; `tests/hooks/test-no-branch-hooks.sh`; the step-5 world run
  with branches; the next real hand-in lands from a task branch.
- **Pipeline after**: builders on task branches. **Rollback**: `L7R_HAND_IN_REF=done-ref` (`make tiers SET=...` form, recorded),
  then a revert if wanted; a branch in flight still lands, its reader kept.

### Step 10 - the documents (US1)

- **Precondition**: step 9 landed.
- **Jobs**: (1) `CLAUDE.md` and `docs/session-clones.md` (renamed `docs/worktrees.md`, a pointer left at the old name for one
  feature's life) describe the checkout, its worktrees and the three branches by name, and no session-named clone or private ref
  as a stage of landing; `.gitignore` gains `.worktrees/`; (2) the rest of the census's documents (`docs/`, `scripts/CLAUDE.md`,
  `rust/guard/CLAUDE.md`, `rust/gate/CLAUDE.md`, `.claude/agents/`, `.claude/skills/`, `.specify/`, `dev/*.md`); (3) the guard
  messages (`dev/guard-messages.tsv`) and help texts that name the old shape.
- **Verification**: the census command finds no document naming the old shape as current (a history line marked as one is kept);
  `make static`'s document checks.
- **Pipeline after**: unchanged. **Rollback**: a revert.

### Step 11 - the old shape's arms removed

- **Precondition**: step 10 landed; nothing has read the clone since step 8 (the guard's log and the lane's log show no path in
  it), checked by `make layout-check`.
- **Jobs**: (1) `layout.rs`'s old-shape answers and the claim map's routing deleted, with the guards' old-shape cases; (2) the
  gate's and the scripts' old-shape arms deleted; (3) the tests' worlds that build a clone moved to the new shape.
- **Verification**: the census command run again finds only history; every suite green against step 1's counts.
- **Pipeline after**: unchanged. **Rollback**: a revert (the restore of step 8 then works again).

If its jobs prove too large (the census names 342 test files and fixtures), (3) is split by crate into tasks of its own, by the
same rules.

### Step 12 - the clone and the old trees parked

- **Precondition**: step 11 landed; for each old tree and each clone D8 parks, `make layout-check` shows its tree clean and its
  every commit reachable from a ref of `/diagram` or `origin`.
- **Jobs**: (1) `make layout-move STEP=park`: each old worktree removed from the clone (`git worktree remove`, its directory's
  files then gone, its work everywhere else), the clone's `.git` moved to `/diagram/.worktrees/.parked/diagram-backlog.git`, the
  clone's directory removed; (2) the old caches left to the sweep's dead-tree rule, the host state of `/diagram/.clones/` moved to
  `/diagram/.worktrees/`, `.clones/` emptied; (3) the record.
- **Verification**: no directory under `/diagram/.clones/` but parked ones the GM has not ruled on (D8); `git -C /diagram worktree
  list` the whole layout; a hand-in lands after.
- **Pipeline after**: the new layout alone (SC-002). **Rollback**: `make layout-restore STEP=park` puts the parked `.git` back
  and re-makes the old worktrees at their commits (cold caches, counted).

### Step 13 - the park deleted (the point of no return)

- **Precondition**: a day of landing on the new layout since step 12 (GUESS: 24 hours, a knob, `L7R_PARK_DAYS` = 1); `make
  layout-check` shows every ref and every commit of the park reachable from `/diagram`'s refs or `origin`.
- **Jobs**: (1) the park deleted; (2) the record closed with FR-007's final counts (SC-005).
- **Verification**: the checks above, then `git -C /diagram fsck --connectivity-only` clean.
- **Pipeline after**: unchanged. **Rollback**: none - the reason the precondition reads every ref first. What a restore would
  need instead (a clone of `origin`) loses nothing, since every commit is there.

## Project Structure

### Documentation (this feature)

```text
specs/463-develop-branch-layout/
├── request.md     # the GM's words (never edited)
├── spec.md        # FAITHFUL
├── plan.md        # this file
├── migration.md   # the migration's record, begun by step 1, appended by each step before it lands
└── tasks.md       # from this plan, once its review is FAITHFUL
```

### Source code (repository root)

```text
rust/guard/shared/src/layout.rs            # new: the resolver (D2)
rust/guard/shared/src/{session,tiers,builder_pool,tree}.rs
rust/guard/src/guards/{main_tree,no_branch,clone_sync,builder_pool,scratch_sweep}_hooks*
rust/gate/crates/task/src/builder_tree/layout/   # new: the migration's command (D6)
rust/gate/crates/{task,land,lane,measure,...}/   # the census's readers
scripts/{sync-with-main,take-tip,state-sync,land-tooling,git-askpass-token}.sh
scripts/gates/l7r-gate.sh, scripts/hooks/l7r-guard.sh, scripts/hooks/lib/tool-source.sh
Makefile, .gitignore, CLAUDE.md, docs/
```

**Structure Decision**: the project's own tooling, in the crates and scripts that hold the layout today; one new module in the
guard's shared crate and one in the task crate.

## Complexity Tracking

None: no Constitution Check violation.

## FR-004's list

Made at plan time, 2026-12-01, by this command run at the top of the clone (re-run by step 1 and steps 10 and 11 from the tree
the coordinator then works in):

```sh
git grep -l -E '\.clones|session[ _-]clones?|clone_dir|clone_of|clones_dir|no_branch|NO_BRANCH|main_tree|refs/l7r/done|HAND_IN_BASE|hand_in_base|<clone>|\$\{?CLONE|diagram-backlog|sync-with-main|\{name\}-b|"-(land|check|review|tooling|pages)"|join\("\.git"\)|/\.git/|git-common-dir|show-toplevel' -- . ':!specs' ':!research' ':!**/archive/**' ':!dev/measurements' ':!dev/session-records' ':!dev/idle-log' ':!dev/rust-gate'
```

It walks outward from the functions the layout passes through (FR-004): `hand_in_base` (both, `builder_pool.rs` and
`tiers.rs`), the session clone's resolver (`Session::main`'s `/.clones/` cut, `clone_dir`, the claim map `.session-clones`),
`no_branch_hooks.rs` and `main_tree_hooks.rs` by their names; their callers by the names they pass (`clone_dir`, `clone_of`, the
`<clone>-<role>` forms); and the files that hold a name as a string (`.clones`, `diagram-backlog`, `refs/l7r/done`,
`sync-with-main`, `/.git/`, `join(".git")`). Each exclusion is a record of what happened, not a guard, script or document in
force: `specs/` and `research/` (features' and research's history), `**/archive/**` (archived records), `dev/measurements`,
`dev/session-records`, `dev/idle-log`, `dev/rust-gate` (dated run records). Nothing is cut short.

677 files (observed 2026-12-01, method: the command above, `| wc -l`): `rust/guard/src` 114, `rust/gate/crates/lane` 71,
`rust/guard/shared` 64, `tests` 61, `rust/gate/crates/land` 60, `rust/gate/crates/measure` 45, `rust/gate/crates/task` 40,
`dev` 30, `scripts` 29, `rust/gate/crates/reviews` 25, `docs` 13, `plan` 12, `checks` 12, `.claude` 10, `core` 9, `record` 8,
`pages` 8, `claims` 7, `ci` 6, `trials` 5, `tree` 5, `owed` 5, `rustc` 4, `cohort` 4, `arbiter` 4, `.specify` 4, the root 4,
`downloads` 3, `diffrun` 3, `author` 3, `pool` 2, one each in `rust/guard/CLAUDE.md`, `uncited`, `semantic`, `research`,
`bundle`, `rust/gate`, `l7r`. Of them 342 are tests and fixtures (a path with `tests`, `_tests.rs` or `fixtures`): each guard's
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
rust/gate/crates/checks/src/checks/ (4): file_scale.rs house_style_delta.rs spec_lint.rs stale_dirs.rs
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
rust/gate/crates/lane/src/runner/ (5): built.rs on_lane_tests.rs run.rs start_tests.rs tests.rs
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
rust/gate/crates/research/src/ (1): tools.rs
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
rust/guard/shared/src/builder_queue/ (3): facts.rs policy.rs tests.rs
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
