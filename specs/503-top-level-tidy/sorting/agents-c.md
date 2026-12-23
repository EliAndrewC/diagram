# The agents on specs and process, audited (T22, 2026-12-22)

One line an agent. **Last seen** is the newest of this machine's agent transcripts (kept from 2026-12-12 on, so a count is of those days)
and the passes log (`<git common dir>/check-passes.jsonl`).

**Verdict**: `keep` - what starts it still happens. None of the fifteen is for T72 to delete. **Decisions**: those the file names in a
`PROCESS:` comment; `none exists` where no process decision holds what the agent does, so there is nothing to name yet.

| agent | started by | last seen started | verdict | decisions named | corrected here |
|---|---|---|---|---|---|
| `spec-cycle` | the coordinating session, once for each spec or plan amendment; `coordinator_hooks.rs` refuses the session's own edit and names it | 2026-12-22 (77) | keep | `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`, `FEATURE_FILED_WITH_GM_APPROVAL` (2 rules), `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`, `WHO_MAY_WRITE_WHERE` (2 rules); added: `SPEC_REVIEWED_BEFORE_BUILD`, `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`, `CHECK_PASS_OWES_LEDGER_ROW` | the decisions named; every command, path and rule opens |
| `spec-amend` | `spec-cycle`, at each round | 2026-12-22 (80) | keep | `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`, `SPEC_LINTED_BEFORE_REVIEW.run_before_round`, `FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted`, `WHO_MAY_WRITE_WHERE.spec_commits_own_feature`; added: `STALE_TERMS_SEARCHED` | its description said the coordinating session dispatches it |
| `spec-fidelity` | `spec-cycle` (MODE 2, 4); a builder's plan review (`make decide`, `make plan-delta`, MODE 4); a session with an exception to rule on (MODE 1) | 2026-12-22 (1,267) | keep | `PLAN_REVIEWED_BEFORE_TICK` (2 rules), `SPEC_LINTED_BEFORE_REVIEW.unkeyed_not_reviewable`; added: `SPEC_REVIEWED_BEFORE_BUILD`, `LATER_ROUND_READS_DIFF` | MODE 4's digest of `plan.md`, which the record refuses for a plan split into parts; Python copies kept beside the Rust, of which none is left |
| `spec-fidelity-verify` | `review_round_hooks.rs`, which routes each later `spec-fidelity` round to it | 2026-12-22 (82) | keep | `SPEC_LINTED_BEFORE_REVIEW.unkeyed_not_reviewable`; added: `LATER_ROUND_READS_DIFF` | the kept Python copies |
| `round-arbiter` | a tripwire or a round cap (`make arbiter-bundle`), `make arbiter-ask`, the feature's hour (`make step-back`), the `close-out` workflow | 2026-12-22 (161) | keep | `ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds`, `REVIEWER_CALIBRATION.too_harsh`; added: `.asked_first`, `.fix_held` | two kinds of ask nothing makes any more, on the Python engine's call counts and its band 3 (below); "the GM sees every ruling", which the same file denies; a question for the GM sent to `why` and `what`, which `make arbiter-ruled` refuses; `for_gm`, missing from the reply's form; the kept Python copies |
| `escalation-check` | `escalation_hooks.rs`: a review's findings, or an ask in a final message, held until it has run; a ruling's `for_gm`; a promise to the GM | 2026-12-22 (28) | keep | added: `GM_ESCALATIONS_FILTERED` | its description offered MERGE, where its own form has REWRITE; the kept Python copies. Its line on `docs/gm-rulings.md` is T73's |
| `process-format` | the `close-out` workflow, for a conversion; by hand on what `make process-format-owed` lists | 2026-12-22 (136) | keep | `ROUND_ARBITER_RULES_AT_TRIPWIRE` (2 rules) | the workflow as what dispatches it |
| `process-drift` | the `close-out` workflow, and a session on what `make claims-owed KIND=process` lists | 2026-12-22 (53) | keep | none exists | nothing: every command and path opens |
| `process-assessor` | a session, on `make self-assessment-bundle ROLE=assessor`'s bundle or in a dispute round | never: no decision has a `self-assessment.md` or a run yet | keep: its targets and checks stand, waiting for a first run | added: `ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds` | the decision named |
| `process-measurer` | the same, `ROLE=measurer` | never, for the same reason | keep, likewise | none exists | nothing: every command and path opens |
| `coverage-check` | a session, on `make coverage-bundle`'s bundles | never: all 236 rows of `docs/process/coverage.jsonl` stand UNCOVERED, and it judges the COVERED ones | keep: it starts with the first note marked COVERED | none exists | it said to dispatch every bundle at once, which `agent_prefix_hooks.rs` refuses at the fourth |
| `verdict-apply` | the `close-out` workflow, for each format or drift fix round | 2026-12-22 (91) | keep | none exists, and the file says so (`PROCESS: NONE`) | a scratch file that is gone; the workflow named as what reads its reply |
| `decision-quiz-writer` | a session, on the line `make decision-quiz IDENT=` prints | 2026-12-16 (8) | keep: the close-out dropped the quiz on 2026-12-16 (485 T130), and the procedure keeps it for a run by hand | none exists | the close-out cycle as what waits on its reply |
| `decision-quiz-reader` | the same | 2026-12-16 (23) | keep, likewise | none exists | the same |
| `decision-quiz-grader` | the same | 2026-12-16 (16) | keep, likewise | none exists | the same |

None of the fifteen said "Mode A" or "Mode B".

## The rest of `.claude`

| file | read by | verdict | for T72 |
|---|---|---|---|
| `settings.json` | Claude Code, at each session's start | keep: its eight events all run `scripts/hooks/l7r-hook`, which exists | `claudeMdExcludes` names `/diagram/.clones/*/CLAUDE.md`, and that folder holds no clone any more, only `RESEARCH-CLAIMS.md` and its lock: take the line out. `frontend-design` is switched on, and nothing in the repository's live documents asks for it: ask whether the GM uses it before it goes |
| `issue-watch.json` | `~/.claude/hooks/issue_watch.py`, the user's own tool outside this repository, which acts only where this file stands | keep | nothing |
| `workflows/check-wave.js` | a session, for four or more checks of one type; `agent_waves.rs` holds its shape | keep | nothing: the paths it names open |
| `workflows/close-out.js` | a session, once a converted decision; `close_out_dry.rs` runs it dry | keep | two comments name what is gone: line 10's `closeout-cost.md`, a scratch file, and line 246's `builder_tree/memuse.rs`, retired by 477 T631 as the comment says (its tests stand). Comments alone, the first to cut |

## For T72

- The two entries cut from `round-arbiter.md` were `ask:<NNN>-calls-<commit>` and `ask:perf-band3-...`. The push that raised the first
  left with the Python engine (`PERF_CALL_COUNTS_GATED`, retired), and the file itself said no ask of the second kind arrives.
  The GM's words the first quoted stand in `specs/427-call-volume-refactors/request.md`.
- Nothing to delete: of the fifteen, the three never started wait for a first run of commands that all stand.
