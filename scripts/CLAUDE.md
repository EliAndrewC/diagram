# scripts/ - the shell around the Rust tools

Everything runs through `make`; the targets name these files. Most commands are Rust (`rust/gate/`, `rust/guard/`): the shell here
launches them, or does what must work before they are built. Each script's header says how it works and why.

A script that says "the clone" means the coordinating session's tree, `/diagram/.worktrees/coordinator`; its `.git` is
`/diagram/.git`, which every tree under `/diagram/.worktrees/` shares (`docs/process/worktrees.md`).

| path | look here when |
|---|---|
| `sync-with-main.sh`, `take-tip.sh`, `git-askpass-token.sh` | work synced in, pushed, or the main checkout's maps redrawn; the coordinator's tree moved to a new tip with its uncommitted work kept; git's HTTPS credentials |
| `land-tooling.sh` | `make land-tooling`: named tooling files landed on main by themselves |
| `state-sync.sh` | check answers, event logs and run records kept in the private repository (`make state-push`, `make state-restore`) |
| `statusline-segment` | the lane's part of the status line |
| `hooks/` | `l7r-hook` is the command every hook entry of `.claude/settings.json` calls. It runs the copy of these scripts kept with develop's tools build (`l7r-kept.sh`), else the main checkout's `l7r-guard.sh`; the two `*-hooks.sh` are run by hand or by the gate |
| `hooks/lib/` | shell the launchers source: which build of a tool runs (`tool-source.sh`, `tool-store.sh`), the crates a command is made of (`tool-command.sh`), the refresh of the shared ones (`tool-refresh.sh`), the one build named as running (`tool-running.sh`), the wait for a build slot (`build-slot.sh`) and for a compiler token (`build-slot-pool.sh`), which build a hook suite runs (`suite-build.sh`), whether a writer still lives (`writer-alive.sh`), the guard log |
| `git-hooks/` | git's own hooks: `pre-commit` formats a commit's Rust files (`docs/process/RUST_FORMATTED_ON_COMMIT/`); `post-checkout` keeps by ref the commits a checkout of the coordinator's tree leaves that `staging` lacks (`docs/process/COMMITS_TAKE_TURNS_IN_A_TREE/`) |
| `make/` | the Makefile's targets, one file a subject; which file holds a target: its `CLAUDE.md` |
| `gates/l7r-gate.sh` | the launcher of the Rust tools: which binary runs, and when one is built |
| `gates/` | the push's gates (`*-gate.sh`) and the range they read (`work-range.sh`); what a builder's checks answered for (`builder-green.sh`), and whether its work would meet a conflict on `staging` (`meets-staging.sh`); `make static` and `make rust-compiles`; `make verify` (`review-tree.sh`, `verify_wait.sh`); a slow check's last output printed again (`last-run.sh`); `make callgrind`, the one measurement kept here: every other is `rust/gate/crates/measure/` |
| `pages/` | research pages worked in headless sessions: the launcher |
| `container/` | the container's setup, installs and version pins; the instructions given to sessions and builders are in `docs/instructions/` |

A project whose repository holds no `scripts/` starts the running build (`make running-build`) by its fixed place. Its hook settings call
`~/.cache/l7r-tools/running/scripts/hooks/l7r-hook <event>`. Its Makefile is three lines, and its own targets
stand in the files its `scripts/make/project.mk` names; every other target is the tools', which find their scripts by `TOOLS_AT`:

    TOOLS_AT := $(HOME)/.cache/l7r-tools/running
    export L7R_PROJECT_TREE := $(CURDIR)
    include $(TOOLS_AT)/Makefile

The launcher there builds the project's drawing engines in the tree that asks, from that tree's code.

Each guard's suite is `tests/hooks/test-<guard>.sh`, run by `make hooks-test`, which fails a guard that has none; the commands the
suites replay are in `tests/hooks/fixtures/`.
