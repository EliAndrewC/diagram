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
- **Rejected**: one shared function, since the sync runs no Rust before it asks, and the function would have to be a new command of the
  gate.
- **Reopens**: the two copies are found to say or ask different things.

## The hand-in asks it too (2026-11-27, 461 T06)

- **Weighed**: which of the first pass's questions a builder's hand-in keeps. The plan's list of what is asked there and its list of what
  is not (461 `plan.md` D4) both leave this one out.
- **Taken**: kept, under `first_pass_says_it_alone`: the hand-in turns off only what the second list names.
- **Reopens**: a hand-in is refused here for a tree its builder cannot remake.

## A hand-in onto staging no longer asks (2026-11-28, 462 T592)

- **Weighed**: whether each check of a hand-in's first pass should run only where the work could fail it, or none of them run there.
- **Taken**: none, by the GM's ruling that the task's line names: they belong to the promotion of develop to main. So
  `first_pass_says_it_alone` is asked of a hand-in only where `hand-in-base` is not `staged`.
- **Rejected**: a skip for each check by what the work touches, which was the task before the ruling restated it.
- **Reopens**: a tree unrelated to main is handed in and found only at its landing.

## The way out is a worktree (2026-12-06, 476 T98)

- **Weighed**: the refusal told the session to make a new clone, which the develop branch layout has no place for.
- **Taken**: `remade_never_merged` names a fresh worktree from `origin/main`, in both copies together.
- **Reopens**: the project's trees stop being worktrees of the main checkout.

## No fetch before the question in a hook's sync (2026-12-18, 494 T45)

- **Weighed**: the fetch in the hooks' sync, which had held the GM's prompts past their time limit, against what leaned on it, this
  question among them.
- **Taken**: a hook's sync of the coordinator's tree fetches nothing, and `unrelated_tree_refused` is asked there of the `origin/main` at
  hand, since the push and the landing ask again after a fetch of their own. How long a sync waits for GitHub is `SYNC_IN_LOCK_BOUNDED`'s.
- **Reopens**: a tree is merged by a hook's sync with a rewritten main that the push then refuses.

## The question misses a rewrite of part of the history (2026-12-24, 526 T55)

- **Weighed**: the record of the 2026-10-01 rewrite (`docs/records/history-rewrite-301.md`) shows that a tree left on the old history
  would have shared commits with the new one. The rule could be restated as what the code can see, or kept with the miss named.
- **Taken**: `unrelated_tree_refused` keeps its question as decided, `why.md` names the miss as a fault, and 526 T70 is filed to
  mend both copies.
- **Rejected**: calling the miss a limit of the rule, since stopping such a tree is what the refusal was ordered for.
- **Reopens**: 526 T70 lands, or finds that the old commits cannot be told apart.
- **Measurements**:
  - `measurements/results/2026-12-24T20-49-52Z`: 0 of 77 trees unrelated to main; 3,768 of the 6,972 commits kept by the rewrite.
