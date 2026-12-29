# The move: its steps, tried on scratch copies (F532.T39 and S2835, 2026-12-29)

This page is the one to work the move from (F532.T40). The first run's record, whose steps it replaces, is `move-steps-first-run.md`.

## The second run (S2835): the steps, in order

Base: `44e8dee555` of `staging`. The copies stood at `/karo` and `/diagram` in a mount namespace, with a home of their own. The scripts are in
`R=/diagram/.git/l7r-handoffs/standalone-S2835-run/`. Set too `O=/ext/builds/scratch/move-old` (a tree of the old names), `M=/ext/builds/scratch/move-maps` and
`L=/ext/builds/scratch/move-lists`; neither `M` nor `L` stands yet. Times are of a busy machine, 2026-12-29. **Until step 11 nothing leaves this machine, and until step 12 `/diagram`'s files and refs are as they were.**

| step | command | it worked when | took | how to go back |
|---|---|---|---|---|
| 1. All that writes stops | hand in or stop each builder; `make lane` until nothing waits for promotion; `make watchdog-stop REASON=`; `make lane-stop`; `flock ~/.cache/l7r-tools/lock true`; then `git -C /diagram worktree add --detach $O develop` | `git rev-parse develop staging` names one commit; `pgrep -af 'l7r-gate lane'` prints none | not timed | `make lane-start`, `make watchdog` |
| 2 to 6. The two copies, renamed and parted | `bash $R/copies.sh $O /karo $M $L` | it ends with `0 lost` and `== 5, 6 parted` | 10 to 27 s, 68 to 147 s, 4 to 13 s and 8 s, 100 s | empty `/karo`; delete `$M`, `$L` |
| 7. The tools' state | the seven commands under "Step 7" | `git -C /karo for-each-ref refs/l7r` prints none; `layout coordinator` there answers `/karo/.worktrees/coordinator` | 40 s, 16 s, the rest seconds | empty `/karo`: the old `.git` was only read |
| 8. `karo` compiled | `make -C /karo/.worktrees/coordinator rust-compiles CRATE="rust/gate rust/guard"` | exit 0 | 4 min 34 s, no compiler cache | none needed |
| 9. `karo`'s tools built and named | `readlink ~/.cache/l7r-tools/good`, written down; `MOVE=1 bash $R/tools.sh`; in `karo`'s coordinator tree `make running-build TO=newest` | `make running-build` names `karo`'s commit | 480 s, 2 s | `ln -sfn <the old folder> ~/.cache/l7r-tools/good`, `rm ~/.cache/l7r-tools/running`, and `/diagram/.worktrees/coordinator` written into `~/.cache/l7r-tools/on` |
| 10. `karo` tried, nothing pushed | in its coordinator tree: `make docs` and its page committed; `make open-tasks`, `make builder-trees`; then `make builder-tree T=<a task>` and in that tree `make builder-checks` | the tasks are counted (744 in the trial), the checks exit 0 | under 2 min; the first call over 60 s | as step 9 |
| 11. `karo` pushed | "Step 11", below | `git -C /karo rev-parse origin/main` names a commit | 108 s to a folder on this machine; GitHub not tried | the repository on GitHub is emptied again; it was empty on 2026-12-29 (`git ls-remote`) |
| 12. `/diagram` takes its side | `NO_BRANCH_OK="the move, F532.T40" bash $R/maps-take.sh /diagram $M`; then its other trees by `make builder-tree`, as they are next used | a new session there is refused `git push --force`; and, once `~/.cache/l7r-tools/projects/diagram/karo-maps-guards` stands, no call of a session started after that says "The project's guards did not" (it is said once a session, so an older one proves nothing) | 50 s; the project's own programs over 8 min more, not seen to their end | the command that `maps-take.sh` prints, then step 9's |
| 13. The first session in `/karo` | Host starts it; "The first minutes in `/karo`", below | its five lines | not tried | `claude-diagram`, after steps 12 and 9 are gone back on |
| 14. Work starts | in `karo`'s coordinator tree `make lane-start`, then `make watchdog` | `make lane` shows a check `moved` | 12 s for a small change | `make lane-stop TIER=check` |

**The guards are off in `/diagram` from step 9 to step 12.** Its old hooks find no program of their names, and each says "this call went through unguarded". Asked in the trial, a
force push went through the hook (it was asked as text, not run). They start a build of the old guard, which had not ended after some 6 minutes. So the session runs the table's commands alone in that time, and starts no
builder. After step 12 the factory's guards answer again in `/diagram`, from the running build. The map project's own do not until its programs are built, which its first call starts: until then each call says that they could not be started.

