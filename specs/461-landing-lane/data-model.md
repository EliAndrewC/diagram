# Feature 461 data model: the lane's entries, batches, states and log line

Load this file when: building or reading the lane's files (`plan.md` D3, D5-D9, D14).

Every file is in the clone's git common directory (`git rev-parse --git-common-dir`), shared by the clone, the pool trees and the
lane's tree. States are COMPUTED from the refs, `origin/main` and the log, never typed into a file (the queue's rule,
`rust/guard/shared/src/builder_queue.rs`), so a runner that dies is restarted with nothing to repair.

## Refs

| ref | written by | holds | deleted by |
|---|---|---|---|
| `refs/l7r/hand-in/<feature>-<task>` | `make builder-done` step 2 | the scratch commit of the builder's work on its old base | `make builder-done` step 6 |
| `refs/l7r/done/<feature>-<task>` | `make builder-done` step 5 (as today) | the hand-in: one commit, its parent the hand-in's base: `origin/main` at `origin`, `staging`'s tip at `staged` (a build half's: the base its tree started at, D17) | the lane, after the push that lands it; or superseded by the task's next hand-in |
| `refs/heads/staging` (2026-11-28, `plan.md` D16) | a hand-in (D17), the taking of main (D18), a tier's ejection (D21): `git update-ref <ref> <new> <old>` only | every hand-in made at `staged`, one commit each on its first-parent chain, with the merges that took main and the reverts that ejected a change | never; it only moves forward |
| `refs/heads/develop` (D16) | the correctness tier alone (D20) | a commit of `staging`'s chain the tier ran green | never; it only moves forward |
| `origin/staging`, `origin/develop` (D16's backup push) | the tools' detached `backup-push` child alone, fast-forward only | a BACKUP of the local branch's tip, pushed only when the branch has stood ahead of `origin/main` past `STAGE_BACKUP_S` or `STAGE_BACKUP_COMMITS`; nothing reads work from it | never; left where it stands |
| `refs/l7r/base/<feature>-<task>` (D18) | `make builder-tree`, at `START_BASE` = `develop`, where `origin/main` holds commits `develop` lacks | the tree's own base: `develop` with `origin/main` merged in | the tree's release |
| `refs/l7r/batch/<id>` (D22) | the lane, when a batch forms; a fix-up's hand-in; a revert | the batch's candidate: what is gated and pushed | the lane, when the batch ends |

## A hand-in (one lane entry)

A done ref whose pool-log `done` line carries `"handed_in": true`. Its fields, as the lane reads them:

| field | from |
|---|---|
| `feature`, `tasks` | the ref's name and the `done` line's `detail` |
| `commit` | the ref |
| `base` | the commit's parent: the clone's HEAD in phase 1, `origin/main` from phase 2, `staging`'s tip at `staged` (`HAND_IN_BASE`, a recorded setting: `plan.md` D17, D19); the `done` line says which (`"base": "staged"`) |
| `at` | the `done` line's `utc` (the queue order) |
| `subject` | the commit's subject (the landing's NOTE is built from these) |
| `repair_of` | the repair entry it answers, where its brief named one |

Its state, the first that holds:

1. `landed` - `origin/main` holds a commit of its author time and subject (`builder_done::uncarried`'s test, asked of
   `origin/main`);
2. `in batch <b>` - an open batch's `batch` line names it and its last line is not an `eject` (before `superseded`, 461 T53: the
   change a batch is landing stays its, a later hand-in of its task waiting until the batch ends);
3. `superseded` - a later hand-in of the same task exists;
4. `ejected` - the lane log's last line for it is `eject`; it names its repair entry;
5. `waiting on its closing half` - a build half's (its tree's last `brief` line since the tree was held says `"kind":
   "build-half"`): formed into no batch, its closing half's hand-in superseding it (461 T90);
6. `waiting`.

## A batch

| field | meaning |
|---|---|
| `batch` | `lane-<n>`, n counting up over the lane's batches (461 T101; a batch formed before it is `<feature>-<n>`, and its id stays in the log) |
| `changes` | every waiting hand-in in hand-in order, whatever its feature, cut at the first one held behind an open batch, or at `LANE_MAX`, whose default is no limit (461 T101; `plan.md` D5) |
| `runs` | each gate attempt: its `set` (the short shas run), its attempt file, its exit, its minutes |
| `landed`, `ejected` | the changes so far |

