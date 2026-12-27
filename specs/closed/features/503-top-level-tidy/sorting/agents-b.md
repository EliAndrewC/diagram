# The agents on maps and on the builders' work, audited (T21, 2026-12-22)

One line an agent. **Last seen** is the later of the review ledger and its passes log (`docs/records/review-ledger/`,
`<git common dir>/check-passes.jsonl`), this machine's agent transcripts (kept from 2026-12-12 on) and the lane's own log. Map work is
on hold (the `map-work` switch, off since 2026-12-17), so a map check not seen since then says nothing against it (FR-025).

**Verdict**: `keep` - what starts it still happens; `T72` - what started it is gone, for T72 to delete. **Decisions**: those the file
names in a `PROCESS:` comment; `none exists` where no process decision holds what the agent does, so there is nothing to name yet.

| agent | started by | last seen started | verdict | decisions named | corrected here |
|---|---|---|---|---|---|
| `building-review` | `l7r-gate reviews owed`: a sheet new to the pool, or a declared `layout-revised:` or `new-program:` | 2026-11-23 | keep | `REVIEW_OWED_ON_OCCASION` (2 rules), `REVIEW_ONE_UNIT_PER_DISPATCH`, `REVIEW_ON_GREEN_GATE` | mode words; `/diagram` called a mirror; the grounding entries it sent to are research pages |
| `glyph-check` | the same: an element new to a map or sheet or redrawn, or a declared `glyph-redrawn:` or `placement-changed:`; due on the feature's hour | 2026-12-01 | keep | the same three, `GLYPH_CHECK_HOURLY` | mode words; a deleted make target |
| `settlement-review` | the same: a map new to the pool, or a declared `new-form:` or `new-tier:` | 2026-11-03 | keep | as `building-review` | mode words; pages that are gone (`towns.html`, `cities/*.html`); `.compound.json`, which no settlement has; where the snapshots stand |
| `size-audit` | the same: a sized kind new to a sheet, or a declared `new-program:` | 2026-11-22 | keep | as `building-review` | mode words; it allowed a glyph inflated for legibility, which the GM's ruling of 2026-07-21 ended |
| `fix-check` | a declared `gm-fix:` | 2026-10-02 | keep | `REVIEW_OWED_ON_OCCASION.occasion_declared`, `REVIEW_ONE_UNIT_PER_DISPATCH`, `REVIEW_ON_GREEN_GATE` | a deleted make target; "the clone" |
| `size-exception` | a session proposing a page's own limit in `research/size-limits.json`; `l7r-gate check question-size` refuses one without its verdict | never: no pass is logged and the file holds no limit | keep: the check still asks for it | none exists | nothing: every path and rule opens |
| `impl-drift` | `make claims-owed`, by the coordinating session's claims round | 2026-12-20 | keep | `RESEARCH_CLAIMS_CHECKED` | mode words; Python's docstrings, methods and classes; an old token figure |
| `perf-audit` | nothing: all ten of its `make perf-*` targets are gone with the Python engine | 2026-10-11 | T72 | none live: `PERF_CALL_COUNTS_GATED`, `PERF_BOOKENDS_REQUIRED` and `PERF_AB_QUICK_FIRST` are retired | mode words; its opening already says it is dormant, and the dead method below is left for T72 to compare |
| `work-budget` | a budget being set (`make budget-set`) or a rebuilt stage accepted (`make budget-accept`), on `make work-budget-bundle`'s bundle | 2026-11-22 | keep | none exists; its rubric is `docs/process/work-budget-rubric.md` | counting work "in C or numpy" |
| `restart-review` | the lane's runner, once a run-list task's builders stop past its two restarts | 2026-12-20 | keep | `POOL_TREES_KEPT_BUSY.runner_dispatches` | the decision named |
| `fix-reader` | the `close-out` workflow (`factsRead`), or a session's format round run by hand | 2026-12-22 | keep | none exists, and the file says so (`PROCESS: NONE`) | nothing: every path and command opens |
| `message-check` | `make guard-messages` red on a wording, by a builder or the session | 2026-12-22 | keep | `GUARD_MESSAGE_TERSE.budget_by_kind`, `.review_owed` | the second rule named |
| `close-out-runner` | the `close-out` workflow, once a mechanical step | 2026-12-22 | keep | `COORDINATOR_ONLY_ORCHESTRATES` | nothing: every path and command opens |
| `measure-reader` | a session's own dispatch, for a measurement that edits nothing | 2026-12-22 | keep | none exists | an old size of the root `CLAUDE.md` |
| `builder` | the lane's runner or the session, on `make builder-brief`'s block | 2026-12-22 | keep | `BUILDER_BRIEF_FROM_TOOLING` | an old size of the root `CLAUDE.md`; `common-end.md`, which holds the hand-in and the report |
| `tier-cycle` | the lane's runner, or the session at `lane-dispatch` = `session`, where a batch owes a tier review | 2026-12-09 | keep: the `review-tier` switch stands at `builder` for a trial, and any other value starts it again | `PLAN_REVIEWED_BEFORE_TICK.builder_tier`, `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`, `CHECK_PASS_OWES_LEDGER_ROW` | it said the session alone dispatches it |

## For T72

- `perf-audit` is also read by name in `rust/gate/crates/checks/src/checks/documents/settlement_review_contract.rs` (`READ` and its
  seeded test), `agent_models.rs` beside it, `rust/gate/crates/measure_time/src/measure/task_time/book/cats.rs`,
  `rust/guard/shared/records/src/ledger.rs`, `scripts/container/append-system-prompt.md`, `docs/settings/md-size-baseline.jsonl`,
  `docs/process/audits/agents-research-and-dormant.md` and `agent-standing-orders.md`, `docs/process/feature-work/part-2.md` and
  `docs/guidance/engine/performance/part-2.md`.
- Its text holds one rule its deleted commands did not: a cause is tested by a run with the cause removed, since a profile says where the
  time went and never why. `work-budget` does not say it. The three retired decisions above are where to look for a home first.
