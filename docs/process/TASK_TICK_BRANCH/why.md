A task's box is the record the queue, the measures and the session read to say a task is done, and it used to be written apart
from the work it records: by the landing on `main`, then by the promotion onto `develop` in a commit of its own. Written apart, it
went wrong twice. An ejection reverted the work and left the box ticked: lane-382 ejected 034e01d555 on 2026-12-10, its task's
box ticked by fe913f3c0f stayed ticked and the round arbiter's fix that tick settled stayed recorded done. And a landing's tick on
`main`, merged back beside the task's still-open line, conflicted with the archive and check-2565 refused it (lane-448,
2026-12-13). So the box ticks inside the hand-in that carries the work, and goes wherever that commit goes.

- **`done_on_develop`: done when the work reaches `develop`, not `main`.** The GM's interim ruling of 2026-12-08 (`history.md`
  names it) reasons that work branches off `develop`, so a task whose work stands there is done. The line stops short of `staging` because `staging` holds work the correctness tier has
  not passed (`waits_read_develop`). The queue's owed list reads it so: a task whose hand-in `develop` holds with its box still
  open is owed its tick, one on `staging` alone its promotion. The task-time measure counts a task landed at its earliest tick
  on `develop`'s first parent or on `main`'s, not at the later `make land` end line, which no longer ticks.
- **`tick_in_hand_in`: the work and its tick are one commit.** The tick is `make tick`'s own, run in the tree after the apply
  verifies and the first pass is clear, so every check a tick asks (the plan review, the closing check, an open round-arbiter
  fix, the completes lines) is asked at the hand-in; the landed check alone is left out, since `main` does not hold the work
  yet. A refused tick refuses the hand-in, the tree put back as a refused apply leaves it, so `staging` never holds work without
  its tick: answer the refusal the hand-in prints and run `make builder-done` again. A box already ticked is passed over, not
  refused: a lost swap's carry and a resume apply a commit that already holds its tick, and a filing may have ticked it. A
  build half ticks nothing, since its commit stays off `staging` and its closing half's hand-in carries the tick. Where the
  ticks close their feature, its report is written into the same commit (`FEATURE_CLOSES_WITH_REPORT`'s). Two hand-ins
  ticking one `tasks.md` meet at the carry's rules as two edits of one file do, the pointer line a feature's first tick writes
  laid on each side so they differ in their boxes alone.
- **`tick_filed_to_staging`: a tick with no hand-in takes the hand-ins' route.** A session's own task or a research box has no
  hand-in to ride. Before this rule its tick wrote `tasks.md` and the archive uncommitted in the coordinator's tree, and reached
  `staging` only when the session remembered a `make file-staged`, the box written apart from where the queue reads it. Now the
  tick's writes are one commit filed by the filing's own by-ref door, which merges as every filing does. The rule holds at
  `hand-in-base` `staged`, in the coordinator's tree; at any other base, and for the forms that write no tracked file (the
  landing's tick, the first pass's question, the resolve), the tick runs alone as before. In a builder's pool tree it is
  refused before anything is read: a builder's tick is its hand-in's, so hand in with `make builder-done`, naming a task built
  inside with `ALSO=`.
- **`promotion_ticks_nothing` and `landing_ticks_nothing`: no second writer.** With the tick in the hand-in's commit, `develop`
  and `main` hold the tick wherever they hold the work, so a tick of their own could only write the record twice. The lane's
  routes onto `main` (the direct route, and the other route and the owed tick that met only hand-ins made before the hand-in
  ticked) went for the same reason. A lane batch's first pass asks no tick check: their open-fix hold kept 26 hand-ins back on
  2026-12-13, though the batch writes no tick for them to guard. A box still open at a landing is one handed in before the hand-in carried its
  tick; it is said once, and the session ticks it with `make tick F= T= NOTE=`.
- **`waits_read_develop`: a wait is met when the work is promoted, not when it is handed in.** Once a hand-in ticks on
  `staging`, a wait read there would be met before the correctness tier passed the work, earlier than the ruling's moment.
  Only the wait's read moves: the open boxes the queue offers stay `staging`'s, so a task handed in is not offered again. A
  `develop` the read cannot reach holds no box, so every wait stays unmet, the safe side. A wait unmet is waited out; the
  promotion meets it.
- **`eject_unticks`: an ejected task is open again.** The revert keeps the record as the tip has it but for this: the box goes
  back where the tick took it, in task order, its archive part taken out (a part left empty removed), and its plan section
  back in the open plan, so the repair's re-tick finds its Approach there. It is no text revert of the tick, since `tasks.md`
  moves between the tick and the eject: fe913f3c0f's `tasks.md` hunk did not apply at the eject's tip 27ff9e48f4. The tick
  sought is the ejected commit itself or one after it, since a tick that came after its work was the mechanism before the
  hand-in carried it. A task whose tick or block is not found is left ticked and named. The same commit takes out the round
  arbiter's rows that task's tick added, which reopens its fix; that state is no rule of this ident, and no ident owns it yet.
