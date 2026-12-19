# The list: every rule ruled enforced, units a to c

Load this file when: you look for what holds a rule of those units once its text is deleted (feature 496 T07; spec FR-002).
[The list's head file](../list.md) says how it was made, what its short names mean and what it leaves out.

## Unit a, Principle VI and the Development Workflow

| id | the rule | what enforces it |
|---|---|---|
| VI-01 | code is not landed as done without a green gate | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen"; a builder's stop before its work is finished is held by `BUILDER_STOPS_READY_TO_LAND` |
| VI-03 | the gate for code is `make done` at the root, run whole | `GATE_RUNS_WHOLE_SUITE`: "A gate is run whole, never a subset of it before the gate"; the Makefile's `done` |
| VI-04 | nothing runs outside make | `EVERYTHING_RUNS_THROUGH_MAKE`: "Every engine run, check and tool is started through its `make` target" |
| VI-05 | 100% line coverage on everything, not a target and not opt-in (GM 2026-09-02) | `COVERAGE_FLOOR_FULL`: "The whole gate does not finish green below 100% line coverage"; the `rust cover` step of `scripts/gates/static-run.sh` |
| VI-09 | at the port switch's `rust-only`, `make done` runs `make seeds`: the failing-seed list, and fresh seeds of each field form | the Makefile's `done`, whose phases are `static format seeds` at `rust-only`, and its `seeds`, which "refuses while any fails" |
| VI-10 | a map's change is reviewed, by the check its occasion owes and not by its author, before it ships | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`, its second part |
| VI-13a | the canonical hamlet is Inashiro | `TIERS` in `rust/gate/crates/pool/src/maps.rs`: the hamlets row's `reference: "inashiro"`, the map `make maps` draws first |
| VI-15 | `make maps` picks its scope and verbosity from how the last run went; `SCOPE=reference` or `all` says otherwise | `rust/gate/crates/pool/src/maps.rs`, which does it; its header gives the three cases |
| VI-18 | skipping the reference step costs a written reason, kept with its date, target and commit (GM 2026-08-24) | the Makefile's `done`, where `REF_OK` writes to the bypass log; `GUARD_ESCAPE_STATES_REASON`: "a reason of at least two words and eight characters". At `rust-only` the step is skipped for every run, with no reason asked |
| VI-20a | the gate re-checks the whole pool, so narrow defaults are safe: the Mode A pool | `rust/mode_a/src/pool_sweep.rs`, one of that crate's tests, under the gate's `rust cover` |
| VI-24 | a stage's counted work is held to a budget derived on paper: a first budget and a raise need SOUND, a change the GM's words, and a push with engine code is held to it | the Makefile's `budget-set`, `budget-change` and `work-budget-review`, the last run by `scripts/sync-with-main.sh`, which refuses the push |
| VI-27 | history is never rewritten: no squash, rebase, amend or force push (GM 2026-08-25) | `HISTORY_NEVER_REWRITTEN`: "No session rewrites git history or force-pushes"; `rust/guard/src/guards/repo_safety_hooks.rs`, with no escape |
| DW-03 | a feature's number comes from `make claim`, under one lock, from the session's tree and never `/diagram` itself | `rust/gate/crates/author/src/claim.rs`: it reads every place a claim can exist under the lock, and refuses a run from the mirror |
| DW-06 | each owed map review runs before the map ships, one unit to an agent | `REVIEW_OWED_ON_OCCASION`; `REVIEW_ONE_UNIT_PER_DISPATCH`: "one naming more is refused before the agent starts". The `review_owed.py` the text names is deleted; `l7r-gate reviews owed` replaced it |
| DW-08 | a code change is complete only when `make done` is green over its parts, every failure reported at once | `PUSH_NEEDS_GREEN_GATE`; the Makefile's `done` (hook suites, static, format, seeds or the reference map) and `scripts/gates/static-run.sh` |
| DW-09 | nothing in that list is run bare | `EVERYTHING_RUNS_THROUGH_MAKE`; `rust/guard/src/guards/make_only_hooks.rs` |
| DW-16 | every review pass is a row in the review ledger | `CHECK_PASS_OWES_LEDGER_ROW`: "the push refuses until each has its row" |
| DW-19a | a test that runs the tooling runs only when the tooling changed | `HOOK_SUITES_RUN_BY_CHANGE`: "a change that touches no guard's dependency runs none of their suites"; a crate's kept green result stands while its inputs do (`rust/gate/crates/rustc/src/rustc.rs`, 449 T93) |
| DW-26a | a shipped map nothing changed is served, not rolled again | `rust/gate/crates/pool/src/cache.rs`, which `make map` runs through, printing `CACHED` or `REGENERATED` with why; `docs/guidance/engine/cache.md` |
| DW-32a | no unmeasured figure in a plan section or a spec | `PLAN_LINTED_BEFORE_REVIEW`: "a figure with no label" is a finding; `SPEC_LINTED_BEFORE_REVIEW`: "an unkeyed figure" is. Both hold that a figure is labeled or keyed, not that the measurement was made |
| DW-33a | a full gate is not run again with nothing changed since the last | `EXPENSIVE_RUN_NOT_REPEATED`: "A second full gate with no engine edit and no commit between is refused once" |
| DW-39 | `make done FULL=1` also audits the bypass log | the Makefile's `done`, which at `FULL` runs `bypass-audit` and stops where it fails. Added by T07 |

## Unit b, Principles X and XVIII and the Technical Standards

| id | the rule | what enforces it |
|---|---|---|
| X-01a | the lint passes on all production code | the `rust lint` step of `scripts/gates/static-run.sh` (clippy, warnings refused), `all` and `pedantic` denied by `[workspace.lints.clippy]` in `rust/Cargo.toml`. A red lint fails `make done`; the correctness tier only reports it |
| X-01c | an exception to any lint says why | `allow_attributes_without_reason`, denied in `rust/Cargo.toml`'s `[workspace.lints.clippy]` and in the manifests of `rust/guard` and `rust/phases`. X-12b is its case for a long function. Added by T07 |
| X-02 | the format check passes | the `rust format --check` step of `scripts/gates/static-run.sh`; `RUST_FORMATTED_ON_COMMIT`: "Every commit, in every tree of the repository, formats its staged Rust files as it is made" |
| X-03 | types are strict, every public function's signature typed, new code from its first day | the Rust compiler, which each crate's build, lint and tests run; `rust-tooling.md`'s types row: "dropped, replaced by the compiler" |
| X-05a | 100% line coverage on everything, from the day it lands, with no opt-in (GM 2026-09-02) | `COVERAGE_FLOOR_FULL`: "The whole gate does not finish green below 100% line coverage"; the `rust cover` step. VI-05 is the same rule. The GM's words: see below |
| X-05b | what is measured is derived, never a list someone keeps | `crates` and `find_manifests` in `rust/gate/crates/rustc/src/rustc.rs`: with no crate named, every package under `rust/`. DW-24 is the same thought for tests |
| X-05f | a crate's lines are covered by its own tests, not by another crate's | the `rust cover` step, `rust/gate/crates/rustc/src/rustc/cover.rs`: "100% of a crate's lines by its own tests". Added by T07 |
| X-06a | no crate is used that no manifest declares | cargo, which does not build such a use |
| X-06d | `development-secrets.ini` and files like it stay gitignored | `.gitignore`'s `development-secrets.ini` line, which holds in any directory (`git check-ignore`, 2026-12-18). It holds that name alone; any other secret is TS-11's |
| X-12a | no function past 100 lines (the GM 2026-10-10: "Please go with 100") | clippy's `too_many_lines`, denied in every crate, at the root `clippy.toml`'s 100; `make builder-checks` asks it earlier (`rust/gate/crates/rustc/src/rustc/fn_length.rs`). No live ident holds the decision: `PYTHON_FUNCTION_STATEMENT_CAP` is retired |
| X-12b | a longer function says at its definition why it must stay one body | the same lint with `allow_attributes_without_reason`, also denied: an exception with no reason is refused |
| X-13a | a Rust file past 1,000 raw lines fails the gate and the push, a test file as any other | `FILE_LINE_CAP`: "A source file past the 1,000-line bar fails the gate and the push"; `rust/gate/crates/checks/src/checks/file_scale.rs`, which leaves no test file out. Its guard row still says "a Python file": T09 corrects it |
| X-13d | one ordered dataset may stay large, with `FILE_SIZE_OK: <reason>` of 40 characters in its first 40 lines, and `make audit` lists each | `file_scale.rs` (`MARKER`, `MIN_REASON`, `HEADER_LINES`); the Makefile's `audit`, which runs its `--list` |
| XVIII-01a | a guard whose command stands in `scripts/hooks/`, is linked in `tests/hooks/` or is named in the `hooks-test` recipe has a test suite, or the gate is red (GM 2026-08-24) | the Makefile's `hooks-test`: "GUARD WITHOUT A TEST", and the run fails |
| XVIII-02a | the suites on that roster run in the gate | the Makefile's `done`, whose phases after the static checks are `hooks-test counters-inert`. `HOOK_SUITES_RUN_BY_CHANGE` narrows it: "a change that touches no guard's dependency runs none of their suites" |
| XVIII-05a | a mention of an escape token is no escape | `GUARD_ESCAPE_STATES_REASON`: "a token escapes a guard only where it is used as an escape, never where it is mentioned"; `rust/guard/shared/src/escape.rs`, its test `a_mention_is_not_an_escape` |
| TS-02b | the DejaVu faces, and `resvg`, are installed | `scripts/container/setup-dev-env.sh`, which installs them and tests for each |
| TS-10b | nor are gm-assistant's setting notes, in its main tree | `GM_ASSISTANT_TREE_UNWRITTEN`: "An edit, or a Bash write, in `/host-l7r-repo/gm-assistant`'s main tree is refused" |

## Unit c, Principles XII and XIX

| id | the rule | what enforces it |
|---|---|---|
| XII-08a | a question of how a place was built, farmed or lived in is researched before it is put to the GM (GM 2026-08-18) | `GM_ESCALATIONS_FILTERED`: questions "reach the GM only after an `escalation-check` has filtered them", and that check's test 2 is "Has the research pass actually run, and is the record genuinely silent?". The GM's words stand nowhere else: see below |
| XII-10b | "guess" is kept for a record searched and found silent | on the record's pages: the `quote-check` agent lists a labeled GUESS with neither a citation nor an absence note as `GUESS-UNNOTED`, and `RECORD_CHECKS_OWED_BY_WORDS` has the push refuse a unit whose check has no answer |
| XII-12a | every decision about how a map is rendered is recorded and says which class it is: in the engine and the Mode A procedures | `RESEARCH_CLAIMS_CHECKED`: each unit "carries a research claim for each decision it makes; the claims' coverage gates"; `claims coverage --rust` in `scripts/gates/static-run.sh` |
| XII-15a | every research finding names its sources (GM 2026-08-27) | the `quote-check` agent lists "the assertions that carry NO footnote and rest on something outside the record"; owed at the push |
| XII-15e | an AI-generated encyclopedia or summary is never a citable source | the build refuses a cited URL on `research/blocked-domains.json` (`record/blocked.rs`); `rust/guard/src/guards/blocked_fetch_hooks.rs` refuses the fetch. A site not yet on the list is the GM's to add |
| XII-15f | a web-search summary is a pointer to sources, never a source | with XII-20a, by the same check |
| XII-17a | a citation is a footnote at the assertion with the key, its link and the passage quoted verbatim (GM 2026-09-06) | `make quote-verbatim` matches the passage on the page, and `quote-check` gives VERBATIM, DIFFERS or NOT-ON-PAGE; owed at the push |
| XII-17b | one footnote for each assertion, several in a sentence that makes several | `quote-check`, as XII-15a |
| XII-17c | the check confirms, before the entry lands, that the quotation is on the page and supports its assertion | `quote-check`'s SUPPORTS, PARTIAL or DOES-NOT-SUPPORT; owed at the push, `scripts/gates/entry-gate.sh` |
| XII-18a | a source is cited only where the passage backs the assertion and can be read at a public link (GM 2026-09-06) | `quote-check`'s READABLE or NOT-READABLE; owed at the push |
| XII-18f | a grounds note never carries a claim about how a place was built, farmed, planted, governed or lived in, nor a labeled guess about the physical world | `quote-check`'s `GROUNDS-MISUSED`; owed at the push |
| XII-19d | the original is checked on the page, and the translation against it | `make quote-verbatim` matches the original; the `translation-check` agent judges the translation, owed at the push. The constitution names `quote-check` for it, whose contract now says it is not its to judge |
| XII-20a | a source is cited only after it has been read, for what its text says in context (GM 2026-08-27) | the `source-reader` agent (READ, NOT-FOUND or CONTRADICTED), owed at the push on a new or changed note |
| XII-21a | every task says `research: rendering` or `research: physical` when it is made (GM 2026-08-27) | `make task-add` writes the line on every box it files (`rust/gate/crates/task/src/task_add.rs`); a box written by hand is checked by nothing |
| XII-21b | a ticked `physical` task has its boxes ticked: `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed`, `source-applicability confirmed` | `rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, and the tick's own refusal (`rust/gate/crates/task/src/tick/text.rs`) |
| XII-22a | every cited registry entry says what the work is and why it applies | the build: "whose registry entry has no write-up" (`record/site.rs`) |
| XII-22b | the write-up states the source's honest limits | `source-applicability`, which judges the limits; owed at the push on a changed write-up |
| XII-22c | a write-up is written once and derived into every page that cites the work | the build derives it (`works_html` in `rust/gate/crates/research/src/citations.rs`) |
| XII-22e | a note is written once, and the built page carries the notes it cites and their works at its foot | the build numbers and places them (`record/notes.rs`, `record/site_notes.rs`) |
| XII-22f | a pointer to the research names the question's file, never a built page | `RESEARCH_POINTER_NAMES_FRAGMENT`: it "names the source the record's pages are built from ... never a built page" |
| XIX-07b | code a deletion leaves with no caller is refused | `scripts/gates/static-run.sh`: its `rust lint` step runs clippy with `-D warnings`, so `dead_code` is red, and its `rust dead` step names each `pub fn` nothing calls (`rust/gate/crates/rustc/src/rustc.rs`) |
