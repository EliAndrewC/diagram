# Implementation Plan: 503, the repository tidied

**Branch**: none (each builder's own tree) | **Date**: 2026-12-22 | **Spec**: [`spec.md`](spec.md)

**Input**: `spec.md` (FAITHFUL, 2026-12-22; amended 2026-12-25) and `request.md`

## Summary

Documents and comments first, in documentation trees; then what compiles, behind real fixes. Whatever is to be moved or deleted is first
given a verdict, a line an item, in a list under `sorting/`; the lists for the guidance are judged by a reader; the tasks that move and
delete carry the lists out and write in them where each thing went. So the lists are the record FR-003 asks for. The GM's words that leave a
folder go whole into dated rulings files here, and no decision quotes him (FR-018).

## Technical Context

**Language**: Markdown for the first phase; Rust 1.87.0, shell and make for the second.

**This feature's folders** (made by the first task that writes in each): `sweep/` (what a sweep opened), `readers/` (the two readers' briefs,
written with this plan), `readings/` (verdicts and figures), `sorting/` (a line an item), `steps/` (what the coordinating session runs in
`/diagram`), `links/` (the drafts of tasks still to be filed). A list past the 20,000-byte bar goes in parts.

**What a documentation tree hands in today** (`rust/gate/crates/land_hand_in/src/hand_in/light.rs`, `rust/gate/crates/core/src/comment_form/`,
read 2026-12-22): any Markdown file, edited, added, moved or deleted; a Rust file whose comments alone change; whole-line `#` comments of a
shell, make, TOML or YAML file; a decision's `ident.json`, `refs.json` and measurements; the usual kinds of file under
`docs/records/measurements/`. It turns back `.html`, `.gitignore`, `.gitattributes`, other `.json`, a target's help text, and any other
deletion. Each documentation task below was held against that list. The deletion of a Markdown file passes even where a program names it, so
each task that deletes one looks for that itself. Since 2026-12-25 it also takes a deletion of code that states its reason (S1513, FR-002).

## Rules Check

- **The historical grounding bookends**: N/A - nothing here changes what a map asserts.
- **The GM's setting**: PASS - no name or detail of the setting is written; facts about it move with his words whole.
- **Placed right, never repaired**: N/A - nothing is placed on a map.

## The names, each a choice of this plan's

- **The `mode_a` crate becomes `building_maps`**, its program `l7r-building-maps`, its command `building-maps`. The spec's phrase is building
  and compound maps; a compound is a set of buildings on one sheet and the crate already has a module named `compound`, so the shorter name
  says what it draws. The full phrase was too long for a command typed by hand.
- **The live logs go to `.tooling/logs/`.** A tool writes them and a tool reads them; `.tooling/` is where tools keep things, `.gitignore`
  names what it ignores there one by one, so a new folder is tracked, and nothing is added at the root. Under `docs/` they would again look
  like something to read.
- **The Markdown now under `scripts/` goes to `docs/instructions/`.** What moves is what a builder, a page session or the main session is given
  at its start; his own words for it are "builder instructions". `docs/process/` was the other home, but that folder holds how the
  work is decided, not what an agent is handed.
- **A decision about maps says so in its `ident.json`: `"about": "maps"`** (FR-019). A tool that extracts the rest can read a field; a name's
  prefix would have to be put on decisions already cited everywhere. A decision without the field is about the tooling.
- **A settings file missing altogether is reported and closes the switches, as today; an empty file means every default** (US4). A missing file
  is a fault, an emptied one a choice, and a guard must be able to refuse a research start on the first.

## Links in place of the moved folders (FR-027)

| folder | 1. taught both paths | 2. moved, its link | 3 and 4. readers, then the link's end |
|---|---|---|---|
| `legacy-hand-authored-pool` | T100 | T54, after T100 | draft `links/readers-legacy.md`, after T54 |
| `l7r/diagram` | draft `links/taught-map-data.md` | T57, after that | draft `links/readers-map-data.md`, after T57 and T55 |
| `docs/settings` | draft `links/taught-settings.md` | draft `links/settings-moved.md`, after that | T70, after the move and T55; T71, after T70 |

