# `tools/` - which command answers a question about a map

An index alone: no tool stands in this folder. Each is Rust, run by its `make` target from the repository root;
`docs/generated/make-targets.html` lists each target's arguments. An engine entry point run
bare is rewritten to the target that wraps it, or refused where none does; a bare `cargo` is refused
(`rust/guard/command_rules/src/guards/make_only_hooks.rs`).

| you are asking | run | its code |
|---|---|---|
| does a building or compound sheet break a rule of geometry, or hold too much empty space? | `make pack-audit ARGS=<svg>` | `rust/building_maps/src/audit/`; a new check goes in `registry.rs` |
| does every pool sheet pass the checks its tier owes? | `make rust-test CRATE=rust/building_maps` | `rust/building_maps/src/pool_sweep.rs` |
| does the whole pool draw and pass? | `make maps` | `rust/gate/crates/pool/src/maps.rs` |
| what must each building type have? | `make building-programs`, which writes the tables of `map-data/buildings/programs/magistracies.md` | `rust/building_maps/src/programs.rs` |
| how large is everything on a plan, in feet? | `make size-table PLAN=<svg>` | `rust/building_maps/src/size_table.rs` |
| what does a hand sheet look like with its captions placed? | `make sheet-render SHEET=<svg> OUT=<png>` | `rust/building_maps/src/labels/hand_sheet/`, the placer `rust/building_maps/src/caption_place/` |
| what are a map's counts, for its `.notes.md`? | `make notes-census` | `rust/building_maps/src/census.rs` |
| one kind lit on a page: which other kinds' pixels changed? | `make page-lit MAP=<html> CLASS="<key>"`; `VECTOR=1` zooms in past the picture | `rust/building_maps/src/diagnostics/page_lit.rs`, `rust/browser/src/lit.rs` |
| two renders: how much differs, where, and whose ink? | `make picture-diff A=<render> B=<render>` | `rust/building_maps/src/diagnostics/picture_diff.rs` |
| a hamlet fixed: does the fix hold on many seeds? | `make cohort N=<seeds> SEED=<the first>`; `make seeds` for fresh seeds and those known to fail | `rust/phases/src/driver/check.rs`, `seeds.rs` |
| what did a hamlet look like after each placement stage? | the frozen page `docs/generated/placement-stages-frozen/hamlet-placement.html` | none: the engine that drew it is gone |
| how much work does a stage do, against its budget? | `make work-budget` (a hamlet), `make budget-sheets` (a sheet) | `rust/phases/src/counts.rs`, `rust/building_maps/src/work_counts.rs` |
| which of the engine's research claims are owed a check, and what did the checks find? | `make claims-owed`, `make claims-report` | `rust/gate/crates/claims/` |
| how many footnotes in each section of the record have no source (the ABSENT column)? | `make footnote-census` | `rust/gate/crates/research/` |
| how has the gate been used, and what does a target cost? | `make audit`; `scripts/gates/l7r-gate.sh measure gatecost <target>` | `rust/gate/crates/measure/` |

Built rather than asked, and checked with `CHECK=1`: `make glossary`, `make record` (the research site) and `make source-tags-contract`,
all in `rust/gate/crates/research/`.

A module's opening comment says why it is there: read it before extending one. Whether a new tool prints the right thing is question 10 of
[`docs/process/map-work-checklist.md`](../../docs/process/map-work-checklist.md).

## The rule these share: a diagnostic observes, it never restates

<!-- PROCESS: DIAGNOSTIC_OBSERVES_NEVER_RESTATES.real_answer_read -->
A tool reads the engine's own answer and re-implements no rule. One that works a rule out again will in time disagree with the placer, and
then tell you the wrong thing with total confidence.

`make pack-audit` parses the drawn SVG because the drawing is what it judges: a hand sheet has no other record.

## Coverage

<!-- PROCESS: COVERAGE_FLOOR_FULL.every_crate_owes -->
<!-- PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out -->
**Every tool owes 100%, the day it lands** (GM 2026-09-02, `COVERAGE_FLOOR_FULL`: *"A new tool
absolutely should silently owe one hundred percent coverage the day it lands ... For tools, for our settlement
generation, for the automated checks on our hand drawn diagrams, for everything."*): every line of its crate, by its own tests
(`make rust-test`). For a tool that runs a program or a browser, test the arithmetic directly and the rest against a stand-in, as
`rust/browser/` does with its fake Chromium.
