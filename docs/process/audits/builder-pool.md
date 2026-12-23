---
kind: adopted
title: builder worktrees come from a standing warm pool
for: a builder's first closing checks run on a warm build cache, because no session can make a builder's worktree by hand or remove a pool tree or its cache
measured: 2026-11-26
measurement: the day's parallel builders - 21 of 22 code builders at two ran in a fresh worktree whose first closing checks took 14-30 minutes against about a minute warm, and the coordinating session removed each worktree and its cache after the landing; the rename test - a pool tree renamed with its cache moved rebuilt every workspace crate (tool build 0.11 s to 66.5 s, the guard's test build 0.08 s to 41.7 s, the same again moved back), so the three trees of the day were adopted under their own names
command: make builder-trees (who holds each tree, each cache's size); make rust-test CRATE=rust/gate/crates/task (builder_tree::tests); bash tests/hooks/test-builder-pool-hooks.sh; make task-time (a builder's first closing-checks minutes)
falsifier: a builder's first closing checks in a pool tree taking more than five minutes with no cold tree announced, a pool tree or cache found removed with no drop on .git/builder-pool.log, or the guard refusing a correct command (make guard-log GUARD=builder-pool)
threshold: one cold first run in a tree the pool called warm, one unlogged removal, or two refusals of correct work in a week (any reopens it)
cost: about 9 GB of build cache a pool tree (four at the cap where no count is recorded, a GUESS), which the cache's budget never evicts for the first trees of a pool up to the builder count plus tree-spare (3), a held tree or the lane's (about 63 GB at four and three outside the 100 GB budget's reach; a free tree past them is the budget's, 451 T526, 499 T96); one walk of the command on a Bash call naming worktree or rm
last-audited: 2026-11-26
cadence-days: 30
covers: rust/guard/run_state/src/guards/builder_pool_hooks.rs
covers: CAP
covers: rule of scripts/container/builder-brief.md: a builder's tree comes from make builder-tree alone, a hand git worktree add refused
covers: rust/guard/builders/src/guards/builder_confine_hooks.rs
---

451 T285 (`rust/gate/crates/task_tree/src/builder_tree.rs`, `rust/guard/shared/base/src/builder_pool.rs`,
`rust/guard/run_state/src/guards/builder_pool_hooks.rs`). The GM, 2026-11-26, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-26: builder worktrees (451 T285)".
`make builder-tree T=<task>` hands out a free tree of the clone's pool, brought to the clone's HEAD and held by the task, and
makes one more (cold, said so, its guard built) only when none is free and the pool is under its cap; `make land` frees a landed
task's tree with its cache in place; `make builder-tree-drop TREE= REASON=` is the one removal. The guard refuses the hand forms.
Weighed and not taken: renaming the three existing trees to `-b1` to `-b3` (the rename chills the cache, measured above); making a
cold tree when a free one is held by uncommitted work (the cold tree is the failure, so the handout refuses and names the paths);
exempting the landing's and the review's trees by name (a hand command could take the name - they are exempt because their
scripts' git calls are not tool calls). The cache's budget (`sweep/evict.rs`) skips a pool tree's build directory, since a free pool
tree is idle by its ranking and would be emptied first - since 451 T526 only the trees a handout can take (the first of the
registry on disk, up to the builder count plus `tree-spare`, 499 T96), a held tree and the landing lane's tree (feature 461 D1), a free tree past the count evicted like any idle tree; a tree whose holding tasks are all ticked is named at each handout with its release and left held (468 T172).

474 T24 read scripts/container/builder-brief.md whole on 2026-12-02: its rule this entry holds is the `rule of scripts/container/builder-brief.md` covers line.

**The builder's confinement to its tree (470 T06, `rust/guard/builders/src/guards/builder_confine_hooks.rs`).** A subagent whose brief holds the
`BUILDER-BRIEF` marker has its Edit, Write and Bash writes refused outside the tree the pool's registry holds for its task (its
scratch, `/tmp/l7r-check`, `/dev` and its handoff and report directories excepted), the escape `BUILDER_CONFINE_OK`, recorded. Why: a
builder's shell is reset to the session's clone between calls, so a relative write lands in the clone, uncommitted and nobody's -
2026-11-26's mistaken T270 landing. Falsifier: a refusal of a write the builder's job needed, or more than one in ten firings escaped
(`make guard-log GUARD=builder-confine`); threshold one false fire in thirty days (GUESS). Its cost is one read of the brief's first
row and of the pool's registry on a builder's tool call. Covered here by 474 T40 (2026-12-02), after it reached main with no entry by
the staged route.
