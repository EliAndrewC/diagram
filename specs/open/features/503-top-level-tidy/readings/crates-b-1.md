# The gate, its checks, the other crates and the scripts, round 1 (T12, 2026-12-22)

Load this file when: you correct these `CLAUDE.md` files (T13) or judge the corrections (T14).

**Verdict: 12 findings over 39 files; 34 have a finding, 5 are CLEAN.** Seven are statements the tree does not bear out (1, 3 to 8), one is a
repeat (2), four are things a new session needs and is not told (9 to 12). Read whole at staging's `480797ef48`: the 38 files T07 and T08 changed or
added, and `rustc_base`'s, which no sweep commit touched. The reader wrote none of them and opened nothing in `sweep/`, no commit body and no
hand-in; the commits' subject lines and lists of files were seen in `git log`.

"C" is `rust/gate/crates/`.

## Findings

**Untrue**

1. **"What each crate builds on is `rust/gate/CLAUDE.md`'s table"**: line 4 of 23 files, C `arbiter`, `archive`, `author`, `bundle`, `ci`, `cohort`,
   `diffrun`, `downloads`, `measure`, `measure_lane`, `measure_session`, `measure_time`, `owed`, `pages`, `pool`, `record`, `registry`, `research`,
   `semantic`, `tree`, `trials`, `uncited`, `wait_reply`.
   - Opened: `rust/gate/CLAUDE.md`. Its tables have two columns, "crate" and "open it for"; line 13 says "What a crate builds on is in its
     `Cargo.toml`". T07 took the column out and T08's files still send the reader to it.
   - Put right by: the clause cut from all 23.
   - **T13**, applied: cut from all 23.
