A merge of two histories of the same project brings back every file the rewrite took out. Main was once rewritten to drop the built
research pages, and a tree left on the history before it would have undone that at its next sync, with nothing to say so.

## `unrelated_tree_refused`

It stands at the two places where `scripts/sync-with-main.sh` joins a tree to main: the sync, which merges main in, and the push, which
sends the tree's commits out. A `git merge` or `git pull` run by hand is not asked; git itself refuses to merge two histories with no
commit in common.

The push asks after its own fetch of main. The edit hook's sync in the coordinator's tree fetches nothing, so it judges by the
`origin/main` the tree has; a rewrite it has not seen is met at the push or the landing.

With no HEAD or no `origin/main` there are not two histories to compare, so the tree goes on. No source says why that case passes and is
not refused.

The question is weaker than its purpose. A rewrite that starts partway through leaves every earlier commit as it was, so a tree on the
old history still shares those commits, passes, and is merged. The one rewrite main has had was of this kind: it kept 3,768 of 6,972
commits. The refusal would not have stopped a tree left behind by it. This is a fault of the code, filed for it.

## `remade_never_merged`

The tree's own unpushed commits are the only thing in it that main lacks, so they alone are carried across. The new tree is a worktree
of the main checkout because every tree of the project is one. No source says why there is no escape;
none names a case in which merging the two histories is wanted.

## `first_pass_says_it_alone`

A landing's gate takes minutes, and the push that would refuse comes after it, so the question is asked before the gate. It is asked
alone because every other answer of that pass reads what the tree changed since the commit it shares with main, and here there is none.
Under `staged` a
hand-in goes onto the staging branch and not to main, and the questions about main wait for the landing that takes it there.

The question is written twice, in the shell script and in `rust/gate/crates/land_run/src/parity.rs`, with the same words; a change to one
is made to both.
