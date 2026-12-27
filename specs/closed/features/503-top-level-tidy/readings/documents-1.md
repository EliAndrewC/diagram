# The documents, maps, tests, research and process decisions, round 1 (T10, 2026-12-23)

Load this file when: you correct these `CLAUDE.md` files (T13) or judge the corrections (T14).

**Verdict: 8 findings; 6 of the 22 files the sweep changed have one, the other 16 are CLEAN.** Two are statements the tree does not bear out
(1, 2), one is a load no session needs (3), five are things a new session needs and is not told (4 to 8). Read at staging's `b135e0a276`. The
reader wrote none of the files and opened nothing in `sweep/`, no commit body and no hand-in; the sweep commits' subjects and lists of files
were seen in `git log`. The plan sections of T02, T03 and T81 were read too, by `make plan-section`, and T02's says that some fixtures are
named by no code: finding 2 was looked for with that known.

| files | verdict |
|---|---|
| `docs/CLAUDE.md`, `docs/process/CLAUDE.md`, `docs/process/guards/CLAUDE.md`, `tests/soak/CLAUDE.md` | CLEAN |
| `docs/generated/CLAUDE.md` | finding 1 |
| `tests/CLAUDE.md` | findings 2, 3 |
| `pool/CLAUDE.md` | finding 4 |
| `research/CLAUDE.md` | findings 5, 6 |
| the card of `COORDINATOR_ONLY_ORCHESTRATES` | finding 7 |
| `POOL_TREES_KEPT_BUSY/measurements/CLAUDE.md` | finding 8 |
| the cards of `BUILDER_SCHEDULING_POLICY`, `BUILDER_TREES_FROM_POOL`, `COORDINATOR_KEPT_AWAKE`, `COVERAGE_FLOOR_FULL`, `FEATURE_RUN_UNATTENDED`, `GM_ATTRIBUTION_NAMES_HIS_WORDS`, `NO_POLLING`, `PLAN_REVIEWED_BEFORE_TICK`, `POOL_TREES_KEPT_BUSY`, `REVIEW_OWED_ON_OCCASION` | CLEAN, as far as "What was opened" says |
| the `measurements/CLAUDE.md` of `BUILDER_SCHEDULING_POLICY` and `ROUND_ARBITER_RULES_AT_TRIPWIRE` | CLEAN |

## Findings

**Untrue**

1. **`docs/generated`: "run the command that writes it, which is also how a merge conflict in one is settled".**
   - Opened: the Makefile's `claims-checked`, which refuses without `BUNDLE=` and `REPLY=`; `land_carry/CLAUDE.md`'s table of rules by file,
     `.gitattributes`, `land_carry/src/carry/overlap.rs`; a search of the code and the process documents for the claims index beside "conflict"
     or "merge".
   - What it shows: true of `make-targets.html` and `work-budget.md`. A conflict in `claims-index.json` or `claims-pages.json` cannot be settled
     so: the command records one reply and does not write the file again from its sources. No merge rule for either was found. The frozen
     stages, as the file itself says, have no command.
   - Put right by: the clause kept to the two files it is true of, and a line on how a conflict in the claims files is settled. The reader did
     not find that answer; it is to be learned from the claims crate, not guessed.
   - **T13**, applied: the clause kept to the two files. For the claims files: `claims/index.rs` keys the index by claim, each row with the
     fingerprints of its code and research, and the page store by a text's digest; `claims/commands.rs` adds to the store and takes nothing
     out. So both sides' entries are kept, and `make claims-owed`, which compares the fingerprints, names a row that no longer matches. The
     later `date` for a row both sides changed is this task's choice, found in no document.

2. **`tests`: "fixtures the Rust tests read", over 12 entries of `tests/fixtures/` for which no reader was found.**
   - Opened: a `git grep` of each entry's name, then of its stem, over `rust/`, `scripts/`, the Makefile and the suites.
   - What it shows: nothing names `folded_envelope_seed27.json`, `frozen_exhibit_renders.json`, `gate_check_names.json`,
     `mat_cells_pool_5f15c65bd.json`, `modal-triage-343/`, `offmap_lines.txt`, `registry_legacy_rows.json`, `route_requests_mizuguchi.json`,
     `shrine-synthetic.svg` with its notes, `track_candidates_inashiro_seed4.json`, `work-budget/` or `classes_before_189.json` (the last stands
     inside recorded commands). The same holds of `tests/tooling/deleted-engine-logs.txt` and `tests/tooling/fixtures/archive/`.
   - What it costs: the table has rows for the red sheets and the small crate and is silent on the rest, so a session takes them for live.
   - Put right by: the unread ones deleted, once a build shows no test misses them; until then a row saying that no reader is known.
   - **T13**, applied as far as a tree that builds nothing can: two rows say that no reader is known. The search by name was run again and
     found none. The deletion is owed a build and a task; feature 503 is at its cap of tasks and takes none, so it is in T13's report for
     the session to file.

