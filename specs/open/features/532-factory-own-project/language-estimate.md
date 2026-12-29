# What the factory takes for granted of a project's language and build tool

For the amendment that plans the rest of stages 3 and 4 (FR-027, plan D12 and D13; F532.T13).

**Figures.** measured 2026-12-28 (`measurements/2026-12-28/language-places/scan.py` over the factory's files as F532.T11 sorted them, code of base 65973a6a3b);
numbers of tasks are GUESS, reckoned as in `stage-3-estimate.md` at 15 to 26 files a task.

**In short: T35 is not one task but about 11 to 17.** A Python project needs all but the 1 or 2 for build folders before the sample can be worked (T36, T37).

**What matters most: today a Python project's code would pass untested, and nothing would say so.** Read in the code, not seen in a run:

- The hand-in refuses untested code by the package it stands in, and knows a package by its `Cargo.toml` alone (`crates_of`,
  `rust/gate/crates/land_hand_in/src/hand_in/onto_staging.rs`). Where there is none it finds nothing owed, and the green of the checks that compile nothing is enough.
  In a tree without the factory's own `scripts/gates/builder-green.sh` it asks for no green at all (`confirmed.rs`).
- `make rust-changed`, which promotion runs for the tests, answers "no Rust crate ... nothing to test" and passes where it finds no crate (`rust/gate/crates/rustc/src/rustc/map_work.rs`).
- The list of paths that owe the full gate names code by `rust/` and `.rs` alone (`rust/gate/crates/tree/src/delta.rs`).

So a kind of file that no setting knows must be refused, never taken as nothing to test. That belongs in the first task below.

## What was counted

A place is one line of a text in the factory's Rust code that holds a word of Rust, cargo or make, tests and comments left out: 3,387 places in 897 files. `places.tsv`,
beside the script, lists each with its file and line. The tests hold 16,510 more, in 1,333 files; they change with the code they test. 36 shell scripts,
make files and workflows hold 364 more such lines outside comments (a `grep` for the same words, that day).

| group in `places.tsv` | places | files | what becomes of it |
|---|---|---|---|
| `check`: starts a check, or reads what one printed | 103 | 39 | a listed command, with one form of answer |
| `kinds`: decides by the kind of a file, or the package it is in | 159 | 52 | a setting |
| `words`: tells a builder which check to run, or refuses a command | 110 | 35 | takes the command's name from the list |
| `build`: build folders, locks and compilers' processes | 36 | 21 | a setting |
| `make itself`: starts `make`, or knows it as a command | 159 | 102 | the factory's own; 25 files start it, and need one way that asks no Makefile of the project |
| `reads make files` | 71 | 44 | the factory's own, of its own make files |
| `names a command`, such as `make tick` | 1,395 | 551 | the factory's own; stays |
| `kit`: the Rust checks themselves, and those that read Rust source | 493 | 107 | listed commands of the projects written in Rust, `karo` and the maps |
| `report`: figures of where time and memory go | 249 | 72 | stays; for another language they show less |
| `own path`: a file of the factory's own | 279 | 78 | stays; whether it is read from the right tree is T12's and T33's |
| `own`: its own version, self-tests, made-up examples | 55 | 19 | stays |
| `word alone`: a word that could not be placed by program, such as "make sure" or a message broken over two lines | 278 | 164 | nothing, or as `names a command` |

The first four groups are 147 files in all, and they are where the work is.

## What a project would say

In `.settings/project/build.toml` (plan D7). The names are a proposal.

| said there | for `karo` and the maps today | for a Python project, say |
|---|---|---|
| what marks a package, the piece that is tested by itself | `Cargo.toml` with `[package]` | `pyproject.toml`, or one package for the whole project |
| endings of code, and how a test file is known | `.rs`; `tests/`, `tests.rs`, `_tests.rs` | `.py`; `tests/`, `test_*.py` |
| the mark of a comment | `//` | `#` |
| files that every package hangs on | `rust/Cargo.toml`, `rust/Cargo.lock`, `.cargo/config.toml` | `pyproject.toml`, the lock file |
| where builds go, and what their processes are called; may be left out | `~/.cache/l7r-cargo-target/`; `cargo`, `rustc` | left out |
| listed commands: format, test, test what changed, lint, mend lint, compile check, coverage | the `l7r-gate rust` commands | `ruff format`, `pytest`, `ruff check` and so on; one that is left out is said as not run |
| commands a builder may not start by hand | `cargo`, `rustfmt` | `pytest`, `ruff` |

**One form of answer.** Promotion learns which test failed from the Rust runner's own words: `rust-checks: test FAILED on`, `test result: FAILED`, `could not compile`
(`lane_base/src/attribute/failed.rs`, `lane_tier/src/snapshot/`). Another runner's red would not be read, so the red could not be charged to the change that
caused it. A listed command therefore answers in one form: for each package the step, passed or failed, and the names of the failed tests. The Rust runner is the first to write it; a small
wrapper does it for `pytest`.

## The tasks

| | task | rests on | tasks (GUESS) | before the sample |
|---|---|---|---|---|
| 1 | `build.toml` and its reader, the form of answer, and code of an unknown kind refused, not passed | the design above | 1 | yes |
| 2 | a builder's checks and the hand-in run what is listed | `builder-checks.mk`, `last-run.sh`, `builder-green.sh`, the hook that formats a commit, `confirmed.rs` | 1 | yes |
| 3 | promotion and its repairs do too, and read the one form of answer | the 39 files of `check` | 2 to 3 | yes |
| 4 | kinds of file and packages asked of the settings | the 52 files of `kinds` | 2 to 4 | yes |
| 5 | briefs, refusals and the builders' guides name the project's own checks | the 35 files of `words`, and `docs/instructions/builder/` | 2 to 3 | yes |
| 6 | the factory's commands work in a tree with no Makefile | the 25 files that start `make`, and what a builder types | 1 to 2 | yes |
| 7 | the checks that read Rust source run for the projects that list them | those of `kit` in `rust/gate/crates/checks`; some fail where there is no Rust, such as `main_refs.rs` | 1 | yes |
| 8 | build folders and compilers' processes asked of the settings | the 21 files of `build` | 1 to 2 | no: a project that names none has none to sweep |
| | **all** | | **11 to 17** | **10 to 15** |

Task 1 comes first. Tasks 2 to 8 then touch mostly different files and can go side by side, but 3 and 5 share files with T21, T22 and T27, so they follow those.

**The choice in task 6.** The commands stay the factory's own, and `make` may stay behind them: what cannot stay is that they are looked for in the project's own Makefile. The simplest is
one command, `karo <target>`, that runs the running build's make files on the tree it is called in. The 551 files that tell someone to type `make ...` then change by a program, in the renaming before the move
(T38), or not at all if `karo` leaves `make` working in its own tree.

## What this does not settle

- The groups were sorted by file and by pattern, by one reader. Of 40 places drawn at random and read, none stood in a wrong group, but 3 of the 5 under `word alone` were
  messages that name `make`. Nobody else has checked it.
- The scan sees texts, not names of functions, nor what a text says in other words, such as `/src/`. Whoever takes a file reads all of it.
- `docs/process/` was not sorted: rules there that speak of crates are the factory's own while it is written in Rust.
- That the tests of a Python project need no share of the compile slots is taken for granted here. If its tests are heavy, task 3 grows.
