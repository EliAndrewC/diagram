# The move's first run (F532.T39), whose steps are replaced by `move-steps.md`

A first run with the names still in the factory's code. Nothing was pushed, and nothing was written in `/karo`. Base: `c3a12207e5` of `staging`.
The scripts named here are kept in `/diagram/.git/l7r-tmp-kept/builders/532-t39-run/`.

## What it showed

- **Both repositories build.** `karo` alone: every crate and test compiles. The map project: all 28 of its packages compile, with 33 of the factory's
  taken from the running build's folder.
- **Neither works alone yet.** `karo`: 253 tests red in 32 crates, no name of the tooling among the causes read. The map project: 6 red in 6 packages.
- **A hand-in with no green is NOT refused in the map project.** `rust/gate/crates/land_hand_in/src/hand_in/confirmed.rs` asks for a green only where the tree has
  `scripts/gates/builder-green.sh`, and that repository has none. Read in the code: the trial's own hand-ins were refused earlier, by the guard-file reason and the tick.
- **The price is past what the GM was told**, the second case of FR-036. See "The price".

## The steps, with their times

| step | how | took | how to go back |
|---|---|---|---|
| 1. Two clones of the repository, no remote | `git clone --no-hardlinks`, then `git remote remove origin` | 19 s and 10 s | delete them |
| 2. The other side's files leave each, one commit | `make split-count LIST=<side>`, `git rm --pathspec-from-file` | 118 s for both | `git revert` that commit |
| 3. The settings parted, a file or its rows to a side | `settings.py`; `karo`'s own `CLAUDE.md`, `.gitignore`, `.gitattributes`, `projects.toml` by hand | seconds | the same |
| 4. The recipes find the tools by `TOOLS_AT` (done, S2834: no script is run); the map project's small Makefile, its three lines in `scripts/CLAUDE.md`; `karo`'s `scripts/make/project.mk` left with its comment alone, the map project's as it stands | by hand; the trial used `makefiles.py`, 423 recipe lines | seconds | the same |
| 5. The map project's workspace | `mapscargo.py` | seconds | the same |
| 6. `karo` built | `make rust-compiles` | 63 s warm, minutes more waiting for compiler places | none needed |
| 7. `karo`'s tools built from its own `develop` and named | the refresh, then `make running-build TO=newest` | 182 s, 2 s | `make running-build TO=back` |
| 8. The factory's agents and guides linked into the map project, its hook settings | `links.py`: 40 links, 14 hook commands | seconds | `git revert` |
| 9. The map project built | `make rust-compiles` | 766 s, cold | none needed |
| 10. Both suites | `make rust-test` in a linked worktree of each | about 20 and 12 minutes | none needed |

In the pause, until the push nothing of `/diagram` has changed, so going back is deleting the clones. After the push, `/diagram` goes back to the commit before its step 2
and `karo`'s repository is emptied; no commit id changes on either side.

**Every item in one of the two.** Of 46,533 files none is lost. In both: 18 settings and root files, each parted by its content, `rust/Cargo.toml` and `Cargo.lock`, and six
held files (below). Process decisions: 201 in `karo`, 98 in the map project, 299 before. Open tasks: 730 and 128, 858 before. Nineteen task files that the count left unplaced
or among the settings now have a row in `.settings/split/by-hand.json`, so it leaves nothing unplaced.

**How the map project gets the factory's agents, guides and hooks.** Its `.claude/agents/` and `docs/instructions/` hold links to the running build's `source/` folder, and its hook
settings call the running build's `l7r-hook`. A session started in the map project's copy listed the agents of both sides, ran as `builder-step-check` through its link and read
the builders' guide through another, its hooks off. By hand, the hook of each folder refused `git push --force` there. A whole builder's start by the lane was not tried.

**The order.** The GM said yes on 2026-12-29 (Q15, `request.md`) to the move BEFORE the names are taken out. So of T53 only its red tests alone and the hand-in with no green come
before the move, in a task of their own that the session files ("T53's part" below); the rest of T48 to T53, and T30, follow it.

## To be done before the move: it fails for want of a map file, a setting or a program

The minutes are GUESSES, from what the trial's own mends took.

