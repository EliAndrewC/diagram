## Where a wait reads its task's box: `staging` or `develop` (2026-12-13, 486 T04)

- **Weighed**: `waits=` read at `staging` against at `develop` (486 plan D6).
- **Rejected**: `staging`: once a hand-in ticks there, a wait would be met before the correctness tier passed the work.
- **Taken**: `develop` for the wait's read alone, landed before the hand-in's tick (486 plan D11), for the reasons why.md's
  `waits_read_develop` gives.
- **Reopens**: a wait met before its task's promotion: any of the last 50 task hand-ins on `develop` that a waiting entry was
  handed out on before `develop` held its tick, but for an entry started at `staging`'s tip that holds its done commit (1 of the
  last 50, the window a GUESS).

## A wait met on `staging` for an entry that starts there (2026-12-07, 477 T61)

- **Weighed**: an entry whose handout starts at `staging`'s tip held till its waited-on work reaches `develop`, as every other entry
  is, against its wait met by the done commit in the tree it starts from; from finding f329 of lane-259's review.
- **Rejected**: held till `develop`: `make builder-brief` hands such an entry out on that tree, so the queue and the brief would
  answer differently (b18b86da73).
- **Taken**: the done commit in the start tree, for the reason why.md's `waits_read_develop` gives. No ruling is recorded for it: it
  rests on that finding and its repair, r309, and 486 T04 kept it beside the box.
- **Reopens**: a task handed out on such a wait whose waited-on work was then ejected: any of the last 50 task hand-ins on `develop`
  (1 of the last 50, the window a GUESS).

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
- **Taken**: filed onto `staging`, and refused in a pool tree (486 plan D5), for the reasons why.md's `tick_filed_to_staging` gives.
- **Taken**: the filing at `hand-in-base` `staged` alone, and the `--landing` form left to run alone, both as 486 T03 built them
  (97434161b1; the form, which no landing calls, is to be removed by S61); D5 names neither, and no ruling is recorded for them.
- **Taken**: the refusal on `main` kept from 464 T69 (2026-11-30, 9af5c0db39), whose line asks for it but by a landing or a
  filing and records no option against it.
- **Reopens**: a `make tick` commit left off `staging`: any in the span of the last 50 task hand-ins on `develop` that
  `staging` does not hold by the next promotion (each tick commit taken as a task, so a bound; the window a GUESS).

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
  names, against the hand-in reading the CLEAR section too (494 T79's line, from the GM's words there);
  and a host cleared by the filing checklist adding none, or answering as a CLEAR one does, as that line's part (4) asks.
- **Rejected**: the session's step: 496 T25, built inside T31 (0f8776f15a, 2026-12-19 07:38Z), stood open until a session ticked it
  at 13:04Z, and 490 T99, built inside T93 (51c4afc42a, 11:50Z), was left too.
- **Rejected**: the builder told to add `ALSO=` as well: the section already says it and the review has ruled on it, so a second
  telling could only be forgotten or disagree.
- **Taken**: the hand-in adds each task its CLEAR section names to its message, its done refs and its ticks, as `ALSO=` does, and
  `make owed` names one left open under its ticked host, for the reasons why.md's `tick_in_hand_in` and `done_on_develop` give.
- **Taken**: the checklist's host to answer as a CLEAR one does, since 495 T24, built in T25, was refused its tick for want of a
  verdict. The hand-in's reading was built without it: S58.
- **Reopens**: a task left open on `develop` under the ticked host whose section names it, for any of the last 50 task hand-ins on
  `develop` (1 of the last 50, the window a GUESS).

## A conversion's tick at its close-out: the session's, or its close-out task's hand-in (2026-12-22, 500 T62)

- **Weighed**: a close-out run by a coordinator's script in the coordinator's tree, ticking by `make tick` and filing by `make
  file-staged`, against a close-out task in a light tree of its own whose hand-in ticks the conversion with itself.
- **Rejected**: the coordinator's script: it started each close-out outside the scheduler's count, and no builder could take the work
  over as it stood, since a builder's tree refuses both commands.