- **The five drafts** are task sections with no id: once this amendment is passed each is filed (`make task-add`, the draft its `SECTION=`) with
  the wait the table gives, and its id put here and on the waits of T57, T70, T71, T75 and T77. The draft then goes. T57 stays held until
  its first task is on its wait. T100 was filed on 2026-12-25, before this amendment was reviewed.
- **The links**: `legacy-hand-authored-pool` to `pool/legacy`, `l7r/diagram` to `../map-data`, `docs/settings` to `../.settings`.
- **What a link does not serve**, looked up 2026-12-25, each site named in its folder's first task:
  - `git ls-files`, `ls-tree` and `grep` over the old path see one link, and `git show <commit>:<old path>` fails: a check of what
    changed would find nothing and pass;
  - `git add` of a path beyond the link is refused: `make tiers`, `make step-back-off`;
  - what compares a path's text no longer knows the file: the guards that hold `switches.json`, the rules of what counts as code, the
    manifests' `reads`, by which a change picks its tests;
  - `.gitattributes` merges by path: `glossary.json` and `known-seeds.txt`.
  Each fails unseen or stops a daily command, so step 1 comes first.
- **A clean merge needs** git's `merge.directoryRenames=true`, set by `setup-dev-env.sh` and passed by `sync-with-main.sh`. At git's own
  default an added file conflicts (tried 2026-12-25).
- **Who moves them**: a builder whose tree compiles; a documentation tree's hand-in takes no moved data file.
- **Waits that go**: T57's on T55 and T56; the folder half of T70's on T55; and the low-priority hold on T54 and T57. What edits many
  lines of the Makefile still waits on T55: the readers of `l7r/diagram`, T62 and T70. T56 deletes `knobs.json` wherever it then is.
- **Tasks no link fits**:
  - T53: `.clones/` is untracked and one file of it is wanted, which its task reads at the old place while the new is absent.
  - T58: the Markdown leaves `scripts/container/`, which stays, and a link for each file conflicted.
  - T65, T66, T80, T73, T74, T68, T69: the guidance, rulings and measurements go to many homes, and what is left is deleted.
  - T67: single files, and `review-ledger/`, whose rows every session adds by path under a merge rule by path; they move with their writers.
  - T62 renames code (132 lines) and stays as it was.

## Low priority: what the tasks carry, and what that does

- **What they carry**: a kind and no class - never `[blocking]`, `[bugfix]`, `[perf]` or `[detection]` - and they stand after the documentation
  tasks in the list, FR-002's first.
- **What that guarantees** (`docs/settings/builder-policy.txt` and `rust/guard/shared/queue/src/builder_queue/policy.rs`, read 2026-12-22): any
  task that carries a class goes first, whatever its feature; so do the features the policy names first (500 and 491); so does work of the
  same standing in every open feature numbered below 503.
- **What it does not, by itself**: a real fix filed without a class, in a feature numbered above this one, would stand behind this feature's
  compiled tasks; and a builder whose last work was here is offered more of it first. The policy has no form that says "last", and its words are
  the GM's to change, so none is invented here. Whenever a real fix is ready, the coordinating session puts it first (`make prioritize`) or
  holds the compiled tasks (`make pool-hold`) until it is handed out.
