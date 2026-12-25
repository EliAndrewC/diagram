# The land, lane, task and plan crates' CLAUDE.md files, round 1 (T11, 2026-12-22)

**Verdict: 9 findings on 12 of the 21 files; the other 9 are CLEAN.** Four are statements the tree does not bear out (1, 2, 5, 8), one is such
a statement over a folder that needs an index (4), two are things a session needs and is not told (6, 7), two are a manual or a repeat (3, 9).
Paths below are under `rust/gate/crates/` unless they start with another folder.

Read whole: the 21 files, at staging's `a919aa593f`. The reader wrote none of them and did not open `sweep/`, a hand-in or a commit body; the
sweep commits' subject lines and file lists were seen in `git log`, and their diff was searched for the brief's item 7 alone.

| file | verdict |
|---|---|
| `land` | findings 1, 9 |
| `land_base`, `land_filing`, `land_hand_in`, `land_run` | CLEAN |
| `land_carry` | finding 7 |
| `lane` | findings 2, 4 |
| `lane_base` | findings 2, 5 |
| `lane_batch` | findings 2, 3, 6 |
| `lane_dispatch`, `lane_snapshot` | findings 2, 3 |
| `lane_runner`, `lane_tier`, `lane_watch` | finding 2 |
| `task` | finding 9 |
| `task_add` | finding 8 |
| `task_base`, `task_brief`, `task_tick`, `task_tree`, `plan` | CLEAN |

## Findings

1. **`land`: the lane's answer is not in the file named.** (Untrue.)
   - The sentence: "the binary answers it in `rust/gate/src/lane_steps.rs`".
   - Opened: `rust/gate/src/` holds `lib.rs`, `main.rs` and `tests.rs`. The one `lane_steps.rs` in git is
     `rust/gate/programs/lane/src/lane_steps.rs`, which implements the land and the task crate's `LaneSteps` both. `task/CLAUDE.md` names it
     rightly.
   - Put right by: that path. The head comments of `land/src/lane_door.rs` and `task/src/lane_door.rs`, and
     `rust/gate/programs/common/src/lane_ask.rs`, name the old path too, in comments: to be put right with it.
   - **T13**, applied in `land/CLAUDE.md`. The three comments name the right path already, seen by a search for `lane_steps.rs` over
     `rust/`.

2. **The eight lane files: "What each crate builds on is in `rust/gate/CLAUDE.md`".** (Untrue, and the rest of its paragraph a repeat.)
   - Opened: `rust/gate/CLAUDE.md`, line 13: "What a crate builds on is in its `Cargo.toml`." It lists no crate's dependencies, so the pointer
     sends a session to a file that sends it back.
   - The same paragraph's "How a module works, and why, is its head comment: a new module gets one row here, of one line, and its account goes
     there" is said for every crate under that file's "Before you change something here".
   - Put right by: the paragraph cut from the eight, or cut to "A file's head comment says how it works and why", as the land and task files
     have it. The `builds on` column, empty but for `Cargo.toml`, is not free to cut: `land_filing/src/guides.rs` finds the table by its whole
     header line (`TABLE`).
   - Outside this reading: a search finds the sentence in 23 more crates' files (T12's area).
   - **T13**, applied: the paragraph cut from the eight; three keep its last sentence, that a module of `run/`, `dispatch/` or
     `run/snapshot/` is listed below the table. The table's header stands, as the finding asks.

3. **`lane_batch`, `lane_dispatch`, `lane_snapshot`: each sends a new row to a `guide/` part that is a task history.** (A manual, and two
   rules that disagree.)
   - The sentences: "A row on `run/` goes in the part below" (`dispatch/`, `run/snapshot/`), under "a new module gets one row here"; the part
     is "the changes made to the `run` modules, a task a row".
   - Opened: the three parts, 40,690 bytes and 76 rows, every row naming a task number. The rows of `dispatch/reap.rs` and
     `dispatch/silent.rs` were read beside those files' head comments: the same rules and the same knobs are told in both.
     `rust/gate/CLAUDE.md` says a `guide/` "holds older accounts by module", so takes no new one.
   - What it costs: a session adding a module under `run/` is told two places for its row, and the bullets below already index those modules;
     one that opens the part reads up to 18 KB for what the file's own head comment says.
   - Put right by: the "goes in the part below" sentence cut and the parts table's row reworded to "older accounts, by module"; the parts
     themselves, once each row is shown to stand in its module's comment, removed.
   - **T13**, done before this task, by T84 (b855894983): the parts are deleted, each row first held against its module's comment, and the
     sentence that sent a new row there is gone.

