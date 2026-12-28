A task's box is the record the queue, the measures and the session read to say a task is done. A box written in a commit apart
from its work can disagree with it: a revert of the work leaves the box ticked, and a merge can keep the open line beside the
archived tick. So the box ticks inside the hand-in that carries the work, and goes wherever that commit goes.

- **`done_on_develop`: done when the work reaches `develop`, not `main`.** The GM's interim ruling of 2026-12-08 (`history.md`
  names it) reasons that work branches off `develop`, so a task whose work stands there is done. The line stops short of
  `staging` because `staging` holds work the correctness tier has not passed (`waits_read_develop`). The queue's owed list
  reads it so: a task whose hand-in `develop` holds with its box still open is owed its tick, one on `staging` alone its
  promotion. A task its hand-in leaves open (`Leaves open: T -> rest`) is not done by that hand-in: it waits on its rest as a
  `waits=` would, and is owed its tick once every rest is closed (ticked or withdrawn), as one its message completed is. A
  task still open on `develop` under the ticked task it was built inside is owed its tick too, and `make owed` names it with
  its command, unless `staging` holds it ticked: then the tick is filed and waits only on the promotion. The task-time measure
  counts a task landed at its earliest tick on `develop`'s first parent or on `main`'s, not at the later `make land` end line,
  which no longer ticks.
