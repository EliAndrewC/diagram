# PERF_CALL_COUNTS_GATED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "RETIRED (feature 449 T223): the push ran `make perf-review`," (line 4). Cited by no file (plan D12's exception, class (a): its guard's files are gone and its check has no successor).

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 11 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-11: sorted: a make target, no file; counted operations over budget refused is PERF_CALL_COUNTS_GATED's decision, which names work-budget-review.

| guard | what it does | escape |
|---|---|---|
| `make work-budget-review` (push, and `make land` before it) | an ACCEPTED hamlet stage's counted operations at 40 or 80 households (a form's own `sizes`: the polder's 10 and 20) over its accepted figure or twice its budget (444 FR-022), and a pool-sheet stage's (`sheet_stages`) over twice its budget on any sheet, or an accepted one's (`make budget-accept COUNTS=`, 449 T243) over its accepted figure there; counted by the Rust driver's `hamlet --budget` and `--budget polder` and `l7r-mode-a`'s counting build (`caption-counts`, `compound-counts`), each run kept under `.git/work-budget-review/` by the key of what it reads, so a push re-counts only a group whose code or sheets moved (measured 2026-11-19: 0.28 s kept, 1.5 s re-counted on built binaries, 5.6 s after an edit to both crates); an accepted stage no run counts refuses unless named with its reason (`waterward`, which the comb never runs), and a pool-sheet stage with no counter prints UNCOUNTED (`pipeline`, not built yet); nothing to hold on a DIRECT push; seam `CI_WORK_BUDGET_REVIEW`. Its recipe printed "suspended ... T42" and passed every push from feature 444 T39 until 449 T224 (`rust/gate/crates/measure/src/measure/work_budget_review.rs`) | none: no arbiter accept; `make budget-change` with the GM's words |