4. **`lane`: the flow test is "a file a case named for its step"; most of its files are not, and nothing says which to extend.** (Untrue, and a
   folder that needs an index.)
   - Opened: the first line of each of the 38 files in `lane/src/flow/tests/`, and the opening of `lane/src/flow/tests.rs`. `hand_in.rs`,
     `promotion.rs`, `landing.rs`, `eject.rs` and `tick.rs` are named for a step; `draft.rs`, `cut_call.rs`, `moved.rs`, `run_dry.rs`,
     `ends.rs`, `held_idle.rs` and others for what went wrong. The hand-in's cases stand in at least eight: `hand_in.rs`, `hand_in_turn.rs`,
     `cut_call.rs`, `claims_owed.rs`, `unreviewed.rs`, `onto_staging.rs`, `archive_rollover.rs`, `fix.rs`.
   - What it costs: `land_run`, `land_filing` and `land_hand_in` each say a change extends these cases, so a session is sent to a folder whose
     names do not tell it where. FR-015's test for a file of its own is just that.
   - Put right by: a short `lane/src/flow/CLAUDE.md`, the cases grouped by step (hand-in, filing, promotion, landing, ejection, tick, the run
     list, the status line) and one line saying the scratch repository they share is made in `flow/tests.rs`; the row in `lane/CLAUDE.md`
     pointing there.
   - **T13**, applied: `lane/src/flow/CLAUDE.md`, every case by step, with the run list and the status line's builder count; the row in
     `lane/CLAUDE.md` points there.

5. **`lane_base`: "It starts, gates and lands nothing".** (Untrue as to "starts".)
   - Opened: `lane_base/src/ask.rs`. `ask_in` runs `make arbiter-ask` in the lane's tree, and `in_tree` builds the `make` command
     `lane_batch` runs its attempts by. The file's own row for `ask.rs` says so: "a `make` run for the lane".
   - Put right by: the clause cut, leaving "It names no other lane crate", which its `Cargo.toml` bears out.
   - **T13**, applied: the clause cut.

