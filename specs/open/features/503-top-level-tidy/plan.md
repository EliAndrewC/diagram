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
`/diagram`), `links/` (two drafts of deletions, not filed). A list past the 20,000-byte bar goes in parts.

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
| `legacy-hand-authored-pool` | T100 | T54, after T100 | T107, after T54 |
| `l7r/diagram` | T102 | T57, after T102 | T108, after T57 |
| `docs/settings` | T101 | T106, after T101 | T70, after T106; T71, after T70 |

- **Filed on 2026-12-25**: T100 before this amendment's review; T101, T102, T106 to T108, and T103 to T105 of the deletions below, after it,
  each with the wait the tables give, and named on the waits of the tasks that follow it.
- **The links** (made where code compiles): `legacy-hand-authored-pool` to `pool/legacy`, `l7r/diagram` to `../map-data`, `docs/settings` to `../.settings`.
- **What a link does not serve** (2026-12-25), each site named in its folder's first task:
  - `git ls-files`, `ls-tree` and `grep` over the old path see one link, and `git show <commit>:<old path>` fails: a check of what
    changed would find nothing and pass;
  - `git add` of a path beyond the link is refused: `make tiers`, `make step-back-off`;
  - what compares a path's text no longer knows the file: the guards that hold `switches.json`, the rules of what counts as code, the
    manifests' `reads`, by which a change picks its tests;
  - `.gitattributes` merges by path: `glossary.json` and `known-seeds.txt`.
  Each fails unseen or stops a daily command, so step 1 comes first.
- **A clean merge needs** git's `merge.directoryRenames=true`, set by `setup-dev-env.sh` and passed by `sync-with-main.sh`. At git's own
  default an added file conflicts (tried 2026-12-25).
- **Waits that go**: T57's on T56, and the low-priority hold on T54 and T57. No task waits on the Makefile's split, now S1813, nor it on
  them: T62, T70 and T108 edit a few of the Makefile's lines, and whichever goes in second puts them where the split has them.
  T56 deletes `knobs.json` wherever it then is.
- **Tasks no link fits**:
  - T53: `.clones/` is untracked and one file of it is wanted, which its task reads at the old place while the new is absent.
  - T58: the Markdown leaves `scripts/container/`, which stays, and a link for each file conflicted.
  - T65, T66, T80, T73, T74, T68, T69: the guidance, rulings and measurements go to many homes, and what is left is deleted.
  - T67: single files, and `review-ledger/`, whose rows every session adds by path under a merge rule by path; they move with their writers.
  - T62 renames code.

## Deletions that go now (FR-002, FR-013, FR-023 to FR-025)

T59 closed on 2026-12-25 with nothing deleted: something that must go with it names every dead script. So what is a deletion alone is
parted from what rewrites code. Each but T72, which compiled, is a documentation task (`docs/tooling`), waits on nothing, T109 excepted, and is not held for low priority.

| task | the deletion alone | what stays compiled, at low priority |
|---|---|---|
| T109 | the file `layout_carry.sh`, the last of five dead scripts, with its folder and its row | nothing: T60, closed, deleted the other four and moved `callgrind.sh` |
| T72 | `entry-drift` and `perf-audit`, with the rows and code that name them: closed, both deleted | nothing left to file: T72 corrected `settings.json` and the workflows too |
| T103 | one finished switch, `land-tier-checks`, and one finished list, `gm-attribution-baseline.jsonl`: closed | T70: the two switches T103 had to leave, `host-io-report-only` and `slot-wait-report-only`; T71: `claims-ports.json` with `claims/ports.rs`, which T103 left to it, and the lists that move |
| T104 | none of the other five finished switches: closed with nothing deleted, each having a site that needs code rewritten | a task a switch: S1772 `hand-in-ref`, S1773 `lane-dispatch`, S1774 `start-base`, S1775 `run-dispatch`, S1776 `hand-in-base`; T70 waits on them |
| T105 | the sixth dead script, `closing-checks.sh` | S1710: the suites that use its target as their example, the static-runs guard's rules on it |