A batch takes its changes' shas when it forms (the `batch` line), so a later hand-in that moves a task's done ref changes no open
batch. That later hand-in is `waiting` until the batch ends: carried on top if the batch landed the earlier commit (its earlier half
already on main, the carry's empty hunks skipped), or superseding it if the batch ejected it, the earlier one's repair entry then
read as closed (`superseded`). Phase 2 had no halving: a red the record cannot place ejected every change of the batch into ONE
repair entry (`plan.md` D6, "By phase"); since 461 T24 it is halved (D6 step 3), each set its own `run` line, a green one its `push`
line, and a change ejected `red` after its own one-change red run or `inferred` when left last.

Its states: `forming` -> `carrying` -> `gating <n>` -> (`halving` -> `gating <n+1>` ...) -> `pushing` -> `landed`, or `stopped`
(a US5 case: the arbiter owed - a task's second pinned red, `plan.md` D6 step 4 - or the runner killed). A green batch whose push
failed twice is not `stopped`: it files one `integrate` repair entry (`why` `push`) and ends.

A task's PINS are its `eject` lines with `why` `red`, `inferred` or `unplaced`, any batch (a change ejected after its own one-change red run is `red`, so pinned); a red half of two changes or more pins nothing, a `conflict`
ejection pins nothing. At a task's second pin the lane files no repair: the batch stops and the round arbiter is owed.

## A repair entry (`l7r-lane/repairs.jsonl`, one JSON line)

```json
{"utc": "2026-11-28T03:12:09Z", "repair": "r3", "feature": "461-landing-lane", "tasks": ["T13"], "kind": "fix",
 "ejected": ["<done commit sha>"], "batch": "461-7", "why": "red", "units": ["rust/gate/crates/land test"],
 "attempt": "<common>/l7r-lane/attempts/461-7-2.log"}
```

`ejected` is always a list of full shas (461 T15): the one change the gate placed, or every change of an `unplaced` batch (or of an
`integrate` set), so a reader takes one shape. `feature` is the spec directory's name. `why` is `red` (the gate placed it), `inferred` (the last left after the halving), `unplaced` (phase 2: a whole batch whose red
the gate's record cannot place, ejected as one entry), `conflict` (kind `integrate`: the lane's carry of the change stopped in conflict, 461 T25; `units` are the conflicting files, `attempt` the carry's output; the batch's other changes go on), `carry` (kind `integrate`: the change's carry stopped with no conflicting path but not on the lane's own tree, 461 T25 Decision 4; `units` the carry's own stop lines),
`push` (kind `integrate`: a green batch whose push failed twice; `tasks` every change of the set, `attempt` the push's output), or
`arbiter` (filed once the round arbiter's ruling on a task's second pin is recorded; `attempt` names the ruling). Every entry is
taken by a fresh builder the coordinator dispatches (`plan.md` D7's table). The queue reads an entry as READY until a hand-in names it in `repair_of`, then as built; the queue's
own states otherwise (`builder_queue/repairs.rs`).
AN ENTRY IS A CHANGE'S REPAIR ONLY WHERE AN `eject` LINE NAMES IT (461 T15): the runner files the entry before its `eject`
lines, and a runner killed between them resumes what the log has not ejected as a new attempt, which may land a change the entry
lists - so the queue hands out an entry only once a lane `eject` line carries its id (`log::repairs_open`), and the repair's changes
are those `eject` lines' `change`s, never the entry's `ejected` alone. A unit of `units` is `<crate dir> <step>`, or for a Phase line
naming several crates (a `cover-build` of a family) one unit over all of them, `<dir> <dir> <dir> (+<k> more) <step>`. A file the cover step lists with lines no test reaches
is `<file> cover-run` (461 T86).

## The log line (`l7r-lane/lane.jsonl`, one JSON line a transition)

```json
{"utc": "2026-11-28T03:01:44Z", "event": "run", "batch": "461-7", "n": 2, "set": ["a1b2c3d4e5", "f6a7b8c9d0"],
 "code": 1, "minutes": 6.8, "attempt": "<common>/l7r-lane/attempts/461-7-2.log", "red": ["rust/gate/crates/land test"]}
```

| `event` | written when | its own fields |
|---|---|---|
| `start`, `stop` | the runner starts or ends | `pid`, `why`; a `start` also `built`, the commit the runner's tool was built from, where the launcher handed its build's id (T153) |
| `stop` (of a batch) | the tripwire by task fires (461 T18) | `batch`, `why` `arbiter`, `trigger` (`ask:lane-<task>`, `-<n>` from a third pin), `spec`, `tasks`, `held` (the changes it holds), `attempts` |
| `batch` | a batch is formed | `batch`, `changes` |
| `carry` | the batch's carries end | `code`, `conflict` (files): code 0 with files where a change's carry conflicted and it was ejected (461 T25, its `eject` line before), not 0 where a carry stopped on the lane's own tree (a `make` that could not start, or the carry's refusal of a tree holding unfinished work) and the batch stays open; a change's carry that failed otherwise is ejected `why` `carry` as a conflict is |
| `run` | a gate attempt ends | `n`, `set`, `code`, `minutes`, `attempt`, `red` (the attributed units) |
| `flaky` | a gate red only in `hooks-test` had its failed suites run again alone, and some passed (461 T125) | `n` (the red attempt), `suites` (those green alone), `logs` (their kept logs, `l7r-hooks-failed/`), `rerun` (the re-run's output, `attempts/<batch>-<n>-hooks.log`), `tree` (the content run, the lane's tree's `HEAD^{tree}`), `again`: true where every failed suite passed and the same set runs again whole as the next attempt (once on one content of the tree), false where another stayed red and the red was narrowed to it |
| `attribute` | a red is read | `candidates` (the changes it names), `how` (`record`, `candidates` - every unit names a change, some several: the halving runs over those, the others riding, 461 T78 - or `none`) |
| `push` | a set is pushed, or its push failed after a green gate | `set`, `code` (0, 3 merged, other); `failed: true` where the push failed (461 T19: the batch's first runs the set again on the new `origin/main`, its second files the `integrate` entry) |
| `eject` | a change leaves the batch | `change`, `repair`, `why`; at a second pin (461 T18) `repair` null, `arbiter` (the trigger it waits on) and `attempt`; the ruling's repair's line `of_batch` in place of `batch` (the batch ended at its `stop`), `why` `arbiter` |
| `landed` | the batch is done | `landed`, `ejected`, `runs`, `minutes` |
| `owed` | the coordinator is owed a line | `line` (the status `make lane-wait` prints); `stopped: true` on the runner's own line that it stopped with the batch open (461 T15), which no death line follows; `why` `hold` with `held_since` (the hold's `utc`) on the wait's line for a hold gone stale over waiting work (461 T152), said once a hold |
| `hold`, `release` (461 T152) | `make lane-hold` places the hold, `make lane-release` lifts it; the hold itself is the file `l7r-lane/hold.json` (one JSON object: `utc`, `reason`, `who`), these lines its history | `reason`, `who`; `held_since` (the hold's `utc`) on `release`; never a `batch` field. A runner the hold ends writes its `stop` line with `why` `make lane-hold` |

`make lane-wait` prints the `line` of every `owed` event past `l7r-lane/read-mark` (a byte offset into the log) and moves the
mark. `make task-time` keeps reading the landing's own Phase and `end` lines, which `make land` in the lane's tree still writes
to the feature's event log.

## Recovery

At start the runner reads the log's last batch: one not `landed` or `stopped` is resumed from its last finished event - its tree is
brought to `origin/main` again and its remaining changes run as a new attempt (a set already pushed is on `origin/main` and so
reads `landed`).

## The three branches (2026-11-28, `plan.md` D16 to D24)

What the staged setting adds. Nothing above is removed: the `origin` setting reads it unchanged.

**A hand-in's state under the staged setting**, the first that holds - `ejected` is asked BEFORE `landed`, because a change
ejected by a revert stays in the ancestry of the branch that lost its code (D21):

1. `ejected` - a later `eject` line names it;
2. `landed` - `origin/main` holds its commit (ancestry: the same commit travels the whole way);
3. `in batch <b>` - an open snapshot batch's `batch` line names it;
4. `on develop` - `develop` holds its commit: a task that waits on it is ready (D18);
5. `on staging` - handed in, not yet moved;
6. `waiting on its closing half` - a build half's, kept off `staging` (D17);
7. `superseded`, as above.

One function of `l7r_shared::lane_log` answers "does this ref hold this hand-in": held by ancestry and not ejected (D21's table of
its readers).

**A snapshot** (the correctness tier, D20): `sha` (`staging`'s tip when frozen), `changes` (the hand-ins between `develop` and it
on the first-parent chain), its runs; ended by a `moved` line or an ejection.

**A snapshot batch** (the lane, D22): a `batch` line with `"mode": "snapshot"`, `snapshot` (`develop`'s tip when frozen), `base`
(`origin/main` then) and `changes`; its candidate at `refs/l7r/batch/<id>`. A `batch` line with no `mode` is an `origin` batch.

**The log's lines.** Every line the correctness tier writes carries `"tier": "check"`; a line with no `tier` is the lane's.

| `event` | written when | its own fields |
|---|---|---|
| `snapshot` | the correctness tier freezes one | `sha`, `changes` |
| `moved` | `develop` moves | `to`, `from`, `changes` (the hand-ins it gained), `minutes` (since the snapshot) |
| `take-main` | `staging` takes main | `main`, `to`; `conflict` (files) where it could not and an `integrate` entry was filed |
| `revert` | a change is ejected by a revert | `change`, `commit` (the revert), `on` (`staging` or the batch), `with` (changes reverted with it), `carried` (those the tool put back) |
| `built-on-refused` | the lane ejects a change a tree was started on, and at that tree's hand-in | `change`, `tree`, `tasks`, `outcome` at the hand-in |
| `backup-push` | a backup push of `staging` or `develop` ends (D16) | `branch`, `sha`, `ok`, `seconds`; `output` (the push's last line) where it failed |
| `knob` | a setting of the switch record changes (D19) | `knob`, `from`, `to`, `why`, `who` |

`eject` gains `why` `with` (reverted with another change and not carried back clean); a repair entry gains `why` `main` (kind
`integrate`: `staging` could not take main, or a merge that took main is where a prefix turns red) and, for a fix-up, `batch`
naming the candidate ref its hand-in goes onto; and `why` `hold` (kind `integrate`: a first-pass hold that has ended batches past
`HOLD_WAIT_S`, D22).

**The pool's log** gains `hand-in-conflict` (`tree`, `tasks`, `paths`), written under both settings when a hand-in stops on a
conflict the builder must resolve (D17 step 2, D23); a tree's registry entry gains `start` (`develop` or `origin`) and `base`.
