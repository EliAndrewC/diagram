## A tree left on the old history is refused (2026-10-01, 301 FR-019)

- **Weighed**: how to keep the built research pages out once the GM had force-pushed a history without them (301 `request.md`, tenth
  message): replacing every clone at the time, or that and a guard in the sync.
- **Taken**: both, the guard being `unrelated_tree_refused` and `remade_never_merged`, built before the rewrite so that it was live
  when the rewrite came (301 `plan.md` D4).
- **Reopens**: a rewrite of main that leaves some of its commits as they were, which the question does not see.

## The landing asks before its gate (2026-11-26, 451 T413)

- **Weighed**: the push met this refusal only after the landing's gate had run. The landing's first pass could ask it through one
  function that the shell calls too, or through a second copy.
- **Taken**: `first_pass_says_it_alone`, as a second copy in the shell's words.
- **Rejected**: one shared function, since the sync ran no Rust before it asked, and a function the shell could call would have
  been a new command of the gate (T413's plan section, `T413-D1`, in
  `specs/451-time-retro-and-efficiency/archive/plan-done/066-T369-T413.md`).
- **Reopens**: the two copies are found to say or ask different things.

## The hand-in asks it too (2026-11-27, 461 T06)

- **Weighed**: which of the first pass's questions a builder's hand-in keeps. The plan's list of what is asked there and its list of what
  is not (461 `plan.md` D4) both leave this one out.
- **Taken**: kept, under `first_pass_says_it_alone`: the hand-in turns off only what the second list names.
- **Reopens**: a hand-in is refused here for a tree its builder cannot remake.

## A hand-in onto staging no longer asks (2026-11-28, 462 T592)

- **Weighed**: whether each check of a hand-in's first pass should run only where the work could fail it, or none of them run there.
- **Taken**: none, by the GM's ruling that the task's line names; the reason is `why.md`'s, under `first_pass_says_it_alone`, which is
  asked of a hand-in only where `hand-in-base` is not `staged`.
- **Rejected**: a skip for each check by what the work touches, which was the task before the ruling restated it.
- **Reopens**: a tree unrelated to main is handed in and found only at its landing.

## The lane's own fix-up asks it (2026-12-05, 468 T209)

- **Weighed**: a builder's fix-up had asked the landing's first pass at its hand-in since 461 T155, this question at its head. The lane's
  own lint fixes asked nothing, so where they moved code outside the tooling's crates they were left as a start for a builder. The lane
  could ask that same pass of them and take them whole where it is clear. No source weighs this question by itself: it came with the pass.
- **Taken**: `first_pass_says_it_alone` for the lane's own fix-up, asked last, only where nothing simpler settles it; the reason is
  `why.md`'s, under `first_pass_says_it_alone`.
- **Rejected**: a new command or Makefile target for it, since the lane already builds on the crate that holds the pass, and one wording
  of the pass then serves both the lane and a builder's hand-in (468 T209's commit `4135195b86`, its Decisions).
- **Reopens**: the lane's fix-up and the landing's first pass are found to ask this question differently (this entry's own trigger, no
  source's).

## The way out is a worktree (2026-12-06, 476 T98)

- **Weighed**: the refusal told the session to make a new clone, which the develop branch layout has no place for.
- **Taken**: `remade_never_merged` names a fresh worktree from `origin/main`, in both copies together.
- **Reopens**: the project's trees stop being worktrees of the main checkout.

## No fetch before the question in a hook's sync (2026-12-18, 494 T45)

- **Weighed**: the fetch in the hooks' sync, which had held the GM's prompts past their time limit, against what leaned on it, this
  question among them.
- **Taken**: a hook's sync of the coordinator's tree fetches nothing, and the question is asked there of the `origin/main` at hand; the
  reason is `why.md`'s, under `unrelated_tree_refused`. How long a sync waits for GitHub is `SYNC_IN_LOCK_BOUNDED`'s.
- **Reopens**: a tree is merged by a hook's sync with a rewritten main that the push then refuses.

## A builder's fix-up no longer asks (2026-12-23, 516 T01)

- **Weighed**: the first pass at a fix-up's hand-in, which 461 T155's plan review had asked for so that a fault is met in the builder's
  tree (`specs/461-landing-lane/archive/plan-review/021-T123-T155.json`), against leaving it to the batch's next attempt, which opens
  with the same history question before its gate. The cost, as 516 T01's plan section gives it
  (`specs/516-lane-builder-followups-11/archive/plan-done/005-T01-T01.md`, "A batch's fix-up"): a fault only that pass finds is met
  there, the fix-up's commit is dropped, and a change whose red it had mended may be ejected.
- **Taken**: `first_pass_says_it_alone` is not asked of a builder's fix-up, at any `hand-in-base`, by the GM's words of 2026-12-23 that a
  hand-in only confirms what the builder has run. The lane's own fix-up still asks it; the reason is `why.md`'s,
  under `first_pass_says_it_alone`.
- **Rejected**: keeping the pass at the fix-up's hand-in, as 461 T155 had it.
- **Reopens**: a fix-up on a tree unrelated to main is handed in and found only at its batch's next attempt (this entry's own trigger, no
  source's).

## The question misses a rewrite of part of the history (2026-12-24, 526 T55)

- **Weighed**: the record of the 2026-10-01 rewrite (`docs/records/history-rewrite-301.md`) shows that a tree left on the old history
  would have shared commits with the new one. The rule could be restated as what the code can see, or kept with the miss named.
- **Taken**: `unrelated_tree_refused` keeps its question as decided, `why.md` names the miss as a fault, and 526 T70 is filed to
  mend both copies.
- **Rejected**: calling the miss a limit of the rule, since stopping such a tree is what the refusal was ordered for.
- **Reopens**: 526 T70 lands, or finds that the old commits cannot be told apart.
- **Measurements**:
  - `measurements/results/2026-12-24T20-49-52Z`: 0 of 77 trees unrelated to main; 3,768 of the 6,972 commits kept by the rewrite.

## A commit the rewrite replaced refuses too (2026-12-25, 526 T70)

- **Weighed**: how a tree on the old history is told from one on the new where they share their early commits. The record of the rewrite
  could be read for the ids it replaced, or the tree could be asked for a file the rewrite dropped.
- **Taken**: the record, by `unrelated_tree_refused`, in both copies; the reason is `why.md`'s. On 2026-12-25 neither main, `develop`,
  `staging` nor any of the project's trees held one of the 3,204 replaced commits, so no tree in use is refused.
- **Rejected**: the dropped files, since commits both histories share hold them too.
- **Reopens**: main is rewritten and its record is not on main, or is in another form.

## The record of the rewrite moves (2026-12-26, 503 T69)

- **Weighed**: the record deleted with `docs/records/`, as 503's sorting had it before 526 T70 made the refusal read it, or moved.
- **Taken**: moved to `.tooling/logs/`, both copies of the question reading it there; `unrelated_tree_refused` refuses what it did. A tree
  whose tools are older than the move finds no record on main and is asked the first question alone. On 2026-12-26 none of the 9,250
  commits that the project's trees hold and main does not was a replaced one.
- **Reopens**: a tree on the old history is found to have been let through.
