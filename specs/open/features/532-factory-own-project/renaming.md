# The factory's renaming: what the program does, and what is left to a person

Written by T38 for T39's trial and for the pause of stage 4 (FR-030, FR-031). `karo` is the factory's name (`request.md`, "its name").

## The commands, in order

1. Everything that writes has stopped: the lane, the watchdog, every session and builder. A program built before the renaming writes the old folders
   again. A run of this trial left a `~/.cache/karo-build-slots`, and `LIVE=` then refused that folder's name as taken.
2. In a tree of this repository from before the renaming, the look and then the change, one folder at a time:
   `make split-rename LIVE=/diagram/.git`, then the same with `WRITE=1`; and so for `~/.cache` and `~/.claude/projects`.
   It names what it would do, and renames nothing where a new name is taken.
3. `make split-rename INTO=<a clean tree>`, then commit what it staged there. `git reset --hard` undoes it until then. It renames, updates the lock file, formats,
   and puts the files that a merge keeps by key back in order.
4. "By hand", below.
5. In the renamed tree: `scripts/container/setup-dev-env.sh`, then `make docs`, whose page is written from the renamed Makefile, and commit. Then, from a worktree of it, since
   they refuse the main one: `make rust-test`, `make static` and `make hooks-test`. What each says there: "The checks on a renamed copy", below.

## The trial, 2026-12-28

On a copy of `8d012301f3` with this change in it, both sides in one tree:

- 47,623 names renamed in 4,821 files, and 28 files renamed (`make split-rename`, the third trial).
- `LIVE=/diagram/.git`, looked at only: 74 files and folders and 415 refs. With `WRITE=1` on a scratch `.git` with the same names and refs: 74 and 414
  renamed, none left, each ref at its commit.
- `LIVE=` on `~/.cache`: 10. On `~/.claude/projects`: 99, the transcripts by the folder a session ran in.
- What is left there, by the count behind `make split-count TIES=names`: 35,267 lines of the factory's files, 31,680 of them records by their folder. Of the 3,587 others, each is a
  log or a name of the next section, told apart by the lists of `renaming.json`; none in the factory's code is unexplained.
- `make rust-test`, every crate, in the copy: it builds, and one test fails, `a_process_change_no_review_reads_is_held_until_its_rule_is_judged` of `task_tick`. It fails under the old names too, and `develop` mended it since (184b9e26da).

The first two trials found what is now mended: the state backup's repository and `~/.config/l7r` renamed, which are the GM's; test files in code folders called `history`
taken for records; the key prefix `l7r-` of the GM's notes and a pattern for their `l7r.md` changed in the project's own code; and tests that held only under the old name's length, its order or this machine's folders.

## The checks on a renamed copy, 2026-12-29 (F532.T74)

On copies of 6afcc5f348, first as T38's program renamed it, then as the program does now (48,357 names in 4,912 files). A red counts as the renaming's own where the same check is green in an
unrenamed clone of that commit.

`make static`, 21 steps. Green at the second round: 16. Files read: the tracked files whose access time a step moved, on a copy that stood still.

| step | files read, old names and new | the renamed copy |
|---|---|---|
| `check question-size` | 3,093 and 3,093 | red at first: the launcher asked for `karo_maps_checks`, a package left as `l7r_`; mended, green |
| `check md-size` | 2,244 and 2,244 | red at first: a list named `CLAUDE.karo.md`, a record that stays `CLAUDE.diagram.md`; mended, green |
| `check audit-register --delta` | 4,192 and 4,192 | red at first: three `covers:` lines named the old scripts; mended, green |
| `make-docs --check` | 2,926 and 2,926 | red at first: the page is written from the Makefile; `make docs` is in step 5; green |
| `check conflict --tracked` | 46,350 and 46,350, all there are | green; red with a conflict marker put into `scripts/hooks/karo-kept.sh` |
| `check comment-form --tree` | 5,363 and 5,363 | green |
| `check coverage-marks` | 5,375 and 5,375 | green |
| `claims coverage --rust` | 3,096 and 3,096 | green |
| `check spec-lint --delta`, `check guard-deps` | 2,243 and 2,243 | green |
| `rust format --check` | 105 crates, all there are but the two held | green |
| `guard deps --check`, four `--selftest` steps | they read no list of the tree's files here | green |
| `check file-scale` | 6,683 and 6,683 | red under the old names too, for 18 files; one more is over 1,000 lines by the formatter, `rust/gate/crates/measure_lane/src/measure/tool_builds/tests.rs`, 1,004 |
| `check tree-scans` | 16,485 and 16,485 | red under the old names too, the same findings line for line; F532.T73 mended them on develop |
| `rust dead` | - | red under the old names too, one function: F532.T85 |
| `rust lint` | - | red under the old names too, the same findings: 85 crates on both sides, none by the renaming (F532.T99, below) |
| `rust cover` | - | red: 84 crates name lines that no test reaches. In three measured under the old names (`project`, `lane_facts`, `rust/maps/tasks`) they are the same lines, 15 files each; the other 81 are not compared. Whole-tree coverage last ran on develop's code on 2026-12-22. Two tests failed: one of `land_carry`, under the old names too (F532.T85), and a 60 s wait of `os`, which passed in the first round |