**Not needed**

3. **`tests`: `@../l7r/diagram/CLAUDE.md`, "the engine's dev loop applies to test work too".**
   - Opened: that file, 18,799 bytes, which the import adds to this one's 1,674; the list of `tests/`.
   - What it shows: `tests/` holds the guards' suites, fixtures of gate and guard crates, and the red sheets of `rust/mode_a`. A crate's own tests
     stand in the crate, as this file says, so no engine test is here. The imported file still speaks of `tests/gate/` and
     `tests/test_open_questions.py`, both gone.
   - What it costs: eleven times this file's own size, for a session that edits a guard's suite.
   - Put right by: the import and its comment cut, and one line sending a session with a red sheet to `rust/mode_a/CLAUDE.md`. Line 6 of
     `l7r/diagram/CLAUDE.md` says that `tests/CLAUDE.md` imports it, and is put right with it. `pool/`'s import is no finding: a map's spec is
     engine work.
   - **T13**, applied: the import cut and one line added; `l7r/diagram/CLAUDE.md` and the root file no longer say that it loads there. The
     mentions of `tests/gate/` and `tests/test_open_questions.py` in `l7r/diagram/CLAUDE.md` are corrected too.

**Missing**

4. **`pool`: a hamlet's tracked `<map>.json` is not mentioned.**
   - Opened: the list of `pool/`; the history of the five files; `rust/phases/src/driver/CLAUDE.md`; `docs/guidance/engine/pool.md`;
     `rust/gate/crates/reviews/src/reviews/owed.rs`.
   - What it shows: each hamlet has a `<map>.json` beside its `<map>.spec.json`, a record of the drawn map's houses and counts. The driver now
     writes `<map>.driver.json`, untracked; the tracked files were last changed between 2026-10-30 and 2026-11-05. `owed.rs` reads one as the
     base's record of what the hamlet drew, where main's copy of the `.driver.json` is missing, so it is not dead. `pool.md` calls it "tracked
     source" beside the spec.
   - What it costs: a session looking up what a hamlet holds finds a JSON some seven weeks old and is not told that it is not the current map.
   - Put right by: a line saying what the file is, that `make map` does not write it, and what reads it.
   - **T13**, applied, in `pool/CLAUDE.md`.

5. **`research`: `assets/glossary-variants.txt` reads as a path under the engine.**
   - Opened: the row, "`l7r/diagram/interactive/assets/glossary/NNNN-<term>.json`; `assets/glossary-variants.txt` maps a word to its term".
   - What it shows: the file is `research/assets/glossary-variants.txt`; `l7r/diagram/interactive/assets/` has none.
   - Put right by: the whole path in that row.
   - **T13**, applied, in both places the file names it.

6. **`research`: the rest of `research/assets/` is in no row.**
   - Opened: the folder: `record.css`, `record.js`, `site.css`, `site.js`, `theme.js`, `money-conversions.json`, `money-eras-awaiting.json`.
   - What it shows: a session changing how a record page looks, or a money conversion, is not sent there. `editing-the-record.md` names the style
     sheets in passing; no document outside `specs/` and `docs/records/` was found that names the two money files.
   - Put right by: a row, "how a record page looks, and the money conversions: `research/assets/`".
   - **T13**, applied, as two rows: the page's files, and the money files with the command that copies the first.

