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
| `refs/l7r/batch/<id>` (D22; at `origin` since 461 T120) | at `staged`: the lane, when a batch forms; a fix-up's hand-in; a revert. At `origin` (461 T120, `runner/run/fixup.rs`): the lane, only when a batch asks its fix-up - the lane's tree's HEAD, the batch as carried; then the fix-up builder's hand-in, which moves it to ONE commit on that base (461 T155; by hand, `git update-ref`, until it lands) | at `staged` the batch's candidate: what is gated and pushed. At `origin` the batch as carried when its fix-up was asked, then the fix-up's one commit: never what is pushed - each attempt carries the changes again onto `origin/main` and that commit on top | the lane, when the batch ends |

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

A BATCH RED ONLY IN WHAT ONE PASS FIXES EJECTS NOTHING (461 T120; US4, FR-004 as amended 2026-11-28; `plan.md` D6 step 2a): where
every red of an attempt is a file the cover step lists with lines no test reaches, a crate's red `lint` or a crate's red `format`,
and each names at least one change of the set, the batch as carried is kept at `refs/l7r/batch/<id>`, ONE repair entry of kind
`fixup` is filed for the whole batch, a `fixup` line and one `owed` line are written, and the batch stays open, `awaiting its
fix-up`, its run ended. Its fix-up builder's one commit on that ref is its next attempt. One fix-up a batch; none inside a
halving; a red of another kind beside them ejects its change first where the record places every red on one change each.