- **Taken**: the close-out task's hand-in, for the reason why.md's `tick_in_hand_in` gives.
- **Reopens**: any of the last 50 landed close-out tasks whose conversion stands open on `develop` under it (1 of the last 50, the
  window a GUESS).

## A task whose rest was only filed: ticked with its hand-in, or accounted for (2026-11-30, 464 T69; 2026-12-08, 477 T217)

- **Weighed**: a hand-in's tick left to close every task it carries, against its message made to account for each; and the account
  asked of measurements alone, or of any kind whose message says work was filed. Raised by 461 T83 and T148, ticked by measurements that
  completed neither (464 T69), and by 484 T05, a fix ticked with its rest filed as T32 to T39 (477 T217).
- **Rejected**: measurements alone, as 464 T69 first built it, holding that a fix's message has no reason to carry the lines
  (9af5c0db39): 484 T05 was ticked under it. Its line named record hand-ins too; no kind of brief is one, so none is asked.
- **Rejected**: a warning, which would be read past (477 T217's commit, 1b6e54eeff; its line left the choice open).
- **Taken**: the account, asked of a measurement and, since 477 T217, of any kind whose message says work was filed, for the reason
  why.md's `hand_in_accounts_for_tasks` gives.
- **Reopens**: of the last 50 task hand-ins on `develop`, any that ticks a task whose rest stands filed and open (the window a GUESS).

## A task its procedure closes out: asked for the account, or not (2026-12-23, 500 T47)

- **Weighed**: such a task asked as any other whose message says work was filed, against left out; and left out only once its close-out is
  recorded, or whether it is or not (afcd822225).
- **Rejected**: both others; the commit names the choice and gives no reason against either.
- **Taken**: left out, its close-out recorded or not, for the reason why.md's `hand_in_accounts_for_tasks` gives.
- **Reopens**: of the last 50 landed tasks whose procedure closes them out, any ticked with its rest filed and open (1 of the last 50, the
  window a GUESS).

## A host that owes no review, read at the hand-in as a CLEAR one (2026-12-26, S152, closing S58)

- **Weighed**: what 494 T79 took and left unbuilt (S58), for the filing checklist alone, against for every section that owes no review.
- **Rejected**: the checklist alone: a small change and wording alone get no verdict either, so their hosts would be refused the same way.
- **Taken**: every such section, in `tick_in_hand_in` (S152). 494 T13, done in T12's hand-in of 2026-12-25, had been ticked by hand.
- **Reopens**: a task ticked inside such a section whose work turns out not to be there.

## A standalone task ticked by the session: refused for want of a list, or filed as any other tick (2026-12-26, S1502, closing S1759)

- **Weighed**: the session closing such a task by `make task-withdraw`, as it did for S1626, S1284 and S1285 once `make tick` had
  refused them, against the tick taking a task with no `tasks.md` behind it.
- **Rejected**: the withdrawal: it records a finished task as withdrawn and asks none of a tick's checks.
- **Taken**: `make tick` closes the task's own file and files that move alone onto `staging`, as
  `tick_filed_to_staging` says of every tick; the rule's words are unchanged.
- **Reopens**: a tick commit of a standalone task that holds a path beyond the task's own files.

## What `make builder-next` says of a box left open under a hand-in on `staging` alone (2026-12-26, S1672)

- **Weighed**: a further attempt after 477 T203, not enough because a plain bug: 486 T05 moved the tick into the hand-in and left
  this line, "its box ticked when it reaches develop", as it was. The line as it stood, against one that says what is still owed.
- **Rejected**: the line dropped, the task passed over in silence: a reader would not learn why it is not offered.
- **Taken**: the box is said to be left open and owed `make tick` once `develop` holds it, since the queue reads boxes from
  `staging`'s copy, where a task its hand-in ticked is not listed at all. It serves `promotion_ticks_nothing`,
  whose words are unchanged; the comments that said a promotion ticks were mended with it.
- **Reopens**: a tool's line or a comment found saying that a promotion ticks a box.

## A bare standalone id in `ALSO=`: the longer form taught, or the id read for what it is (2026-12-26, S1765)

- **Weighed**: telling every builder to write `standalone:S<n>` in `ALSO=`, against reading a bare `S<n>` so.
- **Rejected**: the telling: a builder forgets it, and is then refused for a missing plan section of a feature that cannot hold the
  task, as 503 T72 was with S1383 (2026-12-25). No feature has an `S` id, so the bare form is never in doubt.
- **Taken**: the reading, for a hand-in's ticks and for the lane's list of tasks owed one; the rule's words are unchanged.
- **Reopens**: a hand-in refused because the id of a task built inside it was read under the wrong feature.

## A task whose repair waits on `staging`: offered again, or passed over until `develop` holds it (2026-12-27, S1892)

- **Weighed**: a further attempt after 477 T261, not enough because a plain bug: the ranking reads a task's last hand-in, and an
  integrate repair's commit is none, so an ejected build half was offered as its closing half while its repair waited (529 T01, 529 T03,
  2026-12-26). Passing over a closing half alone, against any task so repaired.
