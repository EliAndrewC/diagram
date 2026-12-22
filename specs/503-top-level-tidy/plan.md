# Implementation Plan: 503, the repository tidied

**Branch**: none (each builder's own tree) | **Date**: 2026-12-22 | **Spec**: [`spec.md`](spec.md)

**Input**: `spec.md` (FAITHFUL, 2026-12-22) and `request.md`

## Summary

Documents and comments first, in documentation trees; then what compiles, behind real fixes. Whatever is to be moved or deleted is first
given a verdict, a line an item, in a list under `sorting/`; the lists for the guidance are judged by a reader; the tasks that move and
delete carry the lists out and write in them where each thing went. So the lists are the record FR-003 asks for.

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
  same standing in a feature with a lower number, which is 501's and 502's.
- **What it does not**: a real fix filed without a class, in a feature numbered above this one, stands behind this feature's compiled tasks; and a
  builder whose last work was here is offered more of it first. The policy has no form that says "last", and its words are the GM's to change, so
  none is invented here. Until he rules, the coordinating session can hold the compiled tasks with the levers it has (`make pool-hold`,
  `make prioritize`).
- **Each documentation task** is likewise without a class, so it too stands behind tagged fixes, though it uses no compiling tree.

## Waits a line cannot carry

A wait clause takes this feature's own tasks. These stand on another feature's, so the coordinating session puts them on the queue entry:

- **T61** on 498 T13 (the move of closed features).
- **T71** on 500 T72 (the coverage floor's Python relics), or it takes that deletion over.
- **An entry that joins a decision still to be converted**, on the task of feature 500 that converts it. Feature 500 had none open on 2026-12-22,
  so none can be named yet: T42 to T46 file one task a decision as the sorting names it, with that id or saying there is none.

## What can start at once

T01 to T08, T15 to T27, T29 to T32 and T37 to T41, side by side: no two are given one file to change. The rest of the documentation tasks each name what they
wait for. Of the compiled tasks T51, T53 to T56 and T63 wait on nothing.

## Every requirement and its tasks

The ids stand here and in each task's section, not on the task lines: the spec lint takes a feature's ids from `spec.md` alone, and this spec's
requirements stand in its parts.

| requirement | tasks |
|---|---|
| FR-001 two phases | the order of `tasks.md`; the section on priority above |
| FR-002 deleting in a documentation tree | T51, used by T59 |
| FR-003 nothing lost | every section's "Not lost"; the comparisons of T25, T42, T43, T73, T74 |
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
| FR-014 sweep | T01 to T08, T75 |
| FR-015 new `CLAUDE.md` files | T02, T07, T08, T75 |
| FR-016 its reader | T09 to T14, T76 |
| FR-017 the modes' names | T01 to T08, T15 to T18, T20 to T22, T62, T64 |
| FR-018 rulings | T25 to T27, T42, T43, T63, T64, T73 |
| FR-019 true size, maps' mark | T28, T42, T43 |
| FR-020 guidance | T29 to T32, T44 to T46, T65, T66, T74 |
| FR-021 its reader | T33 to T36 |
| FR-022 records | T37 to T40, T47 to T50, T67 to T69 |
| FR-023 `.settings/` | T41, T70 |
| FR-024 lists | T41, T71 |
| FR-025 agents | T20 to T22, T72 |
| FR-026 dot files | T19, T41, T52, T67 |
| SC-001 to SC-008 | T77, each first by the tasks that bring it about |

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t18.md`
- `plan/02-t19-to-t28.md`
- `plan/03-t29-to-t41.md`
- `plan/04-t42-to-t54.md`
- `plan/05-t55-to-t69.md`
- `plan/06-t70-to-t77.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->