7. **`COORDINATOR_ONLY_ORCHESTRATES`: four limits are given only by their names in the code.**
   - The sentences: "one pipeline of `ONE_LINE_COMMANDS` commands", "at most `SMALL_LINES` lines and `SMALL_BYTES` bytes a side", "for
     `PERMIT_SECONDS`".
   - Opened: `coordinator_hooks.rs`, its `doc.rs` and `logs.rs`: 2 commands, 6 lines, 1,200 bytes, 600 seconds. `why.md` gives each and calls it a
     GUESS; the card does not. The cards of `NO_POLLING` and `ROUND_ARBITER_RULES_AT_TRIPWIRE` give each limit beside its name.
   - Put right by: the four figures in the card, each marked a GUESS.
   - **T13**, applied: the four figures, each a GUESS.

8. **`POOL_TREES_KEPT_BUSY/measurements`: three finished measurements beside the index are not in it.**
   - Opened: the folder: `2026-12-03/468-t115-hook-cost-after/`, `2026-12-04/468-t134-pool-idle-after-t130/` and
     `2026-12-10/477-t339-pool-idle-miss/`. `git log` shows them moved in by T48, after the sweep.
   - What it costs: the index names the guard log and `git log` alone, so a session does not learn that these exist.
   - Put right by: a line a measurement, saying what it measured. Two indexes no sweep commit changed lack the same:
     `COORDINATOR_KEPT_AWAKE`'s (`2026-12-03/468-t129-wake-bytes/`, `2026-12-13/477-t486-owed-wakes/`) and `COVERAGE_FLOOR_FULL`'s
     (`2026-11-28/t575-load-flakes/`, moved by T47). The other decisions T47 and T48 moved measurements to were not looked at.
   - **T13**, applied, and to every other decision: a script compared each `measurements/<date>/` folder with its index and found 17 not
     named, in ten decisions. Each has its line.

## Folders without a file

None is needed. `docs/process/audits/` (about 200 files) is listed by `make audits`; `docs/process/procedures/` has three files, named for their
procedures; `tests/hooks/`, `tests/fixtures/` and `tests/tooling/` are indexed by `tests/CLAUDE.md`, and `research/questions/`, `sources/`,
`archive/` and `to-download/` by `research/CLAUDE.md`. No file was found that should go.

## Likely changes, tried

- **`docs/`**: a new process decision: sent to `process-idents.md` and `process-format.md`. A changed make target: `make docs`. A conflict in the
  claims index: sent wrong (finding 1).
- **`pool/`**: a hamlet's spec changed: `make map`. A hand-drawn sheet: the `.svg`. What a hamlet holds now: not told (finding 4).
- **`research/`**: a footnote: `citing.md`. A question renamed: `make fragment-move`. A record page's style: not reached (finding 6).
- **`tests/`**: a guard's suite: reached. A new red sheet: sent to `registry.rs`. An odd fixture met: not told (finding 2).
- **The cards** were not tried so.

## What was opened

- **Paths and commands** of the eight files T02 changed: the documents, folders and files they name were looked up in git, and 25 of their make
  targets in the Makefile. All are there; finding 5's path is ambiguous, not missing. No command was run.
- **`docs/process/CLAUDE.md`**: every decision's folder has `ident.json` and `history.md`; 53 have a card with `why.md`, 71 a `decision.md`. Each
  `.md` with a folder of its name lists as many parts as the folder holds.
- **`research/CLAUDE.md`**: the size cap, and that comments count (`question_size.rs`); the cap of four questions (`brief_load.rs`); the six
  reasons for owing no source (`citations.rs`); the refused old pointers (`research_pointers.rs`). The cap of ten new registry keys was seen in
  the project's documents alone.
- **The 11 cards**, read whole. Their rules were compared with the head comments of modules that cite them, and the limits that were looked up
  with the constants; not every rule was followed into the code. Read thinnest: `NO_POLLING` past its limit of 60 s, `REVIEW_OWED_ON_OCCASION`'s
  refusals, the push's side of `PLAN_REVIEWED_BEFORE_TICK`, and the runner's restarts in `POOL_TREES_KEPT_BUSY`.
- **Not judged**: the cards that T03, T81 and the later pass over 11 cards opened and left as they were, and those feature 502 has converted
  since, whose close-outs judge them.
- **"Mode A" or "Mode B"**: none in the 22. `docs/guidance/CLAUDE.md` and `docs/guidance/maps/CLAUDE.md` have it; no sweep task took them, since
  later tasks empty that folder.
- **Lines a tool reads**: T02's diff takes out no `PROCESS:` comment, and "The one exception" stands in `research/CLAUDE.md`.
