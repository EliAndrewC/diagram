# RUST_FORMATTED_ON_COMMIT: every commit's staged Rust files are formatted by a git pre-commit hook

## The decision

Every commit, in every tree of the repository, formats its staged Rust files as it is made, so no one has to remember `make format`:
a git pre-commit hook, `scripts/git-hooks/pre-commit`, runs rustfmt over each staged `.rs` file a crate under the tree owns, with
that crate's edition, and stages it again formatted. It never refuses a commit, and the lane gate's `rust format --check` stays the
check that holds the lane to formatted code.

Label `RULED`: the GM, 2026-12-16, asked that the formatter run "basically on every commit, and certainly like not in a way where
we have to remember to run it". The record of his words: `specs/477-lane-builder-followups/request.md`.

## How it is carried

- **The hook** (`scripts/git-hooks/pre-commit`, 477 T665): the staged text of each file, not the working file, goes to rustfmt on
  its standard input from the file's own directory, as `make format FILE=` does (`rust/gate/crates/rustc/src/rustc/fmtfile.rs`:
  a path given, rustfmt rewrites the file's `mod` children too); the formatted text is written back into the index, so a partly
  staged file commits its staged part formatted, and the working file is formatted too. A file no crate owns (a measurement's
  loose `.rs`, `rust/parked/`) is left; a file rustfmt cannot read, a crate whose edition is no literal or no rustfmt is said on
  standard error and the commit goes on: a hook that refused would stop the lane's commits and file-staged's replays.
- **The setting**: `core.hooksPath` is the relative `scripts/git-hooks`, which git reads against each worktree's own top, so in the
  common config it reaches every tree - a builder's, the session's, file-staged's replays, the lane's - each running the hook its
  own checkout holds. `scripts/container/setup-dev-env.sh` sets it, and so does each `make builder-tree` handout
  (`rust/gate/crates/task/src/builder_tree/hooks_path.rs`), where the common config does not already say so.
- **Its tests**: `tests/hooks/test-pre-commit.sh` (run by `make hooks-test`), `tests/hooks/test-setup-dev-env.sh`, and the
  builder-tree crate's `a_handout_sets_the_clone_s_hooks_path_and_every_pool_tree_reads_it`.

## Why, measured

Measured first (477 T658, `docs/records/measurements/2026-12-16/477-t658-format-reds/record.md`, 2026-12-09 to 2026-12-16):
formatting cost the lane nothing alone - one red of 160 gate runs carried a format unit, red for lint and coverage beside it - and
the one escape was a commit made by hand past `make builder-done`, the path no make target formats. Builders' edits came
unformatted 180 times, each mended by `make builder-checks`, and `make format` was run by hand 209 times. So the hook's case is the
GM's ask and the hand-made commits it alone covers, not lane minutes; its cost is rustfmt's milliseconds on a commit's own files.
