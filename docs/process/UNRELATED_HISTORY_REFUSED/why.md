A merge of two histories of the same project brings back every file the rewrite took out. Main was once rewritten to drop the built
research pages, and a tree left on the history before it would have undone that at its next sync, with nothing to say so.

## `unrelated_tree_refused`

It stands at the two places where `scripts/sync-with-main.sh` joins a tree to main: the sync, which merges main in, and the push, which
sends the tree's commits out. A `git merge` or `git pull` run by hand is not asked; git itself refuses to merge two histories with no
commit in common.

The push asks after its own fetch of main, and so does a sync run by hand, in any tree, which stops where the fetch fails. The
edit hook is the one hook that runs a sync; a prompt runs none. In the coordinator's tree, while `hand-in-base` is `staged`, its
sync fetches nothing, so it judges by the `origin/main` the tree has: that tree takes `develop` and not main, and a stalled fetch
had held prompts past their hook's 60 s limit when a prompt still ran the sync. In a tree that takes main the edit
hook's sync fetches first, for a bounded time, and where GitHub does not answer it too judges by the `origin/main` at hand; the
bound is `SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded`'s. A rewrite such a sync has not seen is met at the push or the landing.

With no HEAD or no `origin/main` there are not two histories to compare, so the tree goes on. No source says why that case passes and is
not refused.

A shared commit does not show that a tree is on the new history. A rewrite that starts partway through leaves every earlier commit as it
was, so a tree on the old history still shares those. The one rewrite main has had was of this kind: it kept 3,768 of 6,972 commits, and
a tree left behind by it would have been merged. So the tree is also asked for a commit the rewrite replaced. The record of the
rewrite gives every old commit's new id, and the two differ for the other 3,204. It is read from `origin/main` because a tree on the old
history was made before the record was.

## `remade_never_merged`

The tree's own unpushed commits are the only thing in it that main lacks, so they alone are carried across.
`origin/main` holds none of the commits its rewrite replaced, so the `--not --remotes` of the printed command does not exclude them, and the whole list cherry-picked would replay old main commits into the fresh tree. The new tree is a worktree of the main
checkout because every tree of the project is one. No source says why there is no escape; none names a case in which
merging the two histories is wanted.

## `first_pass_says_it_alone`

A landing's gate takes minutes, and the push that would refuse comes after it, so the question is asked before the gate. It is asked
alone because every other answer of that pass reads what the tree changed since the commit it shares with main. Here there is none, or it is one from before the rewrite.
Under `staged` a
hand-in goes onto the staging branch and not to main, and the questions about main wait for the landing that takes it there.

The fix-up the lane makes itself is a commit of automatic lint and format fixes on a red batch. It is part of the promotion and no
hand-in: the lane may put it on the batch as the whole fix-up, with no builder started. It does so only where the fixes answer every
red of the batch's repair, each fixed crate now lints clean, none was left unfixed, and no builder can be at work on it yet; any
other such commit is only a start for a builder, and is asked nothing. The card's two grounds then let it stand with no first pass
asked (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`). The pass is there for what an edit of the engine's code can owe, a
research claim or a declaration to the review gate. A tooling crate is outside the engine, and a change of whitespace moves no code
those checks read. No source weighs this question by itself on those two grounds; the batch's next attempt opens with the first pass
and asks it there. Where neither ground holds, the lane first asks the landing's first pass of the fixes, this question at its head;
a refusal leaves the commit as a start for a builder. The pass takes seconds of the lane's step, so it is asked only where every
other condition holds and neither ground does (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`). A fix-up a builder hands in is
not asked, because the batch's next attempt asks it before its gate.

The question is written twice, in the shell script and in `rust/gate/crates/land_run/src/parity.rs`, with the same words; a change to one
is made to both.