- **Not at low priority since 2026-12-25** (FR-001's exception): steps 1 and 2 of the three folders above.
- **Each documentation task** is likewise without a class, so it too stands behind tagged fixes, though it uses no compiling tree.

## Waits a line cannot carry

A wait clause takes this feature's own tasks. These stand on another feature's, so the coordinating session puts them on the queue entry:

- **T61** on 498 T13 (the move of closed features).
- **T71** on 500 T72 (the coverage floor's Python relics), or it takes that deletion over.
- **An entry that joins a decision still to be converted**, on the task of feature 500 that converts it. Feature 500 had none open on 2026-12-22,
  so none can be named yet: T42 to T46 and T65, T66 and T80 file one task a decision as the sorting names it, with that id or saying there is none.

## What can start at once

These wait on nothing, and no two of them may change one file. What each may change, `sweep/`, `sorting/` and the dated rulings files being
this feature's own; a sweep also writes its list, `sweep/<area>.md`, and its `-moves.md`:

| task | may change |
|---|---|
| T01 | `CLAUDE.md` |
| T02 | `CLAUDE.md` files, old and new, in `docs/` outside the folders of T03, T25 and the emptied ones; in `pool/`, `tests/`, `research/` |
| T03 | `CLAUDE.md` and `refs.json` in `docs/process/<IDENT>/` |
| T04 | `CLAUDE.md` files of the crates named `land` or `land_*` |
| T05 | `CLAUDE.md` files of the crates named `lane` or `lane_*` |
| T06 | `CLAUDE.md` files of `task`, `task_*` and `plan` |
| T07 | `rust/CLAUDE.md` (new, if any), `rust/gate/CLAUDE.md`, those in `rust/gate/programs/`, and those of `rustc`, `checks`, `process_checks`, `claims`, `core`, `reviews` |
| T08 | every other `CLAUDE.md` under `rust/`, and those of `scripts/` |
| T15 | `.rs` files and `Cargo.toml` of `rust/mode_a/` |
| T16 | `.rs` files and `Cargo.toml` of the gate crates `claims`, `pool`, `reviews` |
| T17 | every other `.rs` file and `Cargo.toml` under `rust/`, and Markdown in a `guide/` there but `CLAUDE.md` files; `Makefile`; `scripts/container/append-system-prompt.md`; files of `scripts/` and `tests/` that are not Markdown |
| T18 | Markdown of `docs/process/` but `CLAUDE.md` files, `container.md` and the reviewer's notes; `.tooling/templates/`; `pool/**/*.notes.md`; `research/record-checks.md` |
| T19 | `docs/process/container.md`, `clippy.toml`, `.cargo/config.toml` |
| T20 | the agent files its section names; `sorting/agents-a.md` |
| T21 | the agent files its section names; `sorting/agents-b.md` |
| T22 | the agent files its section names; `sorting/agents-c.md` |
| T23 | `sorting/scripts-a.md` |
| T24 | `sorting/scripts-b.md` |
| T25 | `docs/process/reviewer-notes.md` and its folder; `rulings-<YYYY-MM-DD>.md` here, and their parts; `sorting/rulings-notes.md` |
| T26 | `sorting/rulings-a.md` |
| T27 | `sorting/rulings-b.md` |
| T29 | `sorting/guidance-engine.md` |
| T30 | `sorting/guidance-buildings.md` |
| T31 | `sorting/guidance-programs.md` |
| T32 | `sorting/guidance-research.md` |
| T37 | `sorting/measurements-a.md` |
| T38 | `sorting/measurements-b.md` |
| T39 | `sorting/measurements-c.md` |
| T40 | `sorting/records.md` |
| T41 | `sorting/settings.md` |

No two overlap, measured 2026-12-22 (a script): each row's patterns were run over every path `git ls-files` gives, a `CLAUDE.md` in every folder
that has none, and each list named here, and no path matched more than one row. A task that finds it must change a file outside its row
writes that down for the task that owns it, or for T78 or T79, and does not change it.

The other documentation tasks each name what they wait for. Of the compiled tasks T53, T55, T56, T100 and, once filed,
`taught-map-data` and `taught-settings` wait on nothing.

## Every requirement and its tasks

The ids stand here and in each task's section, not on the task lines: the spec lint takes a feature's ids from `spec.md` alone, and this spec's
requirements stand in its parts.

| requirement | tasks |
|---|---|
| FR-001 two phases | the order of `tasks.md`; the section on priority above |
| FR-002 deleting in a documentation tree | T51 (built by S1513), used by T59 |
| FR-003 nothing lost | every section's "Not lost"; the comparisons of T25, T42, T43, T73, T74; T78, T79 for what the sweeps cut |
| FR-004 comments | T15, T16, T17 |
| FR-005 secrets file | T19, T52 |
| FR-006 permits file | T52 |
| FR-007 leftovers | T52 |
| FR-008 `.clones` | T53 |
| FR-009 legacy maps | T100, T54, draft `readers-legacy` |
| FR-010 Makefile | T55 |
| FR-011 `map-data/` | T56, T57, drafts `taught-map-data`, `readers-map-data` |
| FR-012 the scripts' Markdown | T58 |
| FR-013 scripts reviewed | T23, T24, T59, T60, T61 |
| FR-014 sweep | T01 to T08, T75, T78, T79 |
| FR-015 new `CLAUDE.md` files | T02, T07, T08, T75 |
| FR-016 its reader | T09 to T14, T76 |
| FR-017 the modes' names | T01 to T08, T15 to T18, T20 to T22, T62, T64 |
| FR-018 rulings | T25 to T27, T42, T43, T63, T64, T73 |
| FR-019 true size, maps' mark | T28, T42, T43 |
| FR-020 guidance | T29 to T32, T44 to T46, T65, T66, T74, T80 |
| FR-021 its reader | T33 to T36 |
| FR-022 records | T37 to T40, T47 to T50, T67 to T69 |
| FR-023 `.settings/` | T41, T70, drafts `taught-settings`, `settings-moved` |
| FR-024 lists | T41, T71 |
| FR-025 agents | T20 to T22, T72 |
| FR-026 dot files | T19, T41, T52, T67 |
| FR-027 links | T100, T54, T57, T70, T71, the five drafts |
| SC-001 to SC-008 | T77, each first by the tasks that bring it about |

## Task sections

### T54 (the legacy maps to `pool/legacy/`, behind a link)

- **Serves**: FR-027, FR-009.
- **What changes**: `git mv legacy-hand-authored-pool pool/legacy`, and the checked-in link at the old path. With it only what the move breaks: relative
  links in the moved notes, one folder deeper, and the three rows of the size baseline that name them. No code: that is T100's, before this.
- **The untracked renders, by the session in `/diagram`** (`steps/legacy.md`, T100's): not handed in until `steps/legacy-sums.txt` shows all 39 copied and
  matching, since the landing removes the originals from `/diagram`. After it the copies go to `pool/legacy/` and are compared again.
- **Done**: `l7r-gate pool list` before and after gives the same maps of the same kinds (SC-004; the path it prints may be either until the readers
  change), and all 39 renders match at `pool/legacy/`.

### T58 (the builders' instructions to `docs/instructions/`)

- **Serves**: FR-012.
- **What changes**: each `.md` of `scripts/container/`, `builder/` kept as a folder; `rust/gate/crates/task_brief/src/builder_brief.rs`, `rust/gate/crates/land_carry/src/carry/overlap.rs`, `scripts/container/setup-dev-env.sh` and the page sessions' launcher read the new place.
- **Not lost**: that a change of these files is read as code by the plan's checks, since builders run on them: `docs/instructions/` joins `.claude/` and `scripts/` in that rule (`rust/gate/crates/plan/src/plan/checklist.rs`).
- **An open feature's branch**: as T57, for this task's old paths; found on 2026-12-22: 489 T10, 498 T15, 499 T63, 501 T14, 501 T81, and the spec of 457 (no tasks yet).
- **Done**: each kind of brief builds from the new place, whole, and the brief builder's tests pass, a comparison with one built before being a signal to read; no Markdown but `CLAUDE.md` is left under `scripts/`.

### T61 (`closed-before-375.txt` goes)

- **Serves**: FR-013.
- **What changes**: the reader asks whether the feature stands in 498's closed folder; the writer, the list, and what else names it go.
- **Waits on another feature**: 498 T13, THE MOVE, open today. A wait clause takes this feature's tasks alone, so the coordinator sets it on the queue entry; a builder that finds no closed folder on `develop` stops and says so.
- **Done**: a test that a feature closed before the report existed is not refused, and an open one still is.

### T64 (the research pages)

- **Serves**: FR-017, FR-018.
- **What changes**: the `.html` pages of `research/` that name a mode or point into `docs/gm-rulings/`, `research/assets/site.js`, and the pages under `docs/generated/`, made again by their targets; the facts T42 and T43 left for a page, each stated there with a pointer to the dated rulings file that holds the words.
- **Not lost**: quotations and citations, untouched; the record's own checks and `make record` are run on each page changed.

### T80 (guidance a program names: pop-ups and usage)

- **Serves**: FR-020.
- **What changes**: `modals`, `modals-particular`, `usage` and `migration-plan`, with their parts, and any other of the folder the sorting marks, by the passed sorting, each with the program that names it, in one landing: the constant, the message, the test, the bundle's list, the comments.
- **What waits**: as in T44.
- **Not lost**: as T44, his words among them. A reading that feeds an agent's bundle still feeds it every passage it reads today that the sorting keeps; the bundle before and after is compared, each difference read.
- **Done**: each program runs on the new path, and the old file is gone. The copies in the three modal agents are written again by `make agent-sync`.
- **Named by a walk**: `docs_mechanism.rs` holds `usage.md` and `migration-plan.md` in its list and reads the parts beside them; the list and the parts move together, or leave it if the passage is dead.
- **A passage to correct**: `usage/part-1.md` is headed "roughly to scale" over the true-size ruling.

### T69 (`docs/records/` goes)

- **Serves**: FR-022.
- **What changes**: by `sorting/records.md`: the files that a string in code names, with the string; the messages of `parity.rs` and `scripts/sync-with-main.sh` as T40's verdict on the map has it; `docs/CLAUDE.md`; the folder.
- **Done**: the folder is gone, and SC-002's grep for it is clean.

### T71 (the lists beside their tools)

- **Serves**: FR-024, FR-027.
- **What changes**: by `sorting/settings.md`, each list out of `.settings/`, where the whole-folder move put it. The link `docs/settings` goes last, once `git
  grep` finds no live reader of it. `gm-attribution-baseline.jsonl` goes with the code that reads it. `coverage-exempt.json` is feature 500's T72, open today: this task takes the folder's last step after it, or carries that deletion out if it is still there. The files FR-024 names elsewhere, and the templates of `.tooling/`, go or move as T41's verdicts say; rows of the size baseline whose files are within the bar go.
- **Not lost**: the baselines' rows, which only shrink; the hand-in's leave to prune them, by their new paths.
- **An open feature's branch**: as T57, for this task's old paths; found on 2026-12-22: 444 T24, 444 T34, 444 T43, 478 T01, 489 T07, 490 T97, 497 T88, 499 T83, 500 T51, 500 T72, 501 T65, 501 T86.
- **Done**: each check passes on the tree and its tests pass, the red fixtures among them; each moved list is shown to be read at its new path (an exception it allows passes, one it does not allow is refused), and the folder is gone.

### T74 (`docs/guidance/` goes)

- **Serves**: FR-003, FR-020.
- **What changes**: what is left there, by now the indexes; each line of the sortings compared with the tree; the pointers left in comments, documents and agent files.
- **Not lost**: as T73, for the GM's words quoted in the guidance.
- **Done**: SC-003 for the guidance, and no file left in the folder.

### T77 (the criteria checked)

- **Serves**: SC-001 to SC-008.
- **What it does**: `readings/criteria.md`, a section a criterion: the command run and what it gave. US3's sample: ten entries and ten rules (GUESS, the spec's) drawn by a script. SC-005's measure over three whole days after the split.
- **Done**: each criterion met, or a task filed for what fails it.

### T76 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the reader's findings, counted by kind, each with the line and what the tree shows
2. **The population and the share sampled.** every file T75 changed or added, whole
3. **What it must run before.** the criteria's check, T77
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>