**Step 7**, in this order. `bash $R/state.sh /diagram/.git /karo/.git`; in `$O`, `make split-rename LIVE=/karo/.git WRITE=1`; `bash $R/paths.sh /karo/.git`; `bash $R/pool.sh /karo`;
`bash $R/caches.sh`; `cd /karo && scripts/container/setup-dev-env.sh --git-config`; and by hand, mode 600, the file `github-credentials`.

**Step 11.** `git -C /karo remote add origin https://github.com/EliAndrewC/karo`, then the push and `git -C /karo fetch origin`. Which commit becomes `main` there is for the session to say, since nothing was validated after 2026-12-21:
the old `origin/main` keeps `main` as "validated", and is what step 14 needs; the move's own commit shows the new repository as it is, and says more than was checked. The rest of the history goes up either way by `develop`'s backup.

**Step 5's hand work**: `lists.sh` prints the files that `make split-count` places nowhere. They go to `karo`, but for those whose old names stand in `$L/unplaced-maps.txt`, written before. In the trial seven, one of
them the map project's (S2836). To see them first: `make split-count LIST=unplaced`.

- **Why the renaming comes first**: the map project's packages name the factory's, so both copies need the new names. 49,871 names in 5,032 files. The map project's own `diagram` is left alone: its 707 changed files came out the same,
  byte for byte, with that word left out of the renaming.
- **No file is lost**: 46,686 tracked files, each in one copy or in both. In both: links, settings, two held files, and four of the container's setup (below).
- `karo` keeps every file of `.settings/project/`: `names.toml` emptied, `projects.toml` written anew, the others with their comments and no rows. With a file gone, the hook says "guards.toml is missing" at every call.

## What would have stopped the move, and is now in the steps

- **The registry of trees has to name the coordinator** (`pool.sh`). Without `builder-pool.json` every tool takes the repository for the old clone: the coordinator's tree is then `/karo` itself, and a builder's tree is
  to be made at `/karo-b1`, which is refused.
- **264 rows of a list made every hand-in impossible.** `md-size-baseline.jsonl` names files that went with the maps, so `make builder-checks` was red for any change, and with no green no hand-in is taken. `records.py`
  drops them: 263 of 559, the 264th being a mistake of the first run, mended.
- **Promotion's runner stops where `origin/main` is missing**: "could not take main: origin/main names no commit". So step 11 comes before 14.
- **The container's setup asks for four files of the maps' side** (the pins and installers of Chromium and the ONNX Runtime), at every session's start. Both repositories keep them (S2909).
- **git cleans up by itself behind the renaming's commit**, and the second clone then misses an object. `refs.sh` puts that off.
- **The refresh asks cargo for the old names**, since the last good build's scripts run it: `tools.sh` takes the link `good` away first. It writes `karo`'s tree into `on` too, which the map project needs before its first call (S2833).
- **Three lines of `rust/gate/Cargo.toml`** name map crates, for its tests alone: `karocargo.py` drops them.
- **`rsync -a` ends with 23 in this container**, which refuses it to set a mode; `state.sh` uses `-rlt`.
- **The machine's caches** are looked for under the new names (`~/.cache/karo-sccache` and the rest). `caches.sh` makes links, so the old tools find theirs too. With them the setup's own check finds Chromium, the ONNX Runtime and the compiler cache.
- For a trial alone: a refresh from a new place empties `/ext/builds/l7r-tools/target`, and a runner sweeps `/tmp`. `ns.sh` hides the first, `ns-landing.sh` both.

## The state in `/diagram/.git`: which goes to `/karo`

**All of it goes but what `state-left.txt` names.** The choice is a list of what stays, since a program that finds a file missing takes that for "none owed" or "never set" and says nothing. What stays:

- git's own files, locks and pids, and folders that stand only while a program runs;
- `l7r-tmp-kept/` (31 GB) and `l7r-handoffs/kept/` (5.9 GB), scratch that is read by hand, where it stands;
- `builder-pool.json` and `task-marks/`: they speak of trees of `/diagram`, and `karo`'s trees are made new; `pool.sh` begins its registry;
- the map project's own: `record-checks/`, `quote-verbatim/`, the claims' and page sessions' files, `glyph-clock.json`;
- `github-credentials`: put there by hand, mode 600, never by a script.

