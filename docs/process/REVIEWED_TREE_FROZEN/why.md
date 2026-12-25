A map review's verdict is recorded against the engine it reviewed. Move that engine while the review runs and the verdict comes back
NOT-REVIEWABLE, so the whole round is run again. The push's review gate only says so afterwards; the refusal comes before the edit.

**`engine_edit_waits`.** There is no escape because the way through is always open: wait, or stop the review. What is an engine path
is asked of the gate's own list and never restated here, so the two cannot disagree. A comment-only edit waits because the list goes
by path and does not look at what an edit changes. The guard sees the edit tools alone: a file written by a shell command is not
seen, and no source explains why the line stands there. An edit also passes where the gate cannot answer the question; no source
explains that either.

**`review_unfinished`.** An agent's `meta.json` does not always carry `finished`, so the end of its transcript is read too. A review is
let go by its own end or by the session's act, never by a guess from its age. The five kinds are the pairing guard's own list
(`REVIEW_AGENTS`), read from its one copy. An agent whose `meta.json` cannot be read is not known for a review and holds nothing.
Reviews are looked for beside the session's own transcript, so another session's are not seen; no source explains that boundary.

**`stalled_stopped_first`.** Stopping it is what makes the edit safe, since a stalled review may still go on. The 300 s only decides
whether the refusal adds the `ack` command; it never lets an edit through. Waiting for the
refusal to print the command may not serve, since a review is listed as stalled only when its transcript ends on a record waiting for
a reply, and one stopped in the middle of a tool call may not end so.

**`own_tree_alone`.** A review tree is a worktree at a commit, and an edit made elsewhere cannot change it. Where the prompt names no
usable tree the guard cannot tell what the review reads, so it holds them all. Under such a review the guard
refuses an engine edit in any tree, wider than the rule's "every tree the session owns", because it does not ask who owns the tree; a
write in another's tree is `SESSION_WRITES_IN_OWN_TREE`'s to refuse in any case.

**`roll_freezes_tree`.** A roll builds the engine from its tree's sources, and the engine is rebuilt when those sources move, as
the 2026-11-05 incident showed (`history.md`): an edit made after the first build still changes the engine for the maps still to
come. The three kinds are those the guard's own comment names: the Rust gate's rolls are `make seeds`, which `make done` runs, and
`make maps`; the others are `make cohort` and the work-budget runs (`make work-budget`, the push's review of it, and any counting run
of an engine). No source
explains why the line stands at these three and not at other commands that build the engine from the tree. It stands apart from the
reviews because a roll runs in the working tree even when every review reads its own. The guard knows a roll by the program that runs
and its first words (`ROLLS`), so a roll given a new command needs its line there, or the edit passes.
