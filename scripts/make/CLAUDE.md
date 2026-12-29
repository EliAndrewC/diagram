# scripts/make/ - the Makefile's targets, a file a subject

The root `Makefile` includes each file here; `make help` and every tool read them as one. Find a target's file in the table, then read
its recipe there (`grep -n -A12 '^<target>:' scripts/make/<file>`), never the whole set. `arbiter-*` is every target so named.

- A variable that two files use stands in the root `Makefile`, as do the free-text names (`FREE_TEXT`); one that a single file uses
  stands in it.
- A new target goes into its subject's file and that file's row here, unless a `*` covers it (no other row's `*` may match it);
  `make builder-checks` names one no row holds. A new file is a row here and an `include $(MAKE_PARTS)` line,
  or, for targets that are this project's own (the maps', the record's), an `include $(PROJECT_PARTS)` line of `project.mk`.
- A recipe starts a script of the tools as `"$(TOOLS_AT)/scripts/gates/karo-gate.sh"`, never by the tree's own `scripts/`: another project's tree holds
  none (S2834). The project's own files, a script of its own among them, are reached from the tree's top.
<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
<!-- PROCESS: LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in -->
- Each file is a guard file: `make guard-edit FILE=scripts/make/<file> WHY="<why>"` comes before its edit. A target's `##` line
  changed asks nothing more of a builder: the hand-in writes `docs/generated/make-targets.html` again. Outside a pool tree: `make docs`.

| file | what it holds | targets |
|---|---|---|
| `project.mk` | Which of these files are the project's own: `budgets.mk`, `maps.mk`, `record.mk`, `sources.mk`. | |
| `budgets.mk` | The hamlet stages' work budgets: set, changed, accepted, reviewed. | budget-* work-budget* |
| `gate.mk` | The whole gate and what it runs: make done, make static, make quick, make verify, the push's conditions. | _doc-checks _quick _reference builder-status bypass-audit ci-status diff-run doc-checks done engine-key fresh-tally gated-check guard idle-tests page-check preflight quick rust-tooling static verify verify-wait |
| `rust.mk` | The Rust crates' tests, lint, format and compile checks, and what a crate's split would save. | counters-inert crate-* format lint-* rust-changed rust-compiles rust-recheck rust-test test-times under-load |
| `switches.mk` | The iteration switches and the validation tiers' settings; the agents' models; the hourly step-back turned off and on. | _switch agent-model builders-set claims-clean claims-report-only port-* research-deferred research-open step-back-* switches tiers |
| `maps.mk` | The maps drawn, rolled and read back. | building-programs cohort cohort-* compound hamlet map maps maps-moved notes-census pack-audit page-lit picture-diff placement-stages pool-index pool-index-if-stale render-sync seeds sheet-render |
| `upkeep.mk` | The disk, the backups, the generated pages, the repository's settings and state. | agent-sync audit audits backup cache-clean disk-* docs docs-audit git-settings help land-tooling scratch-sweep state-* step-back use-feature |
| `record.mk` | The research record: its checks, claims, pages and wording. | apply-edits canon citations footnote-census fragment-move glossary money-* notes open-questions page-session question-sizes quote-verbatim record record-* research-claim research-claims research-claims-move reserve size-table source-tags-contract style-prepass translation-owed |
| `files.mk` | The files work is written in: lines printed or added, an old value or a word searched for. | append lines stale-terms word-origin |
| `hooks.mk` | The guards: their messages, permits, log, timings and cost. | call-cost context-ok guard-* guards hook-output hookbench hooks-changed |
| `hooks-test.mk` | The hook suites' run, one recipe. | hooks-test |
| `measure.mk` | The measurements: time, tokens, builds, builders. | agent-census bug-origins builder-context builder-turns builders-table busy-spend callgrind census check-changes coordinator-handover cover-builds events-refile figures fix-yield fixup-* holder-peaks how-sure measure-compare pace pace-* parts-sweep passed-over phase-read pool-count pre-review-figures process-changes prompt-head reads review-yield sampler sampler-* screen-drawn screen-turns session-turns settled slot-tell slow-run spent split-count split-rename standard-change subagent-cache task-progress task-time task-time-turns-and-tokens tasks-landed test-starts throttle-spend tier-counts token-spend tool-* tree-idle trial-* trials usage-fill wave-report week-usage where-time |
| `tasks.mk` | The tasks and features: filed, started, moved, ticked, set down. | accept approach-withdraw check-closed claim feature-report filing-labels found-* impl-check open-features research-backlog section-sha set-down task-add task-files task-move task-start task-tag task-unstart task-withdraw tick tunables |
| `plans.mk` | The plan sections and their review, the round arbiter, the procedures. | arbiter-* archive-split decide hand-fix plan-* procedure-* request-split speed-aims |
| `lane.mk` | The landing lane: its runner, watchdog, holds, repairs, and the landing. | land land-batch land-stop lane-* repair-moot status-line watchdog watchdog-* |
| `trees.mk` | The builder trees: taken, released, moved; a project added to the container; the running build of the tools. | builder-tree builder-tree-* builder-trees layout-* paperwork-* project-add running-build |
| `builders.mk` | A builder's brief, hand-in, steps and restarts. | builder-brief builder-done builder-step-judged builder-steps builder-steps-cost builders-start restart-* run-stop work-price |
| `queue.mk` | The builder queue and pool: order, holds, pauses, the next builder. | builder-next designate feature-rank lane open-tasks pool-hold pool-pause pool-resume pool-run prioritize queue |
| `tiers.mk` | The tiers between staging and main: checks, reviews, carries, filings. | carry carry-stacked check-tier develop-fix file-* promotion-mend tier-carry tier-findings tier-review tiers-init |
| `reviews.mk` | The reviewers' bundles, verdicts, waits and costs. | check-bundle coverage-* dispatch-dropped ledger-owed modal-* note-mark note-marks review-accept review-census review-cost review-discharge review-fixed review-paired-gate review-verdict reviewer-calibration wait-reply |
| `gm.mk` | What waits on the GM, what the session owes, and the GM's corrections and complaints. | complaint complaint-* complaints desk gm-* owe owed owed-done promise-ruled question-day question-miss question-misses quiet-job spec-cycle stop-pass wait-for |
| `process.mk` | The process decisions and the research claims in code: owed, bundled, checked; the decision quizzes and self-assessments. | claims-backfill claims-backfill-sections claims-bundle claims-carry claims-checked claims-coverage claims-known claims-owed claims-refingerprint claims-rekey claims-report claims-triage claims-triaged decision-quiz past-cases process-cite process-format-bundle process-format-owed process-history-gaps process-looks process-owed process-refs process-rule process-untested-fold rule-history self-* |
| `sources.mk` | The research sources: archive, downloads, searches, access. | access-tags archive archive-find archive-inbox archive-sources attempts cite-uncited download-add downloads-* research-search semantic-* source-outcome source-pages sources-* uncited |
| `builder-checks.mk` | The first tier: a builder's checks in its own tree. | builder-checks comment-form-fix |