6. **`lane_batch`: where a fix-up is taken hunk by hunk is not said.** (Missing.)
   - The sentence: "what the run reads of a snapshot batch: `snapshot_base.rs`".
   - Opened: `run/snapshot_base/hunks.rs`, 262 lines. It decides what of a fix-up's commit rides when the set is no longer the one it was made
     on (a hold's cut, a candidate formed again, a bisection's prefix), and drops the fix-up where the result does not compile.
     `lane_snapshot`'s `out.rs` and `red/bisect.rs` call it, and so does `fixup_carry/conflicts.rs`.
   - What it costs: a session asking why a fix-up was dropped reads the "a fix-up" bullet, which names nine files and not this one.
   - Put right by: "`snapshot_base/hunks.rs` a fix-up laid on a changed set, hunk by hunk" in the fix-up bullet; and beside `snapshot_base.rs`,
     `onto.rs` (a tip brought onto main) and `step.rs` (the tier review's steps).
   - **T13**, applied: `hunks.rs` in the fix-up bullet, `onto.rs` and `step.rs` beside `snapshot_base.rs`.

7. **`land_carry`: the table of rules by file lacks a feature's archive.** (Missing.)
   - Opened: `carry/resolve.rs`, whose first act on a stopped pick is `l7r_records::features::archive::merge::resolve`, for a conflict in
     `specs/open/features/*/archive/index.json` or `archive/INDEX.md`. The rule is in another workspace: `rust/guard/shared/records/src/features/archive/merge.rs`.
   - What it costs: two branches that each archived a task conflict there, and a session with that stop finds no row for it. The one line that
     says "archive" is `pull_archive.rs`'s, which serves only git's own merges of main, as its head comment says.
   - Put right by: a row, `specs/open/features/*/archive/` and that path.
   - **T13**, applied: a row for `specs/open/features/*/archive/`.

8. **`task_add`: "A filing writes its box and its plan section and nothing else."** (Untrue.)
   - Opened: `task_add/src/task_add.rs` and `task_add/procedure.rs`. A filing also joins the run list or is held from it (`hold_filed_as`,
     `detection::detected`, `close_out::held`), and a conversion's writes its queue entry, which the same file says further on.
   - What it costs: a session asking why a filed task is, or is not, being built is told the filing has no part in it.
   - Put right by: what the paragraph is for: "A filing archives nothing and cuts no file into parts: the filing onto `staging` does, in
     `land_filing`"; and `hold_filed_as` named beside `parents.rs`.
   - **T13**, applied. `hold_filed_as` is named with its file, `rust/guard/shared/lane/src/pool_hold.rs`.

9. **`land` and `task`: the table of the five crates beside each repeats `rust/gate/CLAUDE.md`.** (A repeat.)
   - Opened: `rust/gate/CLAUDE.md`, lines 41 to 46 and 53 to 58: a row for each of the same ten crates, in nearly the same words. A folder's
     `CLAUDE.md` is attached to a read of any file beneath it, so a session in either crate has both.
   - Put right by: the table cut to one line, "the five crates beside it are in `rust/gate/CLAUDE.md`", with what a row here has and that one
     lacks (the make targets of `task_brief`, `task_tree` and `task_tick`) moved there.
   - **T13**, applied: both tables cut; the make targets of `task_brief`, `task_tree` and `task_tick`, and of `land_filing`, moved to
     `rust/gate/CLAUDE.md`.

## Likely changes, tried

Three a group of crates, not three a crate.

- **Land.** A hand-in refused for a missing `Decisions:` list: `land_hand_in` names `decisions.rs`. A filing that left a feature behind:
  `land_filing` names `held.rs`. A merge stopped on an archive: not reached (finding 7).
- **Lane.** A word of the status line changed: `lane` names the settings file and its reader. A wake that came twice: `lane_watch`. A dropped
  fix-up: not reached (finding 6). A case added to the flow test: the folder reached, the file not (finding 4).
- **Task and plan.** A brief refused as not the policy's pick: `task_brief` names `departure.rs`. A tick refused: `task_tick` names
  `tick/refusal.rs` and says the plan's side is `plan`'s. A filed task that does not start: turned away (finding 8).

## What was opened and stands

- **Paths**: every `.rs` file the 21 name was looked up in git, and all are there but finding 1's. So are the documents, settings and guard
  folders named.
- **Modules**: the head comment's opening of each source file but the tests was read against its row. The modules no row names were listed: they
  are a crate's `lib.rs`, tests' helpers, or a part of a file that is named, and only finding 6's is one a session would look for.
- **Commands**: 58 make targets of these crates were looked up in the Makefile and are there. None was run: they write, or start a runner.
- **What builds on what**: the crates' `Cargo.toml` files. `land`, `task_*` and `land_base` name no lane crate among what they build on,
  `land_base` no other landing crate, `task_base` no other task crate, and the lane's order "lowest first" holds.
- **`l7r-lane/` files** (`segment-blank.log`, `watchdog.jsonl`): the names stand in the code that writes them.
- **Not tested further than the head comments**: what a module's row says it does. No code was run: this tree builds nothing.

## The rest of the brief

- **A folder needing a file**: `lane/src/flow/` (finding 4). The other folders under `src/` are indexed by their crate's file.
  **A file not needed**: none.
- **"Mode A" or "Mode B"**: none.
- **Lines a tool reads**: the sweep's diff takes out no `PROCESS:` comment; two mentions of a decision went, and the decisions' `refs.json`
  lists went with them. No script, agent file or guard was found quoting a phrase of these files; the code that names one names its path. The
  table header `land_filing/src/guides.rs` looks for stands in the eight lane files. The land, task and plan files no longer have it, so that
  roll-over passes them by; the largest is 2.8 KB against a bar of 20,000 bytes.
