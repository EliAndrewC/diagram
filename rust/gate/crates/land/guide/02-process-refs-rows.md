Load this file when: working on the `land` crate's `process_refs` modules (`process_refs.rs`, `process_refs/`).

# `rust/gate/crates/land/` - the `process_refs` rows

These rows of the `land` crate's table were moved out of `CLAUDE.md` by its roll-over at make quick's md-size bar (477 T423);
[`../CLAUDE.md`](../CLAUDE.md) is the index and lists this part. A path a row names bare is under the crate's `src/` unless it
says otherwise; one entry a line, as there.

| crate | look here when | builds on |
|---|---|---|
|  | `process_refs.rs` (483 T32, the GM 2026-12-12 settling 483 T09): `refreshed(tree, base, why)` - the paths `base...HEAD` changes handed to `checks`' `refresh_refs`, each `refs.json` written committed on HEAD alone; the landing never calls it since 486 T10 (plan D7: the hand-in writes them, `written`, row below), `make file-staged`'s `filing` against `staging` before its swap - the hook 477 T355's by-ref filing calls in the tree its commits are taken from |
|  | `process_refs.rs`'s `handed` (477 T395): `land --file-onto-staging`, a `develop` handout's door, checks out the commit it files in its clean held tree and calls `refreshed` there against `staging`, filing the refs' commit atop it; the clone untouched, so a clone spec-cycle commit moving an ident's references reaches `staging` with its `refs.json` current |  |
|  | `process_refs.rs`'s `from_head` (483 T35): each ident `checks`' `refresh_refs` held for the tree's uncommitted or untracked change is regenerated in a scratch tree, a clean detached checkout of HEAD under the common git directory (as `filed_aside` makes one), its `refs.json` copied back and committed with the rest, the scratch removed - so a draft in the coordinator's tree never enters what a filing or landing commits, and a held ident the commit moved is never filed stale |
|  | `process_refs.rs`'s `written` (486 T10, plan D7): at hand-in, the tree against its base (untracked files too) handed to `refresh_work`, every touched ident written from the working tree, none held, the tree being the commit, and each list those move (495 T50), and left uncommitted for the hand-in's one commit (`hand_in/generated.rs`) |