What went is about 2.8 GB. No clone brings the refs under `refs/l7r/` or the task branches, where builders' unfinished work is kept (S2839's is one), so `state.sh` fetches them: 418 were renamed.
`/diagram` keeps its whole state, so going back needs none of `karo`'s. `paths.sh` then turns the old paths into `/karo` in the files that programs read; the logs keep what they said.
Copied while the live tools ran, so in the trial a log may lack its last lines; in the pause none can.

`scripts/state-sync.sh` names `EliAndrewC/karo` after the renaming, so `karo`'s state is backed up again once its `origin` is set; the map project's is not (S2867).

## What was seen to work

- **In `karo`**: a tree taken from the pool; a hand-in refused with no green, taken with one; and `karo`'s own runner, which carried it from `staging` to `develop` (`check-4882` cut, `check-4883` moved, 12 s).
- **In the map project**: its 28 packages compile with 33 of the factory's from the running build (exit 0, 80 s). A hand-in with no green is refused: "no green make builder-checks stands for exactly what this tree holds".
- **The factory's guards**: in both copies' coordinator trees and main checkouts `git push --force` and `git checkout -b` are refused and `ls` is let through. The map project's own guards were not seen to work: "Not tried".

## The checks, and what each red means

"Old names" is the same check on unrenamed, unparted code. **None of these holds the move.** `karo`'s later work meets one only where the last column says.

| check in `karo` | red | under the old names | does work in `karo` meet it? |
|---|---|---|---|
| `make rust-test`, 432 s | 6 tests of `lane_flow` alone | the same 6 of 248: "worked with no price told" | only a change to `lane_flow`; the red is `develop`'s |
| `make static`, 1,094 s: `file-scale`, `rust dead`, `rust lint` (75 crates), `rust cover` (73) | red | red: `renaming.md` counts 85 crates and 84 | no: asked on the way to `main` alone |
| `md-size --all` | 263 rows | not red for these | yes, every hand-in; mended by `records.py`, then exit 0 |
| `make-docs --check` | the page is out of date | green | `make docs`, step 10 |
| `tree-scans` (9 of 19), `claims coverage`, `question-size`, `guard deps --check` | they name what went to the map project | not seen there: of the 10 scans run on the old code one was red, `citation-inventory` | no: asked on the way to `main` alone; S2908 |
| `make hooks-test`, still running at 18:19Z: 24 suites so far | most say "the project lists no command `switches`", `record` or `claims`, or miss a file of the maps' | `gate.1`, `gate.3`, `gate.13` and `guard-file-hooks` are red there too (`renaming.md`); the others are not compared one by one | only a change to that hook's own sources; S2908 |

`make hooks-test` was still running when this was written, and it ran on a copy that had no registry of trees until 17:50Z, and lacked the rows and files above. So some of its reds may be the trial's own. It opens with `SUITE ON NO ROSTER: test-project-tools.sh`, a suite it never runs: the roster is a line of the recipe, not of the move (S2908).

## The first minutes in `/karo`

No session was tried there: it needs the account's sign-in, which was not brought into the trial. So Host starts the first at the move, with `claude-diagram` standing as the way back. Asked of it, in this order:

1. The start says nothing of `PROVISIONING FAILED`. It may take minutes: the container's setup runs once for the renamed tools.
2. A hook fires: `make guard-log` shows this session's calls.
3. A guard refuses: `git checkout -b try` is answered `BLOCKED (no-branch)`.
4. `make open-tasks` counts the tasks.
5. A subagent starts, one of `karo`'s own kinds (`measure-reader`, asked for `git log -1`), and answers.

Where one fails and is not mended at once: end that session, go back on step 12 by the command it printed, then on step 9, and start `claude-diagram`. What was pushed may stand.

## Not tried

- **The map project's own guards** (`rust/maps/guards`). Their program was never built: the build of the project's six programs was cut short in the trial after four (`embed`, `browser`, `bundles`, `checks`; some 8 minutes), with `commands` and `guards` to come.
  Each call in that copy said "no karo-maps-guards is kept". No fault was seen, and none is ruled out; step 12 asks for it. `karo`'s own work does not need them.
- `make static` in the map project's copy, and `make hooks-test` there (S2839, S2849, after the move).
- `karo`'s `make hooks-test` to its end: it was still running at 18:21Z.
- A session in `/karo`; the push to GitHub; steps 1 and 12 on the real `/diagram`, whose main checkout stands detached at `develop`'s tip and is not moved by `maps-take.sh`: see D11 of F532.T40.
- A builder started by the lane in the map project's copy: its work is held until after the move, and it needs a sign-in too.
- Whether a session open in `/diagram` takes up the new hook settings of step 12 by itself. A new one does.