Its states: `forming` -> `carrying` -> `gating <n>` -> (`halving` -> `gating <n+1>` ...) -> `pushing` -> `landed`, or `stopped`;
and, after a red `gating <n>`, `awaiting its fix-up` -> `gating <n+1>` (461 T120: `BatchState::Fixing`, from the batch's `fixup`
line until the `carry` line of the attempt that takes the fix-up's commit; an OPEN state, so nothing joins the batch and the Stop
rule holds, and the one state in which no runner need live: `make lane-wait` writes no death line and no `LANE_STALL_S` line for
it, only its own bound's, `LANE_FIXUP_STALL_S` - 3 hours, a GUESS, `dev/audits/lane-fixup.md`). `stopped` is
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
`integrate` set), so a reader takes one shape - and the EMPTY list in an entry of kind `fixup` (461 T120), which ejects nothing. `feature` is the spec directory's name. `why` is `red` (the gate placed it), `inferred` (the last left after the halving), `unplaced` (phase 2: a whole batch whose red
the gate's record cannot place, ejected as one entry), `conflict` (kind `integrate`: the lane's carry of the change stopped in conflict, 461 T25; `units` are the conflicting files, `attempt` the carry's output; the batch's other changes go on), `carry` (kind `integrate`: the change's carry stopped with no conflicting path but not on the lane's own tree, 461 T25 Decision 4; `units` the carry's own stop lines),
`push` (kind `integrate`: a green batch whose push failed twice; `tasks` every change of the set, `attempt` the push's output), `arbiter` (filed once the round arbiter's ruling on a task's second pin is recorded; `attempt` names the ruling), or
`fixup` (kind `fixup` too, 461 T120: a batch red only in what one pass fixes; `ejected` `[]`, `tasks` EVERY task of the set -
`<feature number>:<task>` each where the set is of several features, as the landing's `T=` names them, plain ids otherwise -
`feature` the filing feature's spec directory, `units` every red of the attempt, `attempt` its file; one a batch, and filed once
across a kill: `repairs::file` returns the id of an entry of the same batch and the same `ejected`). Every entry is
taken by a fresh builder the coordinator dispatches (`plan.md` D7's table). The queue reads an entry as READY until a hand-in names it in `repair_of`, then as built; the queue's
own states otherwise (`builder_queue/repairs.rs`).
AN ENTRY IS A CHANGE'S REPAIR ONLY WHERE AN `eject` LINE NAMES IT (461 T15): the runner files the entry before its `eject`
lines, and a runner killed between them resumes what the log has not ejected as a new attempt, which may land a change the entry
lists - so the queue hands out an entry only once a lane `eject` line carries its id (`log::repairs_open`), and the repair's changes
are those `eject` lines' `change`s, never the entry's `ejected` alone. THE `fixup` ENTRY IS THE ONE EXCEPTION, and no change's
repair: no `eject` line ever names it, so that reader does not offer it (and nothing briefs it as a `fix`); what offers it is 461
T155's - while its batch reads `awaiting its fix-up` and the batch's ref still holds the `fixup` line's `base` - and its answer is
no hand-in of the queue but one commit on the batch's ref. A unit of `units` is `<crate dir> <step>`, or for a Phase line
naming several crates (a `cover-build` of a family) one unit over all of them, `<dir> <dir> <dir> (+<k> more) <step>`. A file the cover step lists with lines no test reaches
is `<file> cover-run` (461 T86). A crate's red `format` line is a unit since 461 T120 (`<crate dir> format`): the plan left it out,
so a batch red in a format alone had no unit, was placed on no change and was halved.

## The log line (`l7r-lane/lane.jsonl`, one JSON line a transition)

```json
{"utc": "2026-11-28T03:01:44Z", "event": "run", "batch": "461-7", "n": 2, "set": ["a1b2c3d4e5", "f6a7b8c9d0"],
 "code": 1, "minutes": 6.8, "attempt": "<common>/l7r-lane/attempts/461-7-2.log", "red": ["rust/gate/crates/land test"]}
```

| `event` | written when | its own fields |
|---|---|---|
| `start`, `stop` | the runner starts or ends | `pid`, `why`; a `start` also `built`, the commit the runner's tool was built from, where the launcher handed its build's id (T153) |
| `stop` (of a batch) | the tripwire by task fires (461 T18) | `batch`, `why` `arbiter`, `trigger` (`ask:lane-<feature>-<task>`, the feature's key since 461 T128, `-<n>` from a third pin), `spec`, `tasks`, `held` (the changes it holds), `attempts` |
| `batch` | a batch is formed | `batch`, `changes` |
| `carry` | the batch's carries end | `code`, `conflict` (files): code 0 with files where a change's carry conflicted and it was ejected (461 T25, its `eject` line before), not 0 where a carry stopped on the lane's own tree (a `make` that could not start, or the carry's refusal of a tree holding unfinished work) and the batch stays open; a change's carry that failed otherwise is ejected `why` `carry` as a conflict is |
| `run` | a gate attempt ends | `n`, `set`, `code`, `minutes`, `attempt`, `red` (the attributed units) |
| `flaky` | a gate red only in `hooks-test` had its failed suites run again alone, and some passed (461 T125) | `n` (the red attempt), `suites` (those green alone), `logs` (their kept logs, `l7r-hooks-failed/`), `rerun` (the re-run's output, `attempts/<batch>-<n>-hooks.log`), `tree` (the content run, the lane's tree's `HEAD^{tree}`), `again`: true where every failed suite passed and the same set runs again whole as the next attempt (once on one content of the tree), false where another stayed red and the red was narrowed to it |
| `fixup` | a batch red only in what one pass fixes asks its fix-up (461 T120): nothing ejected, the batch open | `n` (the red attempt), `repair` (the `fixup` entry's id), `base` (the lane's tree's HEAD, the batch as carried: the commit the fix-up's one commit must have as its parent), `ref` (`refs/l7r/batch/<id>`, set at `base`), `units` (every red), `carried` (the set's commits, in order) |
| `fixed` | an attempt carried the fix-up's commit on top of its set, or tried to (461 T120) | `commit`, `code` (the carry's exit: 0 carried; any other and the commit is dropped for the rest of the batch, the tree put back, a resumed batch reading the drop from this line); a snapshot batch's run writes one, `code` 0, as the commit arrives on its candidate, and `code` 1 where a cut's candidate cannot take it again - every read takes the commit from the last of these first, the ref moving off it (464 T21) |
| `attribute` | a red is read | `candidates` (the changes it names), `how` (`record`, `candidates` - every unit names a change, some several: the halving runs over those, the others riding, 461 T78 - or `none`) |
| `push` | a set is pushed, or its push failed after a green gate | `set`, `code` (0, 3 merged, other); `failed: true` where the push failed (461 T19: the batch's first runs the set again on the new `origin/main`, its second files the `integrate` entry) |
| `eject` | a change leaves the batch | `change`, `repair`, `why`; at a second pin (461 T18) `repair` null, `arbiter` (the trigger it waits on) and `attempt`; the ruling's repair's line `of_batch` in place of `batch` (the batch ended at its `stop`), `why` `arbiter` |
| `landed` | the batch is done | `landed`, `ejected`, `runs`, `minutes`; `hold` where a first-pass hold left changes waiting (461 T123): `rows`, `held`, `commands`, `attempt`, `main` (`origin/main` as it ended), `at` (the runner's clock), `again` (an earlier `landed` line held the same changes on the same rows) - the step puts `held` off while `origin/main` stands at `main` and `HOLD_RECHECK_S` has not passed since `at`; its `owed` line is written once a hold, and none where a recheck held again landed and ejected nothing |
| `owed` | the coordinator is owed a line | `line` (the status `make lane-wait` prints); `stopped: true` on the runner's own line that it stopped with the batch open (461 T15), which no death line follows; `why` on a line the WAIT writes itself: `runner` (a death), `stalled` (a silence past `LANE_STALL_S`, or a batch awaiting its fix-up past `LANE_FIXUP_STALL_S`, 461 T120), `hold` with `held_since` (the hold's `utc`) for a hold gone stale over waiting work (461 T152), said once a hold |
| `again` (461 T117) | a refusal before the ticks after a green gate that the lane answers itself - the ledger row's (`review passes with no ledger row`), the batch's first: the same set run again on the tree brought to `origin/main`, carried anew (`runner/run/again.rs`); a batch already holding one, or any other refusal before the ticks, stops the runner with the batch open. Or (464 T88, `runner/run/gate_lock.rs`) a `make done` the lane's tree's gate lock refused (`GATE REFUSED`), read as no red: its live holder waited out and the same set run again, as often as it arrives (the ledger row's once-a-batch rule ignores these lines); with no live holder no line, the runner stopped with the batch open, nothing ejected; a refused gate beside a tier review writes no `again`, its `beside` line `dropped` true | `n` (the refused attempt), `why` (`ledger`, or `gate` for a waited-out gate), `pid` (`gate` only: the lock's holder), `line` (the refusal's line), `attempt` |
| `tree-held` (461 T116) | the batch step is put off because another holds the lane's tree's lock (`tree_lock.rs`) | `holder` (the lock file's text); once a holding - none where the log's last `tree-held`, `batch` or `start` line names the same holder |
| `beside` (464 T66) | a snapshot batch's gate (`make done`, nothing pushed) run while its tier review or its fix-up's check is owed, written after that `owed` line; read by the reply's step where it is of the same attempt and the candidate has not moved, else ignored | `n`, `head` (the candidate gated), `done` (its exit), `t0`, `t1`, `minutes`, `attempt` (`attempts/<batch>.beside-<n>.log`); or `n` and `dropped` true, where the check stopped the runner with the batch open |
| `gate-wait` (464 T82) | before the lane's tree is brought, a live `make done` holds its gate lock - a killed runner's, whose child ran on - and the runner waits it out | `batch`, `pid`, `tree`; once a wait |
| `taken` (464 T82) | a live runner's step takes an open batch the session held: its tier review's or fix-up check's reply recorded, or its fix-up's commit arrived; the batch reads `gating` from here | `batch`, `why` (`review`, `fixup`) |
| `spec-taken` (465 T11) | a snapshot batch's first-pass row naming no change, and only a feature's `tasks.md` or a file under its `archive/`, that `staging`'s tip fixed: the parts the row names taken from `staging` in ONE commit on the candidate, the batch's ref moved there, and the attempt run again (`runner/run/spec_taken.rs`) | `batch`, `staging` (its tip), `paths` (each taken, the feature's `archive/index.json` where a dropped part was struck), `commit` (the candidate's new head) |
| `recheck` (465 T20) | before a snapshot batch's red owes a repair or an eject, a red whose every unit is a crate's `lint`, `format` or `test` Phase unit of one step is run again over its crates on `staging`'s current tip (`make rust-recheck STEP= CRATE=`, `runner/run/snapshot/recheck.rs`): `code` 0 drops the repair and ends the batch with what landed, and no batch forms again on that frozen snapshot; any other code, the red goes on as before. Once for each `staging` tip the batch meets | `batch`, `n`, `snapshot`, `frozen`, `staging` (the tip run on), `units`, `step`, `crates`, `code` (-1 where the run could not start), `attempt` (`attempts/<batch>-<n>.log.recheck.log`) |
| `unowned` (468 T11) | a snapshot batch's first pass refused on rows naming no change of the batch but naming files - a path the candidate holds, or a feature's spec directory (`runner/run/unowned.rs`): the batch ends, nothing landed or ejected, its ONE `owed` line naming each file, its owner (the session's filing that wrote it, else the feature's spec) and the command, none where the batch before it ended on the same files; no batch forms again on `frozen` | `batch`, `n`, `frozen` (the batch line's snapshot), `rows`, `files`, `owners`, `attempt` |
| `folded` (468 T58) | a fix-up the lane ended superseded, folded into the next fix-up it asked (`runner/run/fixup/fold.rs`): its units amended into the new entry, a commit it was handed in with parked off the done refs at `refs/l7r/fixup-ended/<batch>` (the new builder's head start), and a hand-in of it made later parked the same way (the land crate's `hand_in/fixup/ended.rs`) | `repair`, `batch` (the superseded one's), `into`, `into_batch`, `units` (those added), `commit` (null where not handed in), `parked` (the done refs moved) |
| `linted` (468 T73) | the lane's lint head start for a fix-up it asked (`runner/run/fixup/head.rs`): `make lint-fix` - clippy's machine fixes, then the format - run over each red `lint` and `format` crate in the batch's own tree, a crate a call, what changed kept as one commit on the batch as carried at `refs/l7r/fixup-lint/<batch>`, which the fix-up's builder picks first (deleted at the batch's end) | `repair`, `batch`, `commit`, `base`, `crates` (those run, at most `L7R_LANE_LINT_CAP`), `failed` (a call that exited non-zero), `left` (past the cap) |
| `probe` (464 T103) | before the correctness tier ejects a change a red `test` unit is placed on, the unit's crate run again on `develop` alone (`rust-test CRATE=<dir>`): every crate red there too, the red is develop's own and the change is ejected `why` `develop` under the one open `develop` repair whose units meet its own (its `eject` line naming it), else one filed | `tier`, `id`, `develop`, `crate`, `code`, `attempt` (`attempts/check-<n>-develop.log`) |
| `direct` (461 T232; what main takes 468 T199) | the correctness tier moved `develop` (a green snapshot or a bisection's green prefix) over a hand-in of a `[blocking]` task, and main took it by a non-forced `git push origin <commit>:refs/heads/main`, the mirror refreshed: main fast-forwarded to `develop`'s new tip only where every hand-in main lacks (`origin/main..<tip>`, less those superseded, ejected or held by main by the carried rule) is blocking and main is an ancestor of the tip; otherwise main takes the blocking hand-ins alone, cherry-picked onto `origin/main` in chain order (a main moved since `staging` took it included), the rest left to the batch. A pick that does not apply pushes nothing, with a `why`, and is left to the batch, as is a main that names no commit or a refused push. None where main already holds the tip, or already holds every blocking change by a pick | `tier`, `id`, `develop`, `main`, `tasks` (`<feature> <tasks>` a blocking hand-in), `pushed`; `left` (`<feature> <tasks>` of the changes left to the batch) wherever main takes the pick, and `picked` (the pushed head of the pick) where the pick applied; `mirror`, `mirror_why`, `ticked`, `tick_why` where it pushed; `why` where it did not |
| `eject-asked` (477 T146) | `make lane-eject` asks one change of an open snapshot batch ejected on the round arbiter's ruling (`end/eject.rs`), the runner stopped; at its next run of the batch, before the gate, the runner ejects it as a placed red is ejected - reverted on `staging` and the candidate, filed as a `fix` repair `why` `arbiter` (its units the ruling's, its `attempt` the trigger) - and the rest runs | `batch`, `change` (whole), `reason`, `ruling` (the trigger), `units` |
| `promoted` (477 T198) | the correctness tier moved `develop` (a green snapshot or a bisection's green prefix) over hand-ins `origin/main` does not hold, and ticked their tasks (each one's own and those its message builds inside it, `Built here:`) on `develop`'s tip by the landing's tick, one commit carried onto `develop` under `staging` (`snapshot/promoted.rs`; the GM 2026-12-08: a box ticks when it reaches `develop`); a tick that did not go is one `owed` line `promotion-tick` | `id`, `develop` (the tip ticked on), `ticked` (`<feature> <task>`), `tick_why` where any did not go |
| `declines` (477 T314) | the batch step formed no batch while hand-ins wait - the lane's tree held, every waiting hand-in put off or cut short of a change it is built on, the runner's build behind the tree's tool, `develop` with no tip, the snapshot's quiet rule, a taking of main in flight (`runner/run/declines.rs`); a state standing 15 minutes is one `owed` line `declines`, said once a state, and `make lane` names the standing one | `why`, `at` (the runner's clock); once a state - none where the last `declines` line since the last `batch` line names the same state; `cleared` true and `at` where a standing state ends with no batch formed |
| `hold`, `release` (461 T152) | `make lane-hold` places the hold, `make lane-release` lifts it; the hold itself is the file `l7r-lane/hold.json` (one JSON object: `utc`, `reason`, `who`), these lines its history | `reason`, `who`; `held_since` (the hold's `utc`) on `release`; never a `batch` field. A runner the hold ends writes its `stop` line with `why` `make lane-hold` |

`make lane-wait` prints the `line` of every `owed` event past `l7r-lane/read-mark` (a byte offset into the log) and moves the
mark. `make task-time` keeps reading the landing's own Phase and `end` lines, which `make land` in the lane's tree still writes
to the feature's event log.

## Recovery

At start the runner reads the log's last batch: one not `landed` or `stopped` is resumed from its last finished event - its tree is
brought to `origin/main` again and its remaining changes run as a new attempt (a set already pushed is on `origin/main` and so
reads `landed`). A batch `awaiting its fix-up` (461 T120) is the exception: a start passes it by, writing nothing, while its ref holds
no commit whose parent is the `fixup` line's `base`; once one is there the resume (or a live runner's next poll) runs the batch's
changes again with that commit on top. Whether a fix-up was asked, and whether its commit was dropped, are read from the batch's
`fixup` and `fixed` lines, so a resumed batch asks no second one.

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
