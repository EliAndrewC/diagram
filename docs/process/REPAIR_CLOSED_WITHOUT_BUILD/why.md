A change can be put back, or its red mended, by work that is not its repair. The repair then has nothing to bring, yet while it is open
its tasks cannot be ticked, a tree is held for it, and builder after builder is briefed on it and finds nothing to do. Closed on a
session's word alone, a change still missing would be ticked as landed.

- `change_stands`: an ejected change and its revert are both in the branch's past; the lines still standing tell a restored change from a
  reverted one.
  - Over the seven ejected changes there were, at least 88.5% of the lines stood once restored and at most 14.6% while reverted
    (the count of 2026-11-29 in `measurements.jsonl`). 0.75 is a GUESS between them.
  - A line reworded by later work counts, since the change it came from is still there. Work put back in other words after a revert is not
    credited, which errs toward refusing.
  - The lane's revert leaves the record in place (`specs/` and the review ledger), so for such files the patch is enough. A change that only
    deletes code has no line to look for. In one that also adds lines, the deletions are not measured: a revert takes both.
  - `staging` counts because a change put back there reaches main only later, and until then a builder would be briefed on it.
- `red_since_passed`: the branch held the red merge or snapshot when the repair was filed, so finding it there proves nothing; a later green
  run does.
- `main_repairs_apart`: no green run answers either. A stopped taking names main's own tip, which every later main holds, so main holding
  it shows nothing. A snapshot main lacked at the filing and holds now was merged since; one main held already shows nothing either.
- `arbiter_ruled_moot`: the same rule can stand in other code, where no patch matches. Whether it does is a reading, which the arbiter
  makes. The command tests words alone: the ruling's `why` and `what` and not the question, which names every repair it asks about, and
  `moot` as a word of its own. A `process-fault` ruling stops the work and answers nothing.
- `ruled_work_done`: the change standing there shows its unmended lines, not the work ruled. A unit of the ruling asks no more than the change put
  back where it opens `accept:`, or `continue:` with the words "no repair" or "no code change"; the phrases are read from past rulings,
  so another wording is refused until it is added. Such a repair is closed as `change_stands` says.
  - Which hand-in carried out a ruling is a reading too, so `BY=` is named and never searched for. One from before the ejection
    cannot have carried out a ruling on it.
  - A commit is taken for work the session applied to `staging` itself, on the arbiter's word, which no hand-in brings. It is searched for,
    since its own message says what it answers. The ruling it cites need not be the one the repair was filed on: a later one may route the
    work. A `process-fault` ruling, or a trigger with no ruling yet, answers nothing.
- `fixup_ends_with_batch`: the lane owes an ended batch's fix-up nothing more, while a running batch still waits on its hand-in. The
  commits are kept so that they can be carried by hand.
- `ended_fixup_tree_freed`: no builder comes back to that tree, yet it counts as one in use until someone frees it by hand. The pool frees by
  task, so with another builder's tree on some of the same tasks, freeing this one would free both. A ref that already holds a kept
  commit is never moved, so that neither work is lost.
- `lane_closes_plain_cases`: such a close is no decision, and until someone ran the command promotion waited on the repair. Left to a
  person: a change on `staging` alone, since it has not landed; a fix-up commit no branch carries, since it may be lost work; and a
  repair a builder holds, since closing it would refuse that builder's hand-in.
- `same_red_kept_once`: two runners can file the same red, and each later snapshot files it again. The two cannot be compared, since each
  names its red in its own way, so any red merge filed while one is open is read as that one's. A different red is filed anew by the
  next snapshot still red, once the first repair is answered.
