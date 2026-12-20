The GM asked that the formatter run on every commit, with nothing to remember. The measurement taken first found that formatting
cost the lane no minutes of its own. What it did find was one unformatted commit that reached the gate: it was made by hand, past
the hand-in, and no make target formats such a commit. So the hook is for that commit and for the GM's ask, not for lane time.

- **`staged_formatted`: the commit is the one step every change passes.** The edition comes from the nearest `Cargo.toml` above the
  file that holds a `[package]`; one that names no edition is 2015, cargo's default. A `.rs` file with no such manifest above it
  (a measurement's loose file, `rust/parked/`) is owned by no crate and left; the sources give no reason for that boundary.
  The rustfmt is the one installed in the account's `~/.cargo/bin`, and the PATH's only where there is none: neither the agents'
  shells nor the lane's processes hold that directory on their PATH. The account's home is read from its passwd entry, and
  rustfmt is run with it as `HOME`, since a caller may have set `HOME` elsewhere and the installed rustfmt finds its toolchain there.
  The rule reaches a commit only where git runs a pre-commit hook: `git commit`, its `--amend`, and the commit that ends a
  conflicted merge or pick. Git runs none for a clean `git merge`, `git cherry-pick` or `git revert`, nor for `git commit-tree`, by
  which the lane's tools make some of their commits, the hand-in of a repair to `main` or of a revert among them. That limit is
  git's, and `gate_check_kept` is what stands behind it.
- **`staged_text_only`: rustfmt given a path rewrites more than that file.** It follows the file's `mod` declarations into files the
  commit does not hold, so the text goes to its standard input instead, from the file's own directory, as `make format FILE=` sends it.
  The staged text is what is read because the commit holds that and not the working file. The working file is formatted as well, so
  that it does not read as an unstaged formatting change after the commit.
- **`never_refuses`: a hook that refused would stop the tools that commit for everyone.** The commits the lane
  and `make file-staged` make with `git commit` would end on a file rustfmt cannot read. The price is that a hook that formats nothing
  is easily missed: it says so on standard error alone, and a hand-in prints a commit's words only where the commit fails.
- **`set_in_every_tree`: a git hook runs only where the config names it.** Git reads a relative `core.hooksPath` against each worktree's
  own top, so one line in the common config reaches a builder's tree, the session's and the lane's, and a branch that changes the hook
  runs its own version. Two places set it because a pool may stand in a container whose setup never ran. Each writes only where the
  value differs; a write that fails at a handout is left to the next handout.
- **`gate_check_kept`: a hook can be skipped, and the gate cannot.** `--no-verify` or a tree without the setting commits unformatted
  text, as the carry's copies of a commit do, and the gate is where every change meets one check. It reads whole crates, whoever
  wrote them, but for those of `rust/mode_a` and `rust/phases` while the switch `map-work` is off. Its price is 19.2 s a gate run
  (the mean of 160 runs, measured).