The files are the same ones on both sides, name for name, not only as many.

`rust lint` compared, 2026-12-29 (F532.T99): `make lint-changed` on the renamed copy of 556e37b845 with F532.T92's change, and on the unrenamed one, each copy's `develop` set so that all 110 crates are linted.

- 1,015 findings on the renamed copy in 33 minutes, 1,013 on the other in 28; the same 85 crates red. By file, line and kind, the line followed through the formatter's changes, 1,036 distinct findings, warnings
  among them, are on both sides, none on the unrenamed side alone and two on the renamed alone, both in tests of `rust/maps/reviews`. There cargo had stopped at the library's own errors before the tests' were told:
  with `--keep-going` the unrenamed copy names both. So a difference of a few in a red crate is to be asked again so before it is called the renaming's.
- Functions over 100 lines: 49 and the same 49, each as long under both names. Of all 48,860 functions of `rust/`, counted by a script in both trees, the renaming makes 148 longer and puts none over 100.
- Not seen by either run: what a crate's later passes would say, since a red pass ends its crate's lint. That is so for the 85 red crates, on both sides alike.
- The reds are `develop`'s own: lint is asked on the way to `main` alone (`lint_at_validation`), and `main` last moved on 2026-12-21. F532.T39's trial is to expect them, and compares with an unrenamed copy.

`make hooks-test`: 47 minutes, to its end, in a linked worktree of the copy; 17 suites red, and `rust-tooling`, `pipe-race` and `guard-messages`, which read no name of the tooling. Each red suite, and what it showed when
run again alone:

