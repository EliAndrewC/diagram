# Implementation Plan: 503, the repository tidied

**Branch**: none (each builder's own tree) | **Date**: 2026-12-22 | **Spec**: [`spec.md`](spec.md)

**Input**: `spec.md` (FAITHFUL, 2026-12-22) and `request.md`

## Summary

Documents and comments first, in documentation trees; then what compiles, behind real fixes. Whatever is to be moved or deleted is first
given a verdict, a line an item, in a list under `sorting/`; the lists for the guidance are judged by a reader; the tasks that move and
delete carry the lists out and write in them where each thing went. So the lists are the record FR-003 asks for. The GM's words that leave a
folder go whole into dated rulings files here, and no decision quotes him (FR-018).

## Technical Context

**Language**: Markdown for the first phase; Rust 1.87.0, shell and make for the second.

**This feature's folders** (made by the first task that writes in each): `sweep/` (what a sweep opened), `readers/` (the two readers' briefs,
written with this plan), `readings/` (verdicts and figures), `sorting/` (a line an item), `steps/` (what the coordinating session runs in
`/diagram`). A list past the 20,000-byte bar goes in parts.

**What a documentation tree hands in today** (`rust/gate/crates/land_hand_in/src/hand_in/light.rs`, `rust/gate/crates/core/src/comment_form/`,
read 2026-12-22): any Markdown file, edited, added, moved or deleted; a Rust file whose comments alone change; whole-line `#` comments of a
shell, make, TOML or YAML file; a decision's `ident.json`, `refs.json` and measurements; the usual kinds of file under
`docs/records/measurements/`. It turns back `.html`, `.gitignore`, `.gitattributes`, other `.json`, a target's help text, and any other
deletion. Each documentation task below was held against that list. The deletion of a Markdown file passes even where a program names it, so
each task that deletes one looks for that itself.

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

The other documentation tasks each name what they wait for. Of the compiled tasks T51 and T53 to T56 wait on nothing.

## Every requirement and its tasks

The ids stand here and in each task's section, not on the task lines: the spec lint takes a feature's ids from `spec.md` alone, and this spec's
requirements stand in its parts.

| requirement | tasks |
|---|---|
| FR-001 two phases | the order of `tasks.md`; the section on priority above |
| FR-002 deleting in a documentation tree | T51, used by T59 |
| FR-003 nothing lost | every section's "Not lost"; the comparisons of T25, T42, T43, T73, T74; T78, T79 for what the sweeps cut |
| FR-004 comments | T15, T16, T17 |
| FR-005 secrets file | T19, T52 |
| FR-006 permits file | T52 |
| FR-007 leftovers | T52 |
| FR-008 `.clones` | T53 |
| FR-009 legacy maps | T54 |
| FR-010 Makefile | T55 |
| FR-011 `map-data/` | T56, T57 |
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
| FR-023 `.settings/` | T41, T70 |
| FR-024 lists | T41, T71 |
| FR-025 agents | T20 to T22, T72 |
| FR-026 dot files | T19, T41, T52, T67 |
| SC-001 to SC-008 | T77, each first by the tasks that bring it about |

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t14.md`
- `plan/02-t15-to-t24.md`
- `plan/03-t25-to-t36.md`
- `plan/04-t37-to-t50.md`
- `plan/05-t51-to-t64.md`
- `plan/06-t65-to-t77.md`
- `plan/07-t83-to-t82.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T85 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T85 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T84 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T84 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T84 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the bytes of each part before and after, and the accounts moved
2. **The population and the share sampled.** six files, every row read
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T86 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T86 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T86 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the rows held and the rows a comment lacks, by file, in sweep/gate-guide.md
2. **The population and the share sampled.** the 6 guide files of five gate crates, 74,926 bytes
3. **What it must run before.** nothing waits for it; it waits for T78, which writes the accounts T07 found missing into the same modules
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