- **The draft `links/scripts-deleted.md` is not filed**: T60, on `develop` since 2026-12-25, deleted four of its five scripts beside the move, and took
  out the calls of the fifth, `layout_carry.sh`. T109 deletes that file once the coordinator's tree and the main checkout both stand on a `develop`
  that holds T60, since a sync begun on the older script calls it after its merge.
- **The draft `links/agents-deleted.md` is not filed**: T72, on `develop` since 2026-12-25, deleted both agents.
- **S1710**, a standalone task, held the sixth script. It now waits on T105 instead of T60, and its title and files are what T105 leaves. T105 is a task
  of this feature, not a standalone one, by the coordinating session's word.
- **T61 stays compiled**: its reader is rewritten to ask the closed folder.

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
- **Not at low priority since 2026-12-25** (FR-001): steps 1 and 2 of the three folders above, and the deletions T103 to T105, which are phase 1.
- **Each documentation task** is likewise without a class, so it too stands behind tagged fixes, though it uses no compiling tree.

## Waits a line cannot carry

A wait clause takes this feature's own tasks. These stand on another feature's, so the coordinating session puts them on the queue entry:

- **T61** on 498 T13 (the move of closed features).
- **T71** on S1059, formerly 500 T72 (the coverage floor's Python relics), or it takes that deletion over.
- **An entry that joins a decision still to be converted**, on the task of feature 500 that converts it. Feature 500 had none open on 2026-12-22,
  so none can be named yet: T42 to T46 and T65, T66 and T80 file one task a decision as the sorting names it, with that id or saying there is none.

## What can start at once

The documentation tasks that could (T01 to T08, T15 to T27, T29 to T32, T37 to T41) are all closed; their table stood here until `87962e8142`.

The other documentation tasks each name what they wait for. Of the compiled tasks T53 and T56 wait on nothing.
T100 to T102 and the deletions T103 to T105 are closed.

## Every requirement and its tasks

The ids stand here and in each task's section, not on the task lines: the spec lint takes a feature's ids from `spec.md` alone, and this spec's
requirements stand in its parts.

| requirement | tasks |
|---|---|
| FR-001 two phases | the order of `tasks.md`; the section on priority above |
| FR-002 deleting in a documentation tree | T51 (built by S1513), T59; used by the deletions above |
| FR-003 nothing lost | every section's "Not lost"; the comparisons of T25, T42, T43, T73, T74; T78, T79 for what the sweeps cut |
| FR-004 comments | T15, T16, T17 |
| FR-005 secrets file | T19, T52 |
| FR-006 permits file | T52 |
| FR-007 leftovers | T52 |
| FR-008 `.clones` | T53 |
| FR-009 legacy maps | T100, T54, T107 |
| FR-010 moved out | none: S1813 |
| FR-011 `map-data/` | T56, T57, T102, T108 |
| FR-012 the scripts' Markdown | T58 |
| FR-013 scripts reviewed | T23, T24, T59, T60, T61, T105, T109, S1710, S1767 |
| FR-014 sweep | T01 to T08, T75, T78, T79 |
| FR-015 new `CLAUDE.md` files | T02, T07, T08, T75 |
| FR-016 its reader | T09 to T14, T76 |
| FR-017 the modes' names | T01 to T08, T15 to T18, T20 to T22, T62, T64 |
| FR-018 rulings | T25 to T27, T42, T43, T63, T64, T73 |
| FR-019 true size, maps' mark | T28, T42, T43 |
| FR-020 guidance | T29 to T32, T44 to T46, T65, T66, T74, T80 |
| FR-021 its reader | T33 to T36 |
| FR-022 records | T37 to T40, T47 to T50, T67 to T69 |
| FR-023 `.settings/` | T41, T70, T101, T103, T104, T106, S1770, S1772 to S1776 |
| FR-024 lists | T41, T71, T103, S1059 |
| FR-025 agents | T20 to T22, T72 |
| FR-026 dot files | T19, T41, T52, T67 |
| FR-027 links | T54, T57, T70, T71, T100 to T102, T106 to T108 |
| SC-001 to SC-013, but SC-005, moved to S1813 | T77, each first by the tasks that bring it about |

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t54-to-t77.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T76 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the reader's findings, counted by kind, each with the line and what the tree shows
2. **The population and the share sampled.** every file T75 changed or added, whole
3. **What it must run before.** the criteria's check, T77
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

<!-- plan-archive: T101 to T101 moved to plan-done.md, 2026-12-26 (feature 375 FR-044) -->
### T101 Approach (repair r725, checklist part A)

1. **The goal, in the world.** Develop is green at every hour, and the promotion is no longer held by the time of day.
2. **The constraints.** The test still fails where a tooling task is charged a part B; the message keeps its time.
3. **Where each comes from.** The first: S1103's rule, `TASK_APPROACH_ANSWERED.tooling_asked_less`. The second: ours, since `make tick` asks a section
   stamped after the charge. The cause: O, the gate's output, `check-4060.log` and `check-4060-develop.log`, both run in that hour.
4. **Do they describe the world here?** Yes: the message in the log names T02 alone, and its only `T01` is the hour.
5. **The order.** At once: the promotion to develop waits on it.
6. **The exits.** Green: the crate's tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/plan"` green, the red test in it with its time in the 01 hour.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** It breaks a check: the correctness tier's test of this crate, on develop and staging alike.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T106 repair r726 (snapshot check-4091 red in rust/gate/crates/land_carry test, develop red there alone: the settings folder moved, and the test's list of reasons did not)

- **The cause.** `every_file_has_a_rule_or_a_reason` walks the files git lists and asks each for a merge rule or a reason that it needs none. Its
  reason for the settings was written for `docs/settings/`; T106 moved the folder to `.settings/` and left a link, which git lists as the file
  `docs/settings`, so neither name was covered: 12 files and the link, measured 2026-12-25 (the red test's own list in `check-4091.log`, counted). T106 changed no code, so its own checks ran no crate's tests.
- **What changes.** In `rust/gate/crates/land_carry/src/carry/keyed/tests/tree.rs` alone: the reason stands for `.settings/`, unchanged in its
  words, and the link has its own, as `legacy-hand-authored-pool` has. The sibling test, that git merges the known-failing seeds as a union, asked
  by the old path alone, which is no longer the file's: it asks by both. No merge rule changes: `.gitattributes` names both since T101.
- **Other sites of the cause.** Every reader that compares a settings path's text asks `l7r_text::settings_dir` (T101), looked through by
  `git grep "settings_dir::"` and `git grep '"docs/settings'` over `rust`. Of the tests that list this repository's own files with `git ls-files`,
  only this file's hold a list of folders. T110 holds the one reader found left, `refs.json`'s.

Questions taken out: Move - the move is built and its questions are answered in T106's own closed file, `specs/open/features/503-top-level-tidy/tasks/closed/F503.T106.md`; this repair moves nothing.

### T106 Approach (repair r726, checklist part A)

1. **The goal, in the world.** Develop is green again, and the promotion goes on.
2. **The constraints.** A new file that no rule merges and no reason names still turns the test red. No settings file gains a merge rule.
3. **Where each comes from.** The first: `UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key`. The second: O, the list's own reason, that two
   decisions of a person's that differ must stop. The cause: O, the gate's output, `check-4091.log` and `check-4091-develop.log`.
4. **Do they describe the world here?** Yes: the log's 13 paths are the 12 files of `.settings/` that no rule merges, and the link, measured 2026-12-25 (the list in `check-4091.log`, counted).
5. **The order.** At once: the promotion to develop waits on it.
6. **The exits.** Green: the crate's tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land_carry"` green, the red test in it.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** It breaks a check: the correctness tier's test of this crate, on develop and staging alike.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
