## Which branch a task's box ticks on: `main` or `develop` (2026-12-08, 477 T198)

- **Weighed**: the box ticked by the develop-to-main batch's landing (`land/ticks.rs`), as it was, against ticked when the work
  reaches `develop`, from the GM's question of 2026-12-08 on finding a task ticked only once it landed on `main` (477
  `request.md`, "2026-12-08 - a task's box ticks when it reaches develop"). A search of every
  `docs/process/*/decision.md` for "tick" that day found idents on what a tick checks, none on which branch it happens on, so no
  decision was reversed.
- **Taken**: `develop`, the GM's interim ruling, pending the process review he named, for the reason why.md's
  `done_on_develop` gives; 477 T198's mechanism ticked each promoted hand-in's tasks on `develop` in a commit of the
  promotion's own (`snapshot/promoted.rs`).
- **Reopens**: the process review the GM named rules on it.

## The readers of a tick as a landing on `main` (2026-12-08, 477 T203)

- **Weighed**: leaving the readers that took a tick for a landing on `main` as they were, against rewording or recounting each
  against the tick on `develop` (477 T203's line: `builder_queue/policy/on_main.rs` listed a task on `develop` with its box
  open as owed its landing, and `measure` task_time counted a tick on `main` as a landing).
- **Taken**: each recounted: the owed list says a task on `develop` with its box open is owed its tick, and task_time lands a
  task at its earliest tick on `develop`'s first parent or `main`'s (why.md's `done_on_develop`).
- **Reopens**: a reader found dating a task's landing by `main` rather than by its tick on `develop`: any of the last 50 task
  hand-ins on `develop` that the owed list or task-time counts at `main` (1 of the last 50, the window a GUESS).

## A task its hand-in leaves open: offered again, or owed its tick once its rests close (2026-12-09, 477 T261, T298)

- **Weighed**: a task a hand-in's `Leaves open: X -> Y` line leaves open read as any open box, offered again and ticked by
  hand, against it waiting on its rest Y as a `waits=` would and owed its tick once every rest is closed (ticked or
  withdrawn), from two cases of 2026-12-09: de0f03fcbc said `Leaves open: T250 -> T254` and the pool offered 477 T250 as
  READY (477 T261's line); 33f5675903 said `Leaves open: T01 -> T270`, T270 was withdrawn as moot, and 477 T01 stayed open,
  offered by the pool and refused by `task-withdraw` and `make land` (477 T298's line).
- **Rejected**: offered again: a brief for T250 would have built T254's work twice, and T01's box had no step to close it
  once its rest was gone.
- **Taken**: the left-open line read as an implied wait (477 T261), and the task owed its tick once every rest is closed
  (477 T298, c82702e088), for the reason why.md's `done_on_develop` gives.
- **Reopens**: any of the last 50 task hand-ins on `develop` leaving a task open whose task the queue offered before its
  rests closed, or that stands open on `develop` with every rest closed and is not on the owed list (1 of the last 50, the
  window a GUESS).

## An ejected task's box: left ticked, or unticked with its work (2026-12-10, 477 T354)

- **Weighed**: the box left ticked, as it was, against unticked in the ejection's revert - by a text revert of the tick
  commit, or by its block and the archive's take-out - from 477 T354's finding: lane-382 ejected 477 T151's 034e01d555 as its
  repair, and T151 stayed ticked and `ask:t151-hold-three-occurrences` recorded done.
- **Rejected**: the box left ticked: T151's work was reverted under a ticked box, the task read done and the round arbiter's
  fix its tick settled still recorded done, so nothing offered the repair the work it reopened.
- **Rejected**: a text revert of the tick commit: `tasks.md` moves between the tick and the eject, and fe913f3c0f's hunk did not
  apply at the eject's tip 27ff9e48f4 (`eject_revert/untick.rs`).
- **Taken**: the box reopened by its block and the archive's take-out in the one revert commit, for the reason why.md's
  `eject_unticks` gives.
- **Reopens**: any ejection, of those in the span of the last 50 task hand-ins on `develop`, whose revert's tip leaves its
  task ticked (each ejection taken as a task, so a bound).

## Who writes the tick: the promotion, or the hand-in that carries the work (2026-12-13, 486 T05, T08, T15)

- **Weighed**: 477 T198's promotion tick, a commit of its own on `develop`, against the tick, its archive move and a closing
  tick's feature report written into the hand-in's one commit (486 plan D2), from the root-cause analysis of 477's follow-up
  defects and the proposal the GM approved (486 `request.md`, "The proposal the GM approved (477#5)" and "The GM's words,
  2026-12-13").
- **Rejected**: the promotion's tick: a second writer of the task's state, apart from the work; an ejection reverted the work
  and left the box ticked, and the lane's routes ticked on `main`, where a landing's tick and the merge of `main` back left a
  task's line twice: in 8d1f7e9c28 (2026-12-13), lane-448's landing archived T472 on `main`
  (`archive/tasks-done/284-T472-T472.md`), and the merge of `main` back kept its open line in `tasks/05`, so check-2565
  refused T472's second line (486 `spec.md`; 486 T07's plan section).
- **Taken**: the hand-in's tick (486 T05), a refused tick refusing the hand-in (486 plan D2, spec FR-002), for the reasons
  why.md's `tick_in_hand_in` gives; the ejection's untick widened to a tick inside the ejected commit, built first (486 T08,
  plan D11), for the reason why.md's `eject_unticks` gives.
- **Reopens**: a hand-in completing its task whose commit does not tick it, in the last 50 task hand-ins on `develop`
  (1 of the last 50, the window a GUESS).

## Where a wait reads its task's box: `staging` or `develop` (2026-12-13, 486 T04)

- **Weighed**: `waits=` read at `staging` against at `develop` (486 plan D6).
- **Rejected**: `staging`: once a hand-in ticks there, a wait would be met before the correctness tier passed the work.
- **Taken**: `develop` for the wait's read alone, landed before the hand-in's tick (486 plan D11), for the reasons why.md's
  `waits_read_develop` gives.
- **Reopens**: a wait met before its task's promotion: any of the last 50 task hand-ins on `develop` that a waiting entry was
  handed out on before `develop` held its tick, but for an entry started at `staging`'s tip that holds its done commit (1 of the
  last 50, the window a GUESS).

## The routes that ticked on `main`: filed onto `staging`, or removed (2026-12-13, 486 T06, T07)

- **Weighed**: the promotion's tick, the lane's direct route, other route and owed tick, and `make land`'s tick, each filed
  onto `staging`, against each removed (486 plan D3).
- **Rejected**: filing them onto `staging`: with the tick in the hand-in's commit, `main` holds the tick wherever it holds the
  work, and the other route and the owed tick met only hand-ins made before it, which 486 T13 ticked by `make tick`.
- **Taken**: all removed, and the first pass's tick checks under `L7R_LANE_BATCH` with them (the open-fix hold over 26 of 477's
  hand-ins, 2026-12-13, 486 T07's line), for the reason why.md's `promotion_ticks_nothing` and `landing_ticks_nothing` give.
- **Reopens**: a lane batch landing work a tick check would have refused: any of the last 50 task hand-ins on `develop` landed
  by a lane batch with its round-arbiter fix open or its plan review not CLEAR (1 of the last 50, the window a GUESS).

## A tick with no hand-in: written uncommitted, or filed onto `staging` (2026-12-13, 486 T03)

- **Weighed**: `make tick` writing `tasks.md` and the archive in the coordinator's tree, committed and filed only by a later
  `make file-staged`, against committing them and filing that commit by the filing's by-ref door (486 plan D5), from the GM's
  words of 2026-12-13 that a tick should go onto `staging` through the normal tooling that handles merges (486 `request.md`).
- **Rejected**: the uncommitted write: the tick wrote `tasks.md` and the archive in the coordinator's tree and reached
  `staging` only when the session remembered a `make file-staged`, the box written apart from where the queue reads it.
- **Taken**: filed onto `staging`, and refused in a pool tree (the plan's choice: a builder's tick is its hand-in's), for the
  reasons why.md's `tick_filed_to_staging` gives.
- **Reopens**: a `make tick` commit left off `staging`: any in the span of the last 50 task hand-ins on `develop` that
  `staging` does not hold by the next promotion.

## The ident: renamed, or kept and rewritten (2026-12-13, 486 T14)

- **Weighed**: a new name for a decision whose mechanism 486 replaced, against the ident kept (486 plan D10).
- **Rejected**: a rename: 29 files named the ident, 26 before 486's own did (`git grep -l TASK_TICK_BRANCH` at 4cd2405d15 and
  9c6411955e, 2026-12-13), and it would touch each for no reader's gain.
- **Taken**: kept, its text rewritten to say the hand-in carries the tick and the rule of 2026-12-08 stands.
- **Reopens**: none measured: the name says where a task's box ticks, which 486 left as it was.

## The reopening threshold: a count a day, or a share of the hand-ins (2026-12-15, 485 T66)

- **Weighed**: the trigger as written, a landing saying a box still open more than once a day, against a share of the last 50
  task hand-ins on `develop`, measured on the commits themselves.
- **Rejected**: the count a day: it counts nothing per task, and since 486 T13 ticked the owed boxes a landing's open box is
  one no hand-in carried, which the share counts directly.
- **Taken**: the share: reopened by any of the 50 that completes its task without ticking it, or by any tick commit of the
  promotion's or `main`'s own in their span (0 of 50 measured), or by `make tick` commits past 5 in that span (10%, a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-15T20-14-34Z/` - of the last 50 task hand-ins on `develop` (since 2026-12-15T00:33-05:00),
    46 ticked their own task, 4 left it open by their `Leaves open:` line, 0 completed it without its tick; 0 `make tick`, 0
    promotion and 0 `main` tick commits in the span.

## A task built inside another: ticked by the session, or by the hand-in that carries it (2026-12-19, 494 T79)

- **Weighed**: the hand-in reading `Built here:` lines from its message alone, the session ticking a task only the plan section
  names, against the hand-in reading the CLEAR section too (494 T79's line, from the GM's words there).
- **Rejected**: the session's step: 496 T25, built inside T31 (0f8776f15a, 2026-12-19 07:38Z), stood open until a session ticked it
  at 13:04Z, and 490 T99, built inside T93 (51c4afc42a, 11:50Z), was left too.
- **Rejected**: the builder told to add `ALSO=` as well: the section already says it and the review has ruled on it, so a second
  telling could only be forgotten or disagree.
- **Taken**: the hand-in adds each task its CLEAR section names to its message, its done refs and its ticks, as `ALSO=` does, and
  `make owed` names one left open under its ticked host, for the reasons why.md's `tick_in_hand_in` and `done_on_develop` give.
- **Reopens**: a task left open on `develop` under the ticked host whose section names it, for any of the last 50 task hand-ins on
  `develop` (1 of the last 50, the window a GUESS).

## A conversion's tick at its close-out: the session's, or its close-out task's hand-in (2026-12-22, 500 T62)

- **Weighed**: a close-out run in a tree of its own that ticks by `make tick` and files by `make file-staged`, against a close-out
  task of its own whose hand-in ticks the conversion with itself.
- **Rejected**: the tree of its own: both commands refuse a builder's pool tree, so no builder could close out, and a coordinator's
  script had to start each one outside the scheduler's count.
- **Taken**: `tick_in_hand_in` reads the conversion off the close-out's task line, so no builder can leave it
  out; a close-out run elsewhere still ticks by `make tick`, which ticks its open close-out task after it.
- **Reopens**: a conversion open on `develop` under its ticked close-out task, once.

## A task whose rest was only filed: ticked with its hand-in, or accounted for (2026-11-30, 464 T69; 2026-12-08, 477 T217)

- **Weighed**: 461 T83 and T148 were ticked by measurements that completed neither (464 T69); then 484 T05, a fix whose rest was
  filed as T32 to T39, was ticked with it (477 T217). 464 T69 had asked measurements alone, since a fix's message had no reason to carry
  the lines.
- **Taken**: `hand_in_accounts_for_tasks`, asked of a measurement, and since 477 T217 of any kind whose message says work was filed.
- **Rejected**: a warning, which would be read past (477 T217).
- **Reopens**: of the last 50 task hand-ins on `develop`, any that ticks a task whose rest stands filed and open (the window a GUESS).
