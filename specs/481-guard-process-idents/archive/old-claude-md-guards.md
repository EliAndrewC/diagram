# The guards' record: its archived text (feature 481)

This file keeps the text of the guards' record (`docs/guards.md`, split into `docs/guards/` by 481 T01) that describes the
record itself or covers no decision of this feature, so it stands nowhere else once its part is removed (spec FR-010; plan D19).
It is a dated record, read as history: what it says of other files was true when the record held it. Its relative links are
rewritten for this `archive/` folder.

## The record's title and opening note (lines 1-10 of `docs/guards.md`; moved by 481 T05, plan D17)

# The guards: what is enforced, where, and why

*Project reference, split out of [`../CLAUDE.md`](../../../CLAUDE.md) so it is loaded on demand rather
than in every session's context. CLAUDE.md keeps the one-row-per-guard table; this file is the
full record - the rule, the mechanism, the measurement that motivated it and the GM's ruling - and
the doctrine for writing a guard.*

**Load this file when:** a guard blocked or rewrote a command and its message did not settle the
question, you are adding or changing a guard, or you are auditing what the guards cost
(`make audit`). The economics of the whole set are in [`efficiency-tooling.md`](../../../docs/efficiency-tooling.md).

## The old root CLAUDE.md's guard table: its heading, its note, the rows covering no decision, and what the root said of the guards (lines 216-221 and 290-299 of `docs/guards.md`, and the rows named below; moved by 481 T16, plan D19)

