# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T30 [bugfix] land::backup::try_lock (rust/gate/crates/land/src/land/backup.rs:107-108) still folds flock_within's error into none (.ok().flatten()), so since 464 T26 a flock that could not be started reads as the backup lock held in due()'s cleanup at :141; return or log the error apart
      research: rendering
- [ ] T35 [bugfix] a hand move of staging or develop (git update-ref with NO_BRANCH_OK) is refused unless the new tip descends from the ref's current tip: 2026-11-29 ~09:10Z the session's dedupe commit, made on 0e16c8857e, was swapped over staging after 464 T26's hand-in (b60c89c25c) had moved it - the compare-and-swap's old value was read after the move, so it matched - and T26 was off staging for two minutes until restored by cherry-pick (0a4e6125ff). The no-branch guard (rust/guard/src/guards/no_branch_hooks.rs) reads the update-ref's new and old and asks git merge-base --is-ancestor <current tip> <new>; refused, it names the merge or cherry-pick onto the tip. A guard file; red-first on the incident's shape
      research: rendering
- [ ] T37 [bugfix] the scheduling policy offers a task whose hand-in is already on origin/main, unticked: 2026-11-29 the session's hand merges of staging into main left 34 tasks built and open (ticked by hand in one commit), and make builder-next handed out 462 T594 (built at c6f5301017, on main since ~03:49Z) to a builder who found it done after 3 minutes. builder_queue's ranking (l7r_shared::builder_queue::policy ranked / handout) passes over a task whose last done line's commit is an ancestor of origin/main, naming it as owed its tick (make tick), and make builder-next prints that list apart. Red-first on T594's shape. A guard file
      research: rendering
- [ ] T50 [perf] a batch formed after an ended one re-reviews the changes the ended batch's tier review already passed: lane-14 (2026-11-29 ~10:55Z) bundled 26 changes, 664 KB, of which 14 were lane-13's, reviewed at ~270 KB and 0.24M subagent tokens (spec-fidelity, 10 min) with one finding fixed since. The bundle (rust/gate/crates/lane/src/review.rs write_bundle) carries a change already reviewed - a findings.jsonl 'reviewed' line naming its commit, its findings answered - as one line naming the earlier review, and the reply's form lets the reviewer pass it on that; red-first on lane-13/14's shape
      research: rendering
- [ ] T51 [bugfix] an unmerged-snapshot integrate repair (lane runner/run/snapshot/red.rs unmerged: why main, main empty, no take-main line) is briefed as a red merge (repairs.rs: 'Read first: the gate's output ' with an empty attempt) in a tree with no conflict kept, and staged.rs main_open never closes it once staging holds both its snapshot and that tip of main: r39 (batch main-09206c761c-3f8a8ac68f, filed 2026-11-29T11:57:31Z) stays open though b76f3ebcec, parents exactly 09206c761c and 3f8a8ac68f, stood on staging 76 s before it was filed, and its builder's make builder-done can only refuse 'nothing to commit'. Close such an entry when staging holds both ends (rust/guard/shared/src/builder_queue/repairs/staged.rs), and brief it as a conflict, not a red merge
      research: rendering
- [ ] T52 no-branch descent check covers git update-ref only: a NO_BRANCH_OK hand 'git branch -f staging|develop <new>' (and 'git update-ref --stdin') still moves the ref without the tip-descends check 464 T35 added (rust/guard/src/guards/no_branch_hooks/descent.rs, moved())
      research: rendering
- [ ] T53 [perf] a batch's fix-up commit, read by its fix-up check (a checked 'fixed' line, 464 T28), is bundled whole again by a later batch's tier review: T50's carry (rust/gate/crates/reviews/src/reviews/tier_review.rs earlier) counts only 'reviewed' lines - count a checked 'fixed' line with nothing left open on its commit as that commit's review (live: lane-16's fix-up 809997ce, lane-17's 2987b432)
      research: rendering
- [ ] T54 no_branch_hooks/descent.rs refuses 'cd ~/clone && ... update-ref' and '-C $HOME/...' as an unreadable repository: expand ~ and $HOME (the shell's own forms, no other variable) before judging, a test each (found by lane-21's fix-up r43, 2026-11-29). Paths: rust/guard/src/guards/no_branch_hooks/descent.rs
      research: rendering
