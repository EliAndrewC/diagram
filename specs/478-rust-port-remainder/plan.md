# Implementation Plan: the Rust port's remainder - feature 449's open tasks

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; feature 449's `plan.md`, whose task sections these are.

## Summary

A container (`spec.md`): feature 449's three open tasks, moved here on 2026-12-06 so 449 closes. It has no design of its own: each task's plan is the section it carried from 449, moved whole, its headings renumbered to this feature's id and one line added to T01's section, its carried review verdict; nothing else changed. At the move T01's (449 T158's) section and its Approach were filled; T02's and T03's were unfilled stubs. A bare `T<n>` in a section means 449's task of that number; a D-number, FR, SC, phase or `ask:` id such a section names is 449's.

T01's third section, the part B answer `### T158, T197, ... T274 part B (2026-11-22T13:33Z)`, stays with 449: it is one answer shared with 35 ticked 449 tasks, and 449 T158's tick at the move archived it in `specs/449-rust-codebase/archive/plan-done/032-T158-T439.md`, where `make plan-section T=T158 F=449` prints it.

## Task sections


### T01 (Phase 4 S13, the deletion close: `ask:449-phase4-slices` S13 and Q10, and the Python T222 left with no importer, found 2026-11-19)

**Plan review, carried from 449**: CLEAR, spec-fidelity, 2026-11-22 - 449's verdict on this section and its Approach as 449 held them under `### T158`, 16 decisions (14 within, 2 narrowings ruled LEGITIMATE); its row stays at `tasks.T158` in `specs/449-rust-codebase/plan-review.json`. Part B: `make plan-section T=T158 F=449`.