2. **"How a module works, and why, is the comment at the top of its own file"** (a repeat, the brief's kind 5): in the same 23 files as "how a module
   works and why is its head comment", and in C `claims`, `core`, `process_checks`, `reviews`, `rustc`, those five adding "a new module gets
   one line here".
   - Opened: `rust/gate/CLAUDE.md`, "Before you change something here", which says both, for every crate, and is attached with each of them.
   - Put right by: the sentence cut from all 28. With finding 1, line 4 of the 23 is then "Paths are under `src/`."
   - **T13**, applied: cut from all 28.
3. **C `rustc_base`: "The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`".**
   - Opened: as finding 1. The file is still in the form the sweep replaced: a table with one crate in it, rows with an empty first cell, task
     numbers, and the rule for adding rows. `git log` shows one commit, `d3c38976f3`, which made it the same afternoon.
   - Put right by: the file swept as its neighbors were: what it is, that the lane reads it so an edit of `rustc` rebuilds no lane crate, and
     one row each for `lib.rs`'s `BUILD_CRITICAL`, `declared` and `unit_tests_only`, and for `blank.rs`.
   - **T13**, applied: the file written anew, as the finding says.
4. **`rust/CLAUDE.md`: "An outside dependency is named only as `{ workspace = true }`".**
   - Opened: the crates' manifests. `rust/embed/Cargo.toml` names `ort` and `tokenizers` by version. All 15 crates
     under `rust/guard/` name theirs by version (`serde_json`, `fancy-regex`, `serde`, `memchr`, `unicode-normalization`). No gate crate does.
     The workspace manifest's own comment gives the rule to "a gate crate". `rust/gate/CLAUDE.md` says it of the gate, where it holds.
   - Put right by: the sentence cut here, or "in the gate".
   - **T13**, applied: the sentence says that `guard/` and `embed/` name versions of their own, and that the other crates do not.
5. **C `core`: "Every crate of the gate builds on it, so an edit here rebuilds them all".**
   - Opened: every manifest under C. `pool` does not name `core`, and `pool`'s own file says it names no other gate crate and is to be kept so.
     `rust/mode_a/` does build on `core`, and is not said to.
   - What it costs: a helper of `core` looks free to use in `pool`.
   - Put right by: "Every crate of the gate but `pool` builds on it, and so does `rust/mode_a/`".
   - **T13**, applied, in the words given.
6. **`rust/guard/CLAUDE.md`: "The guards are in five family crates, each under its `src/guards/`".**
   - Opened: `rust/guard/src/guards.rs`. Five guards stand in the shared crates: `conflict_marker_hooks`, `feature_approval_hooks` and
     `house_style_hooks` in `shared/hooks/src/guards/`, `event_log_hooks` in `shared/event_log/`, `set_down_hooks` in `shared/set_down/`.
   - What it costs: a session after the house-style guard looks through five folders and does not find it.
   - Put right by: "all but five, which the gate's crates call too and which stand in `shared/`", with the three crates named.
   - **T13**, applied: the five named with their crates. The guards are in seven family crates since 501 T94, so the sentence is "all but
     five guards are in seven".
7. **`rust/guard/CLAUDE.md`, the table of parts: `08-guards-end.md` holds "the guards from `builder_brief_hooks` to `shell_check_hooks`, the last",
   and `03-guards.md` those before.**
   - Opened: `guards()` in `src/lib.rs` for the order, and the three parts. Of the guards in that span, `static_runs_hooks`,
     `research_switch_hooks`, `pool_idle_hooks`, `coordinator_hooks` and `spec_commit_hooks` have their rows in `03`, and `last_run_hooks` in `06`.
     `builder_stop_hooks` has no row in any part, only one for its `background.rs`, in `06`. Parts `03` and `08` were not in the sweep.
   - Put right by: the table saying to search the three parts for the guard's name, and a row for `builder_stop_hooks`.
   - **T13**, applied: the table says to search the three parts for the guard's name; `builder_stop_hooks` has a row in `08-guards-end.md`.
8. **C `cohort`: "`l7r-gate cohort`: the 48 seeds engine work lands on".** Not so at present.
   - Opened: the Makefile at `cohort-landing`, and `make switches`. The target refuses: what rolled the landing cohort was deleted, and nothing
     owes one while the `port` switch stands at `rust-only`, as it does. `make cohort` rolls seeds through `rust/phases/`, and writes no
     record this crate reads.
   - What it costs: a session believes that an engine change it lands is held by 48 seeds.
   - Put right by: "the check of the 48-seed landing cohort, which nothing rolls while the `port` switch is at `rust-only`; `make cohort` is
     `rust/phases/`'s".
   - **T13**, applied, in the words given.

**Missing**

9. **C `ci`: "`make switches`: `claims`, `port` and `research` of `docs/settings/switches.json`".** True of `ci/switches.rs`, and the only word on
   settings in these files.
   - Opened: `make switches`, which prints a second list, the knobs `make tiers` sets, and `rust/guard/shared/lane/src/tiers.rs`, where each of
     those is declared and read from the same JSON file.
   - What it costs: tried as a likely change, "add a setting": `rust/gate/CLAUDE.md` sends "the switches" to `ci`, and `ci` stops at three.
   - Put right by: "every other knob of that file is `rust/guard/shared/lane/src/tiers.rs`".
   - **T13**, applied in `ci/CLAUDE.md`, and in the row of `rust/gate/CLAUDE.md` that sends there.
10. **`rust/mode_a/` and `rust/phases/`: neither says that the checks leave them out while the `map-work` switch is `off`.** It has been off since
    2026-12-17.
    - Opened: `rust/guard/shared/lane/src/map_work.rs`. At `off` the Rust checks take neither crate, `make quick` skips its building-programs check,
      and the landing and the push skip the work-budget review. Each skip names the switch in its output. In these 39 files only a row of `rustc`
      tells of it.
    - What it costs: a session that edits a stage can read a green check as covering it. Finding 5 of `root-1.md` is the same gap in the root
      file; one sentence in each of these two is where the edit is made.
    - Put right by: "While `make switches` shows `map-work` at `off`, no check compiles or tests this crate."
   - **T13**, applied: the sentence in both files.
11. **C `measure`: "Look there for a report not in this table", of three crates.** There is a fourth.
    - Opened: `cli` in `measure.rs`. `subagent-cache`, `popup-rounds`, `depiction-replay`, `model-trial` and `work-budget` are the `trials` crate's, and
      `ratchet` is `tree`'s. The file names neither.
    - Put right by: "and `trials` (trials of the review agents, the work budget)", with `ratchet` in `tree`.
   - **T13**, applied: `trials` and `ratchet` named.

12. **`rust/gate/CLAUDE.md`: "`rust`, `mode-a`, `browser` and `embed` are programs of their own".** `hamlet` is one too.
    - Opened: `scripts/gates/l7r-gate.sh`, whose `hamlet` arm builds and runs `rust/phases/`'s own program, and the Makefile's `HAMLET_RUN`, which
      `make hamlet`, `make seeds` and `make cohort` run.
    - What it costs: the file's own recipe for finding a target's code, tried on `make seeds`, ends at `programs/rest/`, said to take every verb
      no other area does; it does not take this one.
    - Put right by: `hamlet` added to the four, with `rust/phases/` named.
   - **T13**, applied: `hamlet` named, with the three targets that run it.

## File by file

| file | verdict |
|---|---|
| `rust/CLAUDE.md` | 4 |
| `rust/gate/CLAUDE.md` | 12 |
| C `checks` | CLEAN |
| C `process_checks/src/checks/decision_quiz` | CLEAN |
| C `claims`, `process_checks`, `reviews`, `rustc` | 2 |
| C `core` | 2, 5 |
| C `rustc_base` | 3 |
| C `ci` | 1, 2, 9 |
| C `cohort` | 1, 2, 8 |
| C `measure` | 1, 2, 11 |
| the other 20 of finding 1's list | 1, 2 |
| `rust/guard/CLAUDE.md` | 6, 7 |
| `rust/mode_a/CLAUDE.md`, `rust/phases/CLAUDE.md` | 10 |
| `rust/parked/CLAUDE.md` | CLEAN |
| `rust/phases/src/driver/CLAUDE.md` | CLEAN |
| `scripts/CLAUDE.md` | CLEAN |

## Likely changes, tried

- **The gate and its checks.** A new `check` (reached: `checks` names the module, the arm and the caller); a new verb (reached); `make seeds` traced to
  its code (finding 12).
- **The other crates.** A pop-up check given one more file to read (reached: `bundle`, `modal.rs`); a new setting (finding 9); a review trial's
  report changed (finding 11).
- **The guard.** A message reworded (reached: `guide/04-writing-a-guard.md`); the house-style guard changed (finding 6); the builder-stop guard
  changed (finding 7).
- **The map engines.** A new sheet check (reached: `audit/registry.rs`); a field's drawing changed (reached, but finding 10); a stage set aside taken
  up (reached, with the GM's word asked first).
- **The scripts.** What a hook entry runs, which build of a tool runs, the builders' rules (all reached).

## What was opened and stands

- **Paths**: a script resolved every path the 39 files name, against the tree. All are there, but for the few files
  written at run time, which are said to be so or are plainly records. One wording is loose and is no finding: `measure_lane`
  says its paths are under `src/`, and its line above says they are under `measure/`, which is where they are.
- **Commands**: every make target named is in the Makefile. For 45 of them the recipe was read for the verb it runs, and the row agrees. Run:
  `make switches`. The rest were not run: they write, or build.
- **Rows**: the opening comment of each module was printed and its first line or so set against the row that names it. Modules no row names were
  listed; each stands beside a named one that leads to it.
- **Counts and "only"**: the lint's 11 checks, the nine shared crates, "the five below", "the six below" and "the three below", who builds on
  `wait_reply`, that no lane crate is under the task and land programs, which guard families build on `run_state`, and that `l7r-gate.sh` and the
  programs hold the same verbs by a test: each holds. Of the files called "the one writer" of a list, `arbiter.jsonl`'s was searched
  for another writer and none was seen; the others rest on the module's own comment.
- **Not tested further than reading**: rules of conduct ("look here before writing a helper"), and what a past measurement showed.

## The rest of the brief

- **A folder that should have a file**: none found. `rust/browser/` and `rust/embed/` are answered by `gate/guide/02-browser-embedder.md`, which
  `rust/CLAUDE.md` names; `rust/gate/programs/` by the gate's file; the guard's families and shared crates by its guide; `scripts/`'s folders by the
  table and each script's header. **A file not needed**: none.
- **A manual**: none; the longest is `rust/gate/CLAUDE.md`, 119 lines, most of them its table of crates.
- **"Mode A" or "Mode B"**: none. **Lines a tool reads**: the sweep's diff shows no `PROCESS:` comment lost, and no heading it dropped is
  quoted beside a file's name in the tree.