- **`tick_in_hand_in`: the work and its tick are one commit.** The tick is `make tick`'s own, run in the tree after the apply
  verifies and the first pass is clear, so every check a tick asks (the plan review, the closing check, an open round-arbiter
  fix, the completes lines) is asked at the hand-in; the landed check alone is left out, since `main` does not hold the work
  yet. A refused tick refuses the hand-in, the tree put back as a refused apply leaves it, so `staging` never holds work
  without its tick: answer the refusal the hand-in prints and run `make builder-done` again. A task built inside another is
  read from the plan section as well as from `ALSO=`, since under a builder's own plan review the section is where the builder
  says it and the reviewer rules on it. A section owed a CLEAR verdict and without one adds none, since nobody has ruled on its line. One
  that owes no review (a filing checklist, a small change, wording alone) adds its tasks as a CLEAR one does: no verdict will ever stand
  on it, and its own tick holds its work to what it says. And a task the message leaves open adds none,
  since its own tick waits. A box already ticked is passed over, not refused: a lost swap's carry and a resume apply a commit
  that already holds its tick, and a filing may have ticked it. A build half ticks nothing: its message leaves
  the task open, and its closing half's hand-in carries the tick. A close-out task's hand-in ticks the conversion it closes, read off the
  close-out's task line so that no
  builder can leave it out; a close-out run elsewhere ticks by `make tick`. Where the ticks close their feature, its report is written into
  the same commit (`FEATURE_CLOSES_WITH_REPORT`'s). Two hand-ins ticking one `tasks.md` meet at the carry's rules as two edits
  of one file do, the pointer line a feature's first tick writes laid on each side so they differ in their boxes alone.
- **`hand_in_accounts_for_tasks`: a tick must not close work that was only filed.** A hand-in ticks every task it carries, so a task
  whose rest was filed as another would be ticked with that rest unbuilt. The message is asked because the builder alone knows
  which it is; whether a `Completes:` is true is the tier review's to judge. A measurement is always asked, since its record often
  finds only that something must be built. Another kind is asked only where its message says "filed as" and a task id, since it
  otherwise completes its task. A fix that filed only a defect it found answers with one `Completes:` line. A task whose procedure replaces
  the plan review is left out, since its recorded close-out completes it. There is no escape: on a refusal nothing is committed, so
  file the rest with `make task-add`, add the line the refusal prints and run `make builder-done` again.
- **`tick_filed_to_staging`: a tick with no hand-in takes the hand-ins' route.** A session's own task or a research box has no
  hand-in to ride, so the tick's writes are one commit filed by the filing's own by-ref door, which merges as every filing does.
  Only the tick's own writes (`tasks.md`, `plan.md`, their parts, the archive) go in the commit; any other tracked change in the
  tree is left uncommitted and named, since it is no part of the record the tick writes. A filing that stops leaves the tick
  committed but not on `staging`, said with its stop: answer the stop, then `make file-staged COMMITTED=1` files it. The rule
  holds at `hand-in-base` `staged`, in the coordinator's tree, because only there do hand-ins go onto `staging`: at the other two
  bases the hand-ins land in the coordinator's tree or on `main`, there is no `staging` route for the tick to take, and it runs alone as
  those bases' hand-ins expect. The first pass's question and the resolve write no tracked file, so they too run alone. The
  landing's form (`--landing`, for a task `L7R_LAND_TICKS` names) ticks past the refusal on `main` and runs alone, but no
  landing calls it: `make land` ticks nothing (`landing_ticks_nothing`). No case is left for it: it is dead code, its removal
  filed. A `make tick` is refused, nothing ticked, where a
  change is staged or a merge is in progress (the filing's "unfinished work", which it would not file): finish it, then tick;
  an unstaged tracked change is left uncommitted and named, as above. It is refused too in a tree with
  `main` checked out under the tiers, naming the filing onto `staging`, since a tick reaches `main` only inside its work. In a builder's
  pool tree it is
  refused before anything is read: a builder's tick is its hand-in's, so hand in with `make builder-done`, naming a task built
  inside with `ALSO=`.
- **`promotion_ticks_nothing` and `landing_ticks_nothing`: no second writer.** With the tick in the hand-in's commit, `develop`
  and `main` hold the tick wherever they hold the work, so a tick of their own could only write the record twice. The promotion makes no
  commit of its own: it writes one
  `promoted` line, the hand-in's `id` and `develop`'s tip. A lane batch's
  first pass asks no tick check, since the batch writes no tick for them to guard and each of its tasks was asked them at its
  own hand-in. A hand landing still asks them of its open boxes and is refused by them (an open round-arbiter fix, no open
  task, the closing check): it lands what no hand-in may have carried, so no first pass of a hand-in asked them for it. A box still open
  at a landing is one handed in before the hand-in carried its
  tick; it is said once, and the session ticks it with `make tick F= T= NOTE=`.
- **`waits_read_develop`: a wait is met when the work is promoted, not when it is handed in.** A met wait means the
  correctness tier has passed the work, which its box on `develop` shows.
  Only the wait's read moves: the open boxes the queue offers stay `staging`'s, so a task handed in is not offered again. A
  `develop` the read cannot reach holds no box, so every wait stays unmet, the safe side. A wait unmet is waited out; the
  promotion meets it. A wait is also met by the waited-on task's done commit in the tree the entry's handout starts from:
  `develop` or `origin/main`, or `staging`'s tip for an entry whose line names or waits on the task,
  which `make builder-brief` starts there; the builder works on that tree, so the work it waits for is already under it.
- **`eject_unticks`: an ejected task is open again.** The revert keeps the record as the tip has it but for this: the task's own
  file goes back among the open ones, and a plan section that the tick archived back in the open plan, so the repair's re-tick
  finds its Approach there. A task ticked as a line of a list stays ticked: no list is written into an open feature. The tick
  sought is the ejected commit itself, since a hand-in carries its tick and an untick of later ticks alone would leave the box
  ticked over reverted work, or one after it, since a tick that came after its work was the mechanism before the hand-in
  carried it. A task whose tick or open file is not found is left ticked and named `ticked` on the `eject` line and the repair's
  entry, which keeps the repair open in the queue until its own hand-in: the session does nothing by hand. An untick that
  cannot write stops the whole eject, the revert included, nothing moved and the tree back at the tip, so no revert lands
  with its task half moved. The change stays on `staging` and the correctness tier's runner stops on the
  write's error, said with its path; it restarts itself 120 s on (`lane_runner/src/runner/check/revive.rs`'s `ERROR_WAIT_S`, a GUESS
  knob), runs that red
  snapshot no more, and waits for `staging` to move, the next snapshot's red ejecting the change then. Answer the write's
  error meanwhile, so that eject can write.