- **Approach**: the repository holds no `.py` outside `specs/` except `scripts/gates/codeid.py`, and no Rust starts a Python script except the seven `content_ids` callers that run it by path (seven, measured 2026-11-22 (the reader search below)), under `ask:449-T062-py-id`'s terms (one process a run, never on a plain Bash call or a plain Edit), both until T247 (`ask:449-T158-codeid`): every other tracked `.py` file is deleted, with the Rust that started the claims tools' Python, ruff, `pyproject.toml` and the lockfiles; each file deleted only after a measured search for its readers, and the claims on the deleted units carried by the claims tool. Each figure below is measured 2026-11-22 (method named beside it).

   **Decisions**:
   - **The readers, file by file** (measured 2026-11-22: a scan of every tracked file outside `specs/`, `research/`, `dev/run-log/`, `dev/bypass-log/` and the pools, for each file's path, its repository-relative path, its dotted module and an `import` of its stem - `/tmp/t158/readers.py` - then each hit read; `git grep` of the Rust crates for `include_str!`, `read_to_string`, `Command::new("python3")` and the paths; the hooks and `tests/hooks/`; and a `grep -r` of `/host-l7r-repo/gm-assistant` for `l7r.diagram`, `l7r/diagram`, the script names, `knobs.json` and `work_counts`, which found only comments about the old namespace package). A reader is code that imports, runs or reads the file; a comment citing it as history is not:
     - `l7r/diagram/interactive/**/*.py` (39 files, 3,525 lines, measured 2026-11-22 (the reader search above)): 2 readers - the claims tool's `.py` units (its 43 claims, below) and `rust/gate/crates/registry/src/kinds/tests.rs`, the lockstep test holding the Rust table equal to the Python classes; a lockstep test retires with its Python (`specs/449-rust-codebase/engine-plan.md`), so it went and the table's counts and modal-file test stay. Deleted. The directory itself is NOT deleted: its `assets/` (glossary, modals, choices, siblings: about 3,000 files, measured 2026-11-22 (git ls-files)) is read by the gate's crates, and its two `CLAUDE.md` files are repointed to the Rust.
     - `l7r/diagram/work_counts.py` (38 lines, measured 2026-11-22 (the reader search above)): 0 readers (comments in `rust/mode_a/src/work_counts.rs` and `docs/work-budget-rubric.md` only). Deleted.
     - `l7r/diagram/knobs.json`: 3 readers - `rust/gate/crates/registry/src/conditions.rs` (`KNOBS_FILE`, `knob_table`, `knobs`), `rust/gate/crates/bundle/src/record/bundle/depiction.rs` (the depiction bundle's knobs note) and `rust/phases/src/driver.rs`'s field-stage knob order. KEPT: the task line's "no reader found" did not hold at this tree.
     - `l7r/diagram/__init__.py` (27 lines, measured 2026-11-22 (the reader search above)): 0 readers (`task/src/plan_hold.rs` walks for any `__init__.py` and works with none). Deleted. `l7r/diagram/tools/__init__.py` (8): 0 readers. Deleted.
     - `l7r/diagram/tools/claims.py` (689), `scripts/bundle_door.py` (121), `scripts/record/claims_context.py` (208), `claims_counters.py` (170), `claims_scope.py` (165), `claims_stale.py` (81), `scripts/record/tunables.py` (115): 1 reader, the Rust claims crate, through `core`'s `record::bundle::door::Runner` (`python3 scripts/bundle_door.py`, eleven verbs) - and `seam.rs` asked `claims_read_units` on every `make land` scope split whatever the seam held, so deleting the Python alone would have broken the landing. The Rust's `.py` half went first (below), leaving 0 readers; then deleted.
     - `scripts/gates/codeid.py` (442, `split_ids` with it): 7 readers, each running it for a `.py` file's docstring-blind id or a pair's comparison - `core/src/codeid.rs` (`content_ids`), `tree/src/delta.rs`, `stamp.rs` and `exempt.rs`, `cohort/src/cohort.rs`'s counter-only pairs, `measure/src/preflight.rs`, `task/src/wording.rs`'s `same_pairs` - and `plan/src/plan/engine_edit/tests.rs` and `claims/carry/tests.rs` pin the docstring-blind id. KEPT under the round arbiter's `continue` ruling `ask:449-T158-codeid` (T158 lands with the file kept; the file and its seven Rust callers go together in T247): moving `content_ids` to a blob id was measured 2026-11-22 (`make rust-test` on each crate) to fail two `plan` tests, one `task` test and one `claims` test, and the plan and task crates are 451 T141's builder's, mid-edit at this tree; so the file and every caller go together in T247, filed for after 451 T141 lands, and this task's edit of those callers was undone.
     - `scripts/measure/dead_closure.py` (356 lines, measured 2026-11-22 (the reader search above)): 1 reader, `make dead-closure`, which nothing calls (0 callers in the Makefile, scripts, hooks or crates); the script read `l7r/`, `pool/` and the legacy pool's Python, none left. Deleted with its target. Its rule on Rust code is held by the compiler's `dead_code` lint, refused in `make static`'s `rust lint`, and for a `pub` item nothing calls by `l7r-gate rust dead` (`rust/gate/crates/rustc/src/rustc.rs`'s `dead_public`, tested in `rustc/tests.rs`), the row `dev/rust-tooling.md` carries.
     - `pyproject.toml` (62), `requirements.txt` (13), `requirements-dev.txt` (42), `requirements.in` (4), `requirements-dev.in` (14): readers `scripts/container/setup-dev-env.sh` (the pip install and its two checks, removed), `make quick` and `make static`'s `ruff check` (removed), `checks/documents/docs_mechanism.rs` (reads `pyproject.toml` for a `fail_under` key; an absent file reads as empty, so it holds), `land/src/replay_owing.rs` (copies the file from an OLD commit for the old side; unaffected) and `scripts/land-tooling.sh`'s lint (only on a `.py` file named, so dormant). Deleted. shapely and scipy went with `requirements.txt`: 0 importers (no `.py` is left). The premise the arbiter set (`ask:449-T158-codeid` item 3), measured 2026-11-22 (`grep -n '^import\|^from'` of `scripts/gates/codeid.py`, and `git show HEAD:` of each of the five files grepped for `coverage`): the kept `codeid.py` imports only the standard library at its top (`ast`, `copy`, `hashlib`, `json`, `os`, `pathlib`, `re`, `subprocess`, `sys`), and its one other import, `coverage` inside `--missing` (run by `tree/src/exempt.rs`, a T247 caller), was pinned by none of the five (0 hits each), so deleting them takes nothing it needs; `claims_wait.rs`'s `ruffed` is rechecked in T247, where the last `.py` goes.
     - `l7r-gate cohort fresh-seed`: 0 callers, measured 2026-11-22 (the reader search above), (its one, the make probe, deleted by T230): the verb, `Repo::fresh_seed`, `FRESH_BASE`/`FRESH_SPAN` and their tests deleted.
     - the make-only guard's `ENTRY_SCRIPT` pattern for the deleted `hamletgen/__main__.py`: deleted with its two cases, measured 2026-11-22 (the reader search above) (`make_only_hooks/tests.rs`, `tests/hooks/test-make-only-hooks.sh`).
     - `l7r/diagram/CLAUDE.md`'s `switches.py` row: deleted (no such file).
   - **The claims** (`ask:449-phase4-slices` Q10, `ask:449-T148-claims`): 43 claims sat on `interactive/` units (`choices.py` 10, `classes/_base.py` 18, `conditions.py` 14, `sources.py` 1), every one `NONE` research (plumbing), their code ported by T149 and T144 into the `registry` and `research` gate crates, which the claims walk prunes. `dev/claims-ports.json` maps each unit to its Rust item (`by: 449 T158`), and `make claims-rekey` dropped all 43 as `ask:449-T148-claims` rules for a NONE claim ported into a tooling crate: measured 2026-11-22 (`make claims-rekey`: "0 carried ... 43 dropped"; `dev/claims-index.json` 3,323 rows to 3,280, 0 rows on a `.py` unit, measured 2026-11-22 (a `json` count)). No claim citing research was on a deleted unit, so no new ask.
   - **The Rust's `.py` half** removed with the Python: the claims crate's door and every `.py` branch (`scope.rs` and its `Reader`, `bundle.rs`'s `py_context`, `counters.rs`, `seam.rs` - the land's scope split now owns a finding in a changed `rust/` file and leaves any other, measured 2026-11-22 (`make rust-test CRATE=rust/gate/crates/claims`, 156 passed, its `a_landing_answers_for_its_own_findings` holding a changed `rust/` file's DRIFTED as the landing's own and a changed doc's MISLABELED left), `stale.rs`, `triage.rs`, `tunables.rs`, `ports.rs`'s merge-base texts) and `core`'s `record::bundle::door`. The messages that named the deleted Python packages now name where the kinds live (`owed`'s `MODAL_DIRS`: the two `assets/modals/` directories; `bundle`'s check-bundle refusal: the registry's `kinds.rs`), and `Registry::package`, read only by the deleted lockstep test, is gone.
   - **The push's refusal of an unported `.py` claim** (`carry::unported`, T166) can no longer fire: it read the merge base's `.py` units through the deleted Python, and no `.py` unit is left to claim on. Measured before the cut 2026-11-22 (the merge base's `dev/claims-index.json` read with `json`): its 43 `.py::` rows are each mapped under `ports`, none unmatched, so this landing loses no claim the refusal would have held.
   - **The search's one exclusion, `specs/`**, searched apart, measured 2026-11-22 (grep of the 55 `specs/*/measurements*.json` for every deleted name, `ruff`, shapely and scipy): three hits, all records of past runs and none a command `make figures` re-runs against a deleted file - feature 261's `grep` of `greenery.py` at the pre-329 skill path (dead since 329), feature 444's one-off shapely run and feature 449's cProfile note.
   - **Left, and why**: three ruff callers fire only on a `.py` path that is not a deleted file, and the only tracked `.py` files left are `codeid.py` and the frozen `specs/` scripts, which none of the three is handed, so they are dormant, not wrong: `land/src/land/claims_wait.rs`'s `ruffed` (the land crate is 451 T94's and T141's builders'), `scripts/land-tooling.sh`'s lint and `make_only_hooks.rs`'s landing lint (both already silent without ruff), and `ruffed` returns None where ruff fails (its own doc), so a missing ruff leaves a gate-formatted file uncommitted, never a wrong commit. The land crate's `cheap.rs` `stage_seam` and `walk_py` walk `l7r/` for a `.py` `def stage_*` and now always find none, measured 2026-11-22 (`find l7r -name '*.py'` in the working tree: 0): dead, not wrong, in the land crate 451 T94's and T141's builders hold, so named for T247. The constitution's ruff, `pyproject.toml` and `make dead-closure` text is a constitution amendment, not this task's.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the deletions and the Rust's `.py` half | the crates' tests (`make rust-test` on each crate touched) | no engine output changes: no generator read any deleted file | none | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** The repository holds no `.py` outside `specs/` except `scripts/gates/codeid.py`, and no Rust starts a Python script except the seven `content_ids` callers that run it by path (seven, measured 2026-11-22 (the reader search above)), under `ask:449-T062-py-id`'s terms (one process a run, never on a plain Bash call or a plain Edit), both until T247 (`ask:449-T158-codeid`): no lockfile to install, no ruff, and no Rust that starts the claims tools' Python.
2. **The constraints.** FR-001 and FR-001b (Rust only; the Python and its tooling deleted), `ask:449-phase4-slices` S13 and Q10 (claims re-keyed by the tool at the cut), `ask:449-T148-claims` (a NONE claim ported into a tooling crate is dropped), the lockstep rule as T180 restated it (a lockstep test retires with its Python).
3. **Where each comes from.** G: the GM 2026-11-10 ("Yes delete everything except that group, please."); R: the arbiter rulings above; O: the reader search and the claims counts above.
4. **Do they describe the world here?** Measured 2026-11-22 by the reader search (method above): `knobs.json` was found read and kept, the rest found unread once the Rust's `.py` half went.
5. **The order.** After T222 and T230; the claims re-keyed after the `l7r/` Python was deleted and before the claims Python was (the rekey ran with the door still present); the claims and code-id Rust before their Python. T235, T240, T241, T243 and T246 read "lands before T158" and are open at this tree: the landing waits on them, which the session orders.
6. **The exits.** Green: the crates' tests, `make quick`, `make hooks-test` and `make closing-checks T=T158 F=449`; `make claims-report` with no claim on a deleted unit. The exits asserting no `.py` at all and no Rust starting Python are T247's, the deletion close for those two (`ask:449-T158-codeid`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `git ls-files '*.py'` lists only `specs/` files and `scripts/gates/codeid.py` (kept until T247, `ask:449-T158-codeid`), and `git grep` of `rust/`, `scripts/`, `tests/hooks/` and the Makefile finds no path that runs or reads a deleted file, and no Rust that starts Python but the seven `content_ids` callers of `codeid.py` (seven, measured 2026-11-22 (the reader search above)).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.

**Performance work?** No - a deletion; it removes the claims tools' Python start.


### T02 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T02 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T03 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T03 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T04 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T04 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


### T05 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T05 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

