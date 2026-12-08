# UNFINISHED_CARRY_LANDS_NOTHING: nothing lands over an unfinished carry-over

## The decision

A landing or a push is refused, before anything else runs, while a cherry-pick, merge, revert or rebase is in progress in the tree, a path is unmerged or staged changes stand uncommitted, each refusal naming the command that finishes it; there is no escape. Feature 451 T292, after three landings over an unfinished carry-over (T235, T262, T270). Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| AN UNFINISHED CARRY-OVER LANDS NOTHING (feature 451 T292; 2026-11-26, T270 ticked and pushed without its code - the third landing over an unfinished carry-over, after T235 and T262): `make land`, `make land-tooling` and `scripts/sync-with-main.sh`'s push refuse, before anything else, while a cherry-pick, merge, revert or rebase is in progress in the tree (its marker in the tree's own git directory, a linked worktree's too), a path is unmerged, or staged changes stand uncommitted - each line ending in the command that finishes it (`git -C <tree> -c core.editor=true cherry-pick --continue` after the resolve and add it names; a rebase is taken back, never continued, by `git rebase --abort`, the one form of `git rebase` the history guard lets through; a pick of several commits paused between two, `sequencer/todo`, is read too). No escape: the printed command is the way through. A builder's commit reaches the clone by `make carry FROM=<worktree> [COMMIT=<sha>]`, which keeps both sides where each only added a `specs/*/tasks.md` list line or a `plan-review.json` entry, stops on any other conflict with the files and the next command, and ends verified. | `rust/gate/crates/land/src/land/unfinished.rs`, `carry.rs` (their tests); `tests/hooks/test-sync-with-main.sh` (Z3), `tests/hooks/test-land-tooling.sh` (8); `docs/process/audits/unfinished-carry-over.md` |