- The renaming's own, mended, green under both names: `gate.17` (it expected the packages in the order of the old names) and `gate.20` (it matched a program by `l7r-` alone). Before them `gate.14` and `one-build`.
- Green alone, 107 of 107 under both names: `pair-hooks`, whose programs were still being built. Green alone in the copy: `entry-gate`, `guard-log`, `parts.3` (the trial's home lacked the user-level hook).
- As many failing cases as under the old names: `cohort-gate`, `gate.1` (in a main checkout; a linked worktree gets the cheap build, and ten more fail), `gate.3`, `gate.6`, `gate.13`, `guard-file-hooks`, `set-down-hooks`.
- `make-only-hooks` (F532.T92): 27 cases failed under both names since the copy stood in `/tmp`, where the guard takes a guard file for scratch: with `CLONE_MAIN=<the copy>` they pass.
  Three more, S2091's, failed under the new names alone: they named `/karo/.worktrees/coordinator`, which no copy has. They read the main checkout of their own repository now, 174 of 174 under both names.
- The four that F532.T74 left, run again on copies of 556e37b845 (2026-12-29, F532.T92), and what each red came from:
  - `review-gate`: 51 of 136 cases on the renamed copy, 25 under the old names. The renaming's own are the 26 others: the suite writes the engine cache's read table, whose first line `# l7r pool read table 1`
    was renamed in the suite and not in the engine's code. The 25 were develop's, since F532.T26: the suite's made-up tree listed no program that answers the port switch. Both mended, 136 of 136 under both names.
  - `cohort-gate`, seen beside it: 9 of 19 under the old names, the same want of `.settings/project/`; mended, 19 of 19 under both.
  - `karo-guard`: the trial's own `BUILD_SLOT_DIR` made the suite's made-up cargo wait for the machine's compiler places, past every short limit, so its failing cases changed with the load; and five to ten cases
    want the gate's `log` program built. With neither fault: 242 of 242 under both names.
  - `land-tooling`: it builds the gate inside the suite where the copy has none, and that took the 1,200 s. 67 of 67 on the renamed copy, in 1,591 s with that build; under the old names 67 of 67 too (F532.T74's log).
- Red under the old names too, and not the renaming's: `gate.13` (S2822), `gate.3` (a home with no embedding model), and one case of `set-down-hooks`, on parked stages, on which another tree was at work that day.

F532.T39's trial runs all three commands again. Give it:

- a copy whose programs are built first: run a suite that is red or cut for want of one once more;
- a home of its own with the user-level hooks, and in it `.cache/karo-build-slots` as a link to the machine's `~/.cache/l7r-build-slots`, so that its builds take the machine's compiler places;
- never `KARO_BUILD_SLOT_DIR`, which makes a suite's made-up cargo wait for those places too;
- for a copy in `/tmp`, `CLONE_MAIN=<the copy>`.

## What keeps an old name, and why

- Records: `specs/`, histories, audits, saved measurements, logs. Lines of a document that begin with `> `. Of an audit entry the lines that begin
  `covers: ` are renamed, since a check finds the scripts of today by them (`record fields`).
- `/host-l7r-repo`, `EliAndrewC/l7r`, `l7r.md` and the notes' keys (`l7r-notes` and the rest): the GM's.
- `~/.config/l7r`, `~/.cache/l7r-cargo-target` and `~/.cache/l7r-tools`: folders mounted from the host, by the `container-mounts` line of the root `CLAUDE.md`.
- `diagram-tooling-state`: the repository that the state backup pushes to. `l7r-claude-account` and `l7r-key-spend`: programs outside the repository.
- `l7r.diagram`, `l7r/diagram`, `skills/diagram`: old paths of the engine, looked up in commits made under them.
- The map project's packages and programs: whatever its `Cargo.toml` files name, but for those at `rust/<folder>/<package>` that the launcher runs, the five of `rust/maps/`:
  it makes their names from the tooling's and the folder.
- `l7r pool` (the first line of the engine cache's read table) and `DIAGRAM_SKIP_RENDER`: the map project's code writes and reads them, and the factory's `review-gate.sh` and its suite name them (F532.T92).
  Every quoted string with an old name was compared between the renamed tree and the one before (2026-12-29, records and saved measurements apart): 11 stay in one file
  and change in another, and only these two are read across. The nine others are a side's own paths, names and test data.
- The name of any file that stays, wherever it is written: `CLAUDE.diagram.md` is so called in the list of sizes too.
- A bare `L7R`: the game's name.

The list is `.settings/split/renaming.json`; a name found wrong in T39's trial is added there, with no build.

## By hand

In the tree, after the program:

- `an karo` becomes `a karo` (15 lines, since "an l7r" was right): `git grep -lE '\b[Aa]n karo' -- ':!specs' | xargs sed -i -E 's/\b([Aa])n karo/\1 karo/g'`.
  It changes messages and the tests that read them alike.
- Four places where "diagram" meant the drawing or the map project, not the repository, and now read wrongly: `docs/instructions/append-system-prompt.md` ("the author of a karo"),
  `docs/process/worktrees/part-2.md` and `part-3.md` ("no karo engine code"), `docs/process/container.md` ("the karo renderer").
- "The karo project" in `.claude/agents/builder.md`, `measure-reader.md` and `append-system-prompt.md`: right for the factory's repository; in the map project's copy it is to say the project's name.

- Two places know a crate of this repository by the prefix `l7r_`, and after the renaming know the tooling's alone: `same_kind` of `rust/gate/crates/land_carry/src/carry/deleted.rs`
  (a merge that moved a path into one of the map project's crates is left to a person) and `rust/guard/shared/queue/src/builder_queue/policy/held.rs` (a crate of its own is known by its
  folder and whole name, not by the short one). Neither passes anything wrong, so the map project's copy may keep both.

Outside the tree, in the pause:

- `git worktree repair` for every tree, and the paths in `builder-pool.json`, if the checkout moves from `/diagram` to `/karo`. `LIVE=` changes names and never what a file says.
- `.git/config`: `origin`. The merge drivers `plan` and `keyed` are written anew by `setup-dev-env.sh`; `merge.plan-review` is written by nothing now and is dropped.
- `l7r-agent-edits.json`, `l7r-owed.jsonl` and `l7r-lane/check-running.json` name old paths and are read by programs: empty when nothing runs, or edited. The `.jsonl` logs keep
  what they said.
- The container: `/usr/local/sbin/l7r-keep-commands` and `/etc/dpkg/dpkg.cfg.d/l7r-keep-commands` are removed, since `setup-dev-env.sh` installs the new ones beside them.
- The GM's own files, outside every repository: `~/.claude/hooks/usage_cap.py` reads `l7r-lane/segment.txt`, and `tab-title.sh` knows `l7r-gate lane wait`. Both are changed with the
  GM's word. So are the `container-mounts` line and a rename of `diagram-tooling-state`, if they want either.

T39 decides which live folders go to which repository; the program renames whatever it is pointed at.