Read at 5657917e50 from `docs/guards/10-old-claude-md.md` to `12-old-claude-md.md`. Every other row of this table stands verbatim in the `history.md` of the ident or idents of the decision it covers under `dev/process/`. The rows here cover no decision standing at that commit, each sorted by 481 T16: line 9 of part 10 (sorted: phase_source_hooks.rs cites no ident and no ident standing is the phase-source rule); line 10 of part 10 (sorted: the parked stages' hold cites no ident and no ident standing is it); line 11 of part 10 (sorted: new_file_hooks.rs cites no ident and no ident standing is the reserved-prefix rule); line 12 of part 10 (sorted: blocked_fetch_hooks.rs cites no ident; the blocked-domain list is no decision standing (ARCHIVE_READ_BEFORE_WEB is archive_first_hooks.rs's)); line 9 of part 12 (sorted: budget_change_hooks.rs cites no ident and none standing is the work-budget change rule); line 12 of part 12 (sorted: a make target; no ident standing is the inert-counter rule); line 13 of part 12 (sorted: a make target; no ident standing is the derivation's form); line 14 of part 12 (sorted: a make land step; no ident standing is the 444 phase checklist); line 15 of part 12 (sorted: a make target; no ident standing is the rust-tooling row rule); line 16 of part 12 (sorted: a make land step; no ident standing is the changed scripts' tooling tests (HOOK_SUITES_RUN_BY_CHANGE is the hook suites')). Line 1 of part 11 (the context cap) and line 6 of part 12 (the disk sweep), sorted here by T16 before T15 wrote their knob idents, were moved on by 481 T25 to the `history.md` of BUILDER_CONTEXT_CAP and DISK_SWEPT_BY_AGE.

### The guard table of the root CLAUDE.md, in full

(moved VERBATIM from the root CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the root keeps one line per rule and an index)

| guard | what it does | escape |
|---|---|---|
| `phase_source_hooks.rs` | while a phase task (`phase: <stage>` in its block) is started and unticked, a read of that stage's old code - its module's package, the modules its counters name, the block's `old-code:` globs, recorded by `make task-start` - is refused with the stage's derivation to write from (feature 444, the GM 2026-10-30: "we are not trying to re-implement the same algorithms"); so is a search (the Grep tool, grep, rg, ag, git grep, a find running one) whose path reaches a held file, unless its flags leave the file out - the refusal names those flags (T204); `make phase-read` and a git listing of names or counts are not reads (T204); the derivation named is the block's `derivation:` line (or the one its prose cites) only where that file exists, else none (T204); `make phase-read FILE= WHY=` opens one file for ten minutes | `PHASE_SOURCE_OK` |
| `phase_source_hooks.rs` (the parked stages) + `make task-start` + `make set-down` | THE PARKED STAGES WAIT FOR THE GM (feature 449 T244; the GM 2026-11-21, `docs/gm-rulings.md`, "Stop before homesteads, and talk first": "When you get to the point where you have ported everything else and then we're ready to go back to homesteads, then don't actually proceed"): a write moving a stage `rust/parked/src/` holds (homesteads, track, appurtenances, law, ways, read from the tree) into `rust/phases/src/` - a Write, an Edit, a MultiEdit, or a shell write the tree walk finds (`git mv`, `mv`, `cp`, a redirect) - or declaring one in `rust/phases/src/lib.rs` is refused, as is `make task-start` of a task whose line opens `phase: <a parked stage>` (`rust/gate/crates/task/src/task_start.rs`, before the performance-first check); every refusal prints the ruling, its date and the escape. The words of a `GM_RESUMED=` on a shell call must stand in a message the GM wrote this session (the approval line's test). A stage resumed at its task's start is recorded in `<git common dir>/parked-resumed.jsonl` and held no longer. The set-down guard never names a held stage's task as the next or a free slot's; with only those open it names the ruling and `make set-down`, which takes that stop under the usage cap with no arbiter ruling, the row and reply naming the ruling (`set_down.rs`). Shared reader: `rust/guard/shared/src/parked.rs` | `GM_RESUMED="<the GM's words resuming it>"`, recorded in the guard log (`parked-stage`) |
| `new_file_hooks.rs` | a new glossary file or registry entry written without a reserved prefix is refused with `make reserve KIND=glossary\|registry KEY=<k>`, which allocates under a host-wide lock so parallel queues never collide | `RESERVE_OK` |
| `blocked_fetch_hooks.rs` | a WebFetch, a shell fetch or a make fetch target aimed at a domain on `research/blocked-domains.json` is refused (feature 312; the GM, 2026-10-02); every other WebFetch or shell fetch is an attempt on the clone's log, with its earlier attempts and any archived copy as context | none, deliberately: a domain leaves the list only by the GM's edit |
| `budget_change_hooks.rs` | `make budget-change` and `make budget-program` only with `WORDS=` the GM wrote in this session, three words or more, checked as an `**Approved**:` line is (`hm_approval`); `make budget-set` takes a stage's FIRST budget only from a SOUND MODE BUDGET verdict and refuses a budgeted one; `dev/work-budget.json` is a guard file, every change logged with its words in `dev/work-budget-changes.jsonl` (feature 443 T03, FR-005) | none: the GM's words are the way through |
| `make counters-inert` (in `make done`) | a seed rolled with the work counters and under `python -O` must give identical manifests and refusals, so a counter can never change a map (feature 443 FR-004) | none |
| `make work-budget-bundle MODE=budget` | a derivation holding a fenced block of Python, a path under `l7r/` or a figure of today's counts (the judge stays blind to today's code, FR-008); one with no `## Contract`; one short of the derivation template's fields - each factor's scope, value, reason and worst case, every standard cheaper algorithm considered (`.specify/templates/derivation.md`; feature 443 T13, the GM 2026-10-28) | none |
| `make land` - a 444 phase | a feature-444 task with a `phase: <stage>` line lands only with `phases/<stage>.md` holding every box of `.specify/templates/phase-checklist.md`, each ticked (feature 443 T06, FR-010) | none |
| `make rust-tooling` (in `make hooks-test`) | a tracked file that reads Python's syntax tree or `.py` files, or a Makefile recipe running a Python-only tool, with no row in `dev/rust-tooling.md` saying what it becomes in the Rust phases (feature 443 T07, FR-011) | none: add the row |
| `make land` - scripts | a delta that changes `scripts/**/*.py` or a tooling test, and is no gate machinery, runs the tooling test files naming each changed script (a `scripts/record/` delta of 446 T02 ran none and broke a test on main, 2026-10-28) | none |

#### What the root CLAUDE.md said of the guards, as of 2026-12-04

(moved VERBATIM from the root CLAUDE.md by feature 470 T101)

Every escape states a reason of two words or more, and every firing is recorded (`make audit`,
`make guard-log GUARD=<name>`). A guard that can produce the compliant command produces it; a refusal
is for a destructive action or a decision only the session can supply. When you add one: match
invocations, not mentions; check the escape first; prove it fires by deleting it and watching a test
go red.

## The knob table's heading and note (lines 300-307 of `docs/guards.md`, part 13's lines 1-8; moved by 481 T15, plan D18)

Each row of the table under it went verbatim to the `decision.md` of the ident of the decision its knob serves (`dev/process/<IDENT>/`, under `## Its knobs`), and each constant it names cites that ident by `PROCESS:`, its value a `values` entry of the ident's `ident.json`.

## The knob table (451 plan D14)

When retuning a guard's or the gate's threshold, or adding one, read this. Each knob is labeled at its constant too; `make
tunables` does not walk the tooling crates (its walk skips them on purpose: claims are the engine's), so this table is where the
tooling's knobs are listed. It holds the four knobs of 451's `data-model.md` and every module-level numeric constant of `rust/guard`
and `rust/gate` whose comment labels it GUESS and names feature 451 (`dev/measurements/2026-12-01/472-t01-close/knobs.py` lists
them, 472 T01 (d)); a knob added under 451's rules gets a row. A GUESS is a knob to move on its data, never a target to defend.
Paths are under `rust/guard/src/` (guard), `rust/guard/shared/src/` (shared) and `rust/gate/crates/` (gate).
