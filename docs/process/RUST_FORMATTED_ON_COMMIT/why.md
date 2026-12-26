The hook is for the GM's ask that the formatter run on every commit with nothing to remember, and for a commit made by hand, which
no make target formats; it is not for lane time.

- **`staged_formatted`: the commit is the one step every change passes.** The edition comes from the nearest `Cargo.toml` above the
  file that holds a `[package]`; one that names no edition is 2015, cargo's default. An edition that is no literal is
  one the manifest mentions but does not give as `edition = "<n>"`, such as one inherited by `edition.workspace = true`; the hook
  leaves that crate's files as staged. Why it does not resolve such an edition is unexplained: the sources give no reason.
  A `.rs` file with no such manifest above it (a measurement's loose file, `rust/parked/`) is owned by no crate and left; the
  sources give no reason for that boundary.
  The rustfmt is the one installed in the account's `~/.cargo/bin`, and the PATH's only where there is none: neither the agents'
  shells nor the lane's processes hold that directory on their PATH. The account's home is read from its passwd entry, and
  rustfmt is run with it as `HOME`, since a caller may have set `HOME` elsewhere and the installed rustfmt finds its toolchain there.
  The rule reaches a commit only where git runs a pre-commit hook: `git commit`, its `--amend`, and the commit that ends a
  conflicted merge or pick. Git runs none for a clean `git merge`, `git cherry-pick` or `git revert`, nor for `git commit-tree`, by
  which the lane's tools make some of their commits, the hand-in of a repair to `main` or of a revert among them. That limit is
  git's, and `gate_check_kept` is what stands behind it.
- **`known_text_skipped`: rustfmt's answer for that text is already known.** `make builder-checks` keeps a hash of each text that rustfmt
  left unchanged, in `l7r-cache/formatted-texts` under the common git directory, over all that decides rustfmt's answer. A hand-in follows those
  checks, so most of its texts are there. The hook makes the hash itself, in shell, because a commit must not wait for a gate program to
  be built; a test in `rust/gate/crates/rustc` runs the hook on what the gate kept, so the two cannot part unnoticed. A text whose
  hash cannot be made is only formatted.
- **`staged_text_only`: rustfmt given a path rewrites more than that file.** It follows the file's `mod` declarations into files the
  commit does not hold, so the text goes to its standard input instead, from the file's own directory, as `make format FILE=` sends it.
  The staged text is what is read because the commit holds that and not the working file. The working file is formatted as well, so
  that it does not read as an unstaged formatting change after the commit.
- **`never_refuses`: the commits it keeps going are made by tools as well as by hand.** The lane and `make file-staged` commit with
  `git commit` too, and a file left unformatted is left to `gate_check_kept`. The price is that a skip is easily missed: the hook
  says so on standard error alone, and a hand-in prints a commit's words only where the commit fails.
- **`set_in_every_tree`: a git hook runs only where the config names it.** Git reads a relative `core.hooksPath` against each worktree's
  own top, so one line in the common config reaches a builder's tree, the session's and the lane's, and a branch that changes the hook
  runs its own version. Two places set it because a pool may stand in a container whose setup never ran. Each writes only where the
  value differs; a write that fails at a handout is left to the next handout.
- **`gate_check_kept`: a hook can be skipped, and the gate cannot.** `--no-verify` or a tree without the setting commits unformatted
  text, as the carry's copies of a commit do, and the gate is where every change meets one check. It reads whole crates, whoever
  wrote them, but for those of `rust/building_maps` and `rust/phases` while the switch `map-work` is off. Those two
  hold map code alone, and the GM asked for the mapping code's compilation, tests and static checks to be off while the process
  work runs, so every Rust check leaves them out, the format's among them (`docs/settings/switches.json`). Its price is
  19.2 s a gate run (the mean of 160 runs, measured).