| what fails | mend | minutes | where |
|---|---|---|---|
| a kept build held no Rust source, agents or guides | `make running-build TO=` keeps them beside the build it names | - | done, this task |
| `l7r_os` compiled in a table of the `record` crate | the table stands in `l7r_os` | - | done, this task |
| a kept build held one script of `scripts/gates/` | it holds them all | - | done, this task |
| nothing builds the map project's own programs (`rust/maps/*`): the refresh reads `karo`'s tree alone, so `make switches` and `make canon` are refused there | the refresh builds a project's listed programs from that project's `develop` | - | done, S2833 |
| the lists of `.settings/project/` name a launcher that is not there | a line starts the running build's launcher | - | done, S2833 |
| 5 tests of the map project (`bundles`, `commands`, `landing`, `lane`, `measures`) hold each line of the lists as it stands, and the trial had put the running build's launcher into the lines | the lines stay as they are, once the row above is done | - | S2833 |
| 1 test of the map project's `pool` crate reads an engine's sources by the tree's own `scripts/hooks/lib/tool-command.sh`, and got none | it asks the running build's | 20 | S2836 |
| 423 recipe lines call the tree's own launcher, and `builder-done` the coordinator's tree's; the Makefile includes four files of the maps' | `TOOLS_AT`; a project's own targets are named by its `scripts/make/project.mk` | - | done, S2834 |
| a hand-in with no green passes | the running build's own script is asked | 30 | T53's part |
| 149 tests of `task_add` and 7 of `plan` read `docs/process/question-lists/maps.md` or `research.md` | a list whose page is not there is no list | 30 | T53's part |
| about 90 other tests read the maps' names, paths, agents, knobs or targets | each made with its own made-up project | 120 | T53's part |
| `task_tree`: 9 tests of the old layout's move | not looked into | ? | T53's part |

## After the move: it fails for a name alone

None was found. In this container `/diagram` stands at its path and `karo`'s code runs under the names `l7r` and `diagram`, its caches in `~/.cache/l7r-*`. The renaming itself
(`renaming.md`) was not run again here.

Six files of the maps' stood in the factory's crates and went into both copies, which built with them. S2824, closed since, took `page_queue.rs` and `file_staged/pages.rs` out;
`record/effect.rs` and `record/testkit.rs` go with T30, and hold up nothing.

## Not tried

S2835 runs the steps once more before T40, with what is listed here but the maps' own tests.

- `make static` and `make hooks-test` in either copy; coverage and lint.
- The tests of `rust/building_maps` and `rust/phases`: the switch `map-work` is off, so they were compiled alone.
- A record search and a page fetch from the map project: refused, for want of its programs (S2833).
- A builder started by the lane, a landing, or a session with `/karo` as its folder.

## A session in /karo

It stays in `/diagram` for now. Missing there: `karo`'s own `CLAUDE.md` (written in the trial, with the container's lines), the programs of S2833, and the state that stands in
`/diagram/.git` (`l7r-lane/`, `l7r-events/`, `builder-pool.json`, `l7r-reports/`, `l7r-handoffs/`), which no step moves yet. That is a step to write: which of it goes, copied while nothing runs.
`.claude/settings.json` works there as it is.

**The disk.** One run in the copy wrote 218 MB under its root beside code and `.git`: a work tree of 210 MB and its logs. Caches and compiled files stood outside it. On 2026-12-29 at 7:56 AM ET
`df` showed `/karo` on the same 296 GB image as `/diagram`, 122 GB free, not on the laptop's own drive.

## The price

Summed from `l7r-events/usage/usage.jsonl`, tokens weighted 1, 1.25, 0.1 and 5 (new, cache written, cache read, output), at 2026-12-29T13:26Z. The weights are ours, so the shares are estimates.

- Since the GM was told 3 to 5% of a week for what was left (2026-12-28, about 8 PM ET), the week went from 50% to 64%, and feature 532 was three quarters of the tokens: **about 10 points**.
- The feature's whole share of this week: about 12 of its 64 points.
- Left before the move, in the table above: some 6 to 7 hours of builders' work, and S2835's run. T48 to T53 now come after it.