- **Rejected**: the closing half alone: the tick of any task so repaired is refused until `develop` holds the repair.
- **Rejected**: a repair that no branch holds, or that is not built, read as a wait too: its task could wait for good.
- **Taken**: the ranking passes the task over while `staging` alone holds the repair, and says so. It serves `done_on_develop`, whose words
  are unchanged.
- **Reopens**: a builder briefed for a task whose repair stands on `staging` alone, or a task still passed over for a repair that `develop`
  holds; once.

## The account of a hand-in's tasks: asked of every message that filed something, of measurements, or of none (2026-12-28, S2276)

- **Weighed**: a further attempt after 464 T69, 477 T217 and 500 T47, not enough because other: the ask was too wide, and 500 T47 freed one kind of task. Of 68
  refusals since 2026-12-18, 53 were answered by a bare `Completes:` line, 2 by `Leaves open:` and 13 by neither (S2256).
- **Rejected**: measurements alone, as 464 T69 had it. Question 10 of their list has asked it at the hand-in since S1104 (2026-12-26), naming
  461 T83 and T148.
- **Weighed**: what 477 T217 rejected, a fix ticked with its rest filed (484 T05). It is let go, 2 of the 68: such a rest is an open task and is built, so
  a box is ticked early and no work is lost. A fix's section says what it leaves, to its reviewer; a small change has none.
- **Rejected**: nothing asked at all. A mistyped rest reads as one closed since, and its task would be owed a tick.
- **Taken**: no line demanded, and the hand-in's tick refuses a `Leaves open:` line whose rest is no open task, in `hand_in_accounts_for_tasks`.
- **Reopens**: more than 4 tasks in two weeks ticked by their hand-in with their own rest filed and open.

## 2026-12-28: a brief asked by hand for a tick is refused (S945)

- **Weighed**: a further attempt after 477 T539, not enough because nothing enforced the rule at the brief, the ranking's offer alone moved: `make builder-brief` still gave a pool
  tree to a task that only ticks others, where `make tick` is refused. Of 4,985 tasks briefed from 2026-11-27 to 2026-12-28, two read as ticks: 486 T13
  truly, before 477 T539, and 461 T241 misread.
- **Rejected**: no escape. The reading is by words (`owed ticks` anywhere in the line), so a task that mends how ticks are counted reads as one.
- **Taken**: the brief refuses it before a tree is taken and prints the `make tick`; `SIZING_OK` passes a misread line.
- **Reopens**: two `SIZING_OK` briefs of misread lines in a month: the reading is then too wide.

## A task built inside a hand-in while another tree's builder works on it: ticked and told, or refused (2026-12-28, S962)

- **Weighed**: a further attempt after S151, not enough because other: it refuses the line in a plan section at `make decide`, and
  `ALSO=` is read at the hand-in alone. 485 T94 named 485 T92 so, and T92's builder went on in b3 for 13 minutes, its
  whole task built twice.
- **Rejected**: the tick made and a notice printed: the box is then ticked under a builder at work, and nothing holds the notice to be read.
- **Rejected**: the runner ending the other builder by itself: its work may be the better or the further on, which the session judges.
- **Taken**: `held_elsewhere_refused`. The work is handed in without the other task, whose line wakes the session to settle the two.
- **Reopens**: a hand-in refused for a tree whose builder is gone, or a task built twice after its line stood in a report.
