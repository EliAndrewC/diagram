# Feature work and the subagent-check TDD procedure - part 2 of 4

Part 2 of [feature-work.md](../feature-work.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Regressions and defects: the full rule

<!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.three_exits -->
**FIXING IT IS THE EXIT.** The three ways out of a regression are not a menu (GM 2026-08-23): FIX is the expected outcome, REVERT requires a WRITTEN impossibility investigation rather than a preference, and a waiver is the round arbiter's to grant, asked for only after a fix has genuinely been attempted. A session that has found a path forward takes it. The investigation says what was measured, what was tried, why each attempt failed, and why the approaches left are exhausted or unreasonable.

<!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.regression_blocks -->
<!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.baseline_measured -->
<!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.older_failure_apart -->
**NO KNOWN REGRESSIONS - and nothing merges to main carrying one** (NON-NEGOTIABLE, GM 2026-08-17, `F503/rulings-2026-08-17.md`, "NO KNOWN REGRESSIONS - and nothing merges to main carrying one (2026-08-17)"). Work is not done while a known regression exists, and nothing lands that carries one: two separate bars, and work routinely clears the first and fails the second:

- **A regression is measured, not remembered.** It is anything that passed before your change and fails after it - a test, a pool artifact, a cohort seed, a rate. Take the baseline on unmodified code in a **detached worktree** (`git worktree add --detach /tmp/base HEAD`), never by stashing - a stash mutates the tree under any review agent currently reading it. **And check each failure the baseline worktree reports against your own tree before calling it pre-existing**: a fresh worktree carries no GITIGNORED artifacts, so tests that read them fail there for reasons that have nothing to do with the code. The reverse is the dangerous half - the same gap can make a test pass ONLY in the worktree, hiding a real regression from the moment the baseline is taken.
- **Pre-existing failures are NOT regressions** - they do not block your push, and that distinction is exactly why the baseline is mandatory. They are NOT left alone either: one you find is fixed or filed as the next rule says. The old wording here - "they stay ledgered and are not fixed under someone else's feature" - was struck by the GM on 2026-10-01 (`F503/rulings-2026-10-01.md`, "Pre-existing failures are NOT regressions (2026-10-01)"), after it led a session to escalate a bug it had already traced instead of fixing it.
<!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.difference_stands -->
<!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.ported_check_works -->
- **A differing output is not a regression** (the GM 2026-11-18, `F449/request.md`, "2026-11-18, exactness again"). A port or change whose bytes, pixels, wording or order differ from what it replaces regresses nothing while everything works - its tests pass, it does its job for its callers, its research claims hold, a drawn output passes its checks, and a ported check still does its job (its red fixtures still fail, the sheets it passed still pass; a verdict that changes because a bug was fixed, in the check or in the engine, is expected, its expected result changed and named). Each step's known defects are fixed, in every copy that still lives, before the next step's port (the GM 2026-11-18, `F449/request.md`, "2026-11-18, exactness again"). A review, a check or the round arbiter that holds work to byte-for-byte agreement is applying a standard the project does not have; a differential's difference is a signal to read, not a refusal. Reproducibility (the same code and seed, the same output) and integrity hashes are not this standard and stay.
- **None of these excuses one**: it is small; it is "only" a cohort seed or a fixture; you documented it (a ledger entry tracks a regression, it does not permit one); the change fixes more than it breaks; or the residue "ROTATED" because a re-roll moved which seeds fail. On rotation specifically - where per-seed comparison survives, a check that passed on a seed and now fails is a regression; where the re-roll makes per-seed comparison meaningless, the pass RATE must not drop **and** every newly-failing check must be individually diagnosed.
- **Three exits only: fix it, revert it, or get the round arbiter's waiver** (`make arbiter-ask` - feature 379) for that specific regression. If you cannot fix it, say so - the work stays committed in your tree, **unfiled and unpushed**, the written investigation with it. That redirects the session and does not end it: go on with the parts it does not block. Neither `make file-staged` nor `sync-with-main.sh done` is run on a regressed state; committing inside your own tree is still fine and correct (mid-task work is sacred).

<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.fixed_here -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.filed_same_turn -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.known_first -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.redesign_deferred -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.cost_is_no_reason_to_leave -->
<!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.wrong_outcome -->
**FIX DEFECTS WHERE YOU FIND THEM - bugs before new code** (NON-NEGOTIABLE, GM 2026-08-17, `F503/rulings-2026-08-17.md`, "FIX DEFECTS WHERE YOU FIND THEM - bugs before new code (2026-08-17)"). Known bugs are fixed before new code is written. A defect in the code being worked on is fixed there, with its test, whatever caused it. One that needs other files or another review round, or that is an edge case, is filed as a task in the same turn (the practice since the GM's question of 2026-12-05, `F503/rulings-2026-12-05/part-1.md`, RN-073). None is left unsaid. A small one is not dropped because its fix costs a builder's time: it is kept on record, whole, until it is fixed or no longer needed (the GM 2026-12-23, `F516/request.md`, RN-245). In the code being worked on the **only** exception is a fix that would change the architecture (a stage reordering, a new subsystem, a placement engine rewritten) - "this would take a while" is not one - and deferring one is a deliverable rather than a shrug: it carries the MEASUREMENT that establishes the defect, the mechanism, and an implementation sketch. **A defect is a wrong outcome, never a difference** (feature 449 T196; the GM 2026-11-19, `F449/request.md`, "2026-11-19, the tolerance rule, and not fixing what is not wrong"): a map that reads wrong, a research finding contradicted, a check that passes bad work or refuses good work, a tool that crashes, hangs or answers wrongly - not a difference from what was expected, from the Python or from a convention's wording, nor a gap no reader of the map would see. A claim the code does not literally match where the behavior is fine is fixed by restating the claim.

- **Do NOT reach for the regression rule's "pre-existing failures stay ledgered."** That clause is about what BLOCKS a push. This one is about what you owe a defect you have actually seen. A pre-existing failure you never touched does not stop you shipping; one you found is fixed or filed.
- **Most of these arrive from the review subagents**, which are pointed at a DELTA and reliably find things outside it - that is an independent reviewer working, not scope creep. Same for a defect a diagnostic surfaces or a number that proves wrong while you were measuring something else; a comment describing code that no longer exists is corrected as words, as a claim is restated.
- **The why is compounding** (the GM's own reasoning): the point of these generators is to expand them onto a foundation whose behavior is known-good. Every defect left in place is one the next tier inherits and builds over, entangled by then with work that assumed it. Keeping the floor level is what lets the building get taller.
- **Record a fix that FAILED, at the point of change.** A cheap wrong lever that measurably did nothing saves the next session from pulling it again.

## Measured, enforced, escalated (feature 375)

The GM, 2026-10-10, `F375/request.md`, "Feature 375 - the GM's request". Feature 372's waves
105-111 cost about 120 dispatches for a dozen rows, the time going to loops, not fixes; feature 375 built each fix into the
tooling. **Measured**: a hook writes every tool call to the feature's event log, and `make feature-report F=NNN WRITE=1` turns
it into where the time went - every feature closes with one. **Decide, then check**: a task's decisions carry a verdict before
its checks run (`make decide`); a page is frozen while its checks run; a round's own edits go in once. **Owed by what changed**:
a pop-up's checks are triaged against the blocks that moved; a procedure claim is owed by its own line. **Escalated without
stopping**: a tripwire (a third round, a block that comes back, two red gates, checks out of proportion to the change) owes the
`round-arbiter` one binding ruling - continue, accept or process fault - in place of the GM's waiver. A ruling stays in the
arbiter's log; it reaches the GM only as a `for_gm` question that escalation-check keeps, the one door to him (feature 432,
the GM 2026-10-26) - `make gm-review` lists his kept questions, `make gm-answered` closes one he answered. The full record: `F375`.
A ruling's `tooling_fix` is made, not lost (feature 379, the GM 2026-10-10, `F379/request.md`, "Feature 379 - the GM's request"): it is an open item that holds every `make tick` and the closing check until `make
arbiter-fix-done` (what was built, its test), which stays in the arbiter's log, or, for an overhaul of a process, `make
arbiter-fix-declined`, a question for the GM owed escalation-check (feature 432) - never a feature filed. A fix built in `rust/`
inside the task being landed (which `make land-tooling` refuses) takes `LANDING=<the task> FILES="<the fix's files>"`: pending on
that task, and done where the task's hand-in ticks it (451 T182, 486 T16); a landing settles no fix.

## Review subagents

<!-- PROCESS: REVIEW_OWED_ON_OCCASION.change_detected -->
**Review checks run on their OCCASION, in the background, never per task (GM 2026-08-26; feature 294, GM 2026-10-01)** - the GM looking at the map is the faster reviewer of a change that moves things under rules already judged; a check runs when what it judges is new or changed (an element new to a map, a glyph redrawn or re-placed, a map new to the pool, a declared occasion). Doctrine and the ledger in [`docs/process/reviews.md`](../reviews.md). Every pass is a row in [`review-ledger/`](../../../.tooling/logs/review-ledger/) - verdict, what it caught that the author missed, and what it missed that the GM then saw - so "is it pulling its weight" is a total, not an impression.

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.judgment_on_opus -->
<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->
**Every subagent check runs on the TIER its file pins - a model and an effort - whatever the session runs on** (GM 2026-09-07, `F503/rulings-2026-09-07.md`, "Every subagent check runs on the tier its file pins (2026-09-07)"; GM 2026-09-19, feature 251: tiered by model and effort, judgment on Opus, the mechanical parts moved into scripts). `.settings/agent-models.json` holds the table, `make agent-model` lists and sets it, and `make static` fails on a file that omits either key, inherits, or disagrees with it. A downgrade stands only after SEEDED-FAULT runs - the new tier re-run on recorded checks with known findings (`scripts/gates/l7r-gate.sh measure model-trial`), **three runs a leg** (GM 2026-09-21). The count is the correction feature 260 left behind rather than made: 260 replaced the bar for whether a check may READ LESS, because "it reports the same findings" asks two open-ended reports to agree and no pair of runs ever does. The seeded-fault rule is not broken that way - its target is fixed in advance, which is the same structural fix - but it was written "a run", singular, while feature 256 measured that ONE run of a judging agent is not a stable oracle (both legs of most pairs caught what the other missed, and `spec-fidelity` was left unsettled pending *"a three-samples-a-leg run"*). A single run invites a downgrade on variance, in either direction, and nothing catches a review agent that has quietly started under-calling. Three is 256's own number, inherited rather than measured; measuring where the verdicts stop moving would mean re-running 251's cases three a leg across several agents, and is a feature rather than this line. On 2026-09-19, before the count was written down, Sonnet for `record-format` and `source-reader` and medium effort for later `spec-fidelity` rounds each missed a recorded finding and went back up, while `quote-check` and `escalation-check` held at medium; the follow-up runs then put `record-format` on Opus at medium (every finding hit at about two thirds of the cost) and confirmed the rest (`research.md` R7). Later `spec-fidelity` rounds are routed by `review_round_hooks.rs` to `spec-fidelity-verify`, the same review on a shorter contract, and are refused first when a success criterion was left as it was while the requirement it cites was rewritten, and told of lines that still carry an old value (`make stale-terms F=<n>`, feature 253 - a cheap net with a narrow, measured reach: it sees a value left behind, not a sentence made false). An ad-hoc agent is dispatched with an explicit `model` - `sonnet` to read, fetch, translate or extract, `opus` for anything that judges, `haiku` only for a plain description of a page (it misread a table's columns where sonnet did not) - and never with none: the census (`make agent-census`) found 72 ad-hoc runs with no model, 62 of them on Fable.

<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file -->
<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused -->
**What every dispatch of a check shares lives in its agent file (GM 2026-10-17, feature 383 amendment 6).** Only a subagent's system prompt - a defined agent's file - is reused across launches: its first message, which holds the
instruction files and the launch prompt, has no cache breakpoint, so anything in it that is not identical as a whole is written
to the cache fresh (383 research R16) (1.25x the input rate at the 5-minute tier
subagents get; a read is 0.1x). Measured over 1,395 runs of 2026-10-10..17 (`make subagent-cache`, research R13 of 383): a
defined agent dispatched minutes after another of its type writes ~2.5-3.5k tokens fresh on its first call - its prompt and the
harness's environment block - and reads its agent file from the cache; `spec-fidelity`, keeping the instruction files, wrote
~25.8k fresh even back to back, and the ad-hoc triage agents ~29.2k; the modal checks' bundles each repeated the guidelines,
15-17k characters. So: a check dispatched again and again is a DEFINED agent (the claims and modal triage became two); text its
bundles would repeat is in its agent file (`make agent-sync` writes the modal guidelines there, its Rust test
`rust/gate/crates/review_ledger/src/reviews/agent_sync/tests.rs` keeps them in step, feature 449 T136); a bundle carries only its unit (two
bundles of a check shared under 2,000 characters; the test that held them to it, `test_bundle_shared_text.py`, went with the Python
unit tests, feature 449 T78); a prompt repeats nothing of another of its type, wherever it would sit - only the agent file is reused across launches, text placed first in a prompt is not (383 research R16, a proxy capture) - and a wave of 4 or more of one type goes through the `check-wave` workflow, which wakes the session once (383 amendment 7; `agent_prefix_hooks.rs` refuses a 4th hand launch within ten seconds, `workflow_hooks.rs` holds each unit to the Agent guards). A defined agent's file is read when a
session starts: a change to one reaches a session's dispatches after it restarts.

**Review subagents are pre-authorized (GM 2026-07-27).** Claude Code's default system prompt tells a session not to call the Agent tool unless the user asked - a sensible default that nonetheless sits ABOVE CLAUDE.md in the instruction hierarchy, so it silently outranked the mandate to run `settlement-review` before shipping a settlement map, and maps went out unreviewed with nothing warning. The fix is [`docs/instructions/append-system-prompt.md`](../../../docs/instructions/append-system-prompt.md), loaded via `--append-system-prompt` by the `claude()` wrapper that `setup-dev-env.sh` installs into `~/.bashrc`: it lands AFTER that line with the same authority and grants standing authorization for the review agents only. **If a review agent ever gets skipped again, check `type claude` first** - the wrapper is per-container and dies with a rebuild. Since 383 amendment 7 it also authorizes `Workflow` for a wave of 4 or more of the named check jobs, through `check-wave`; broad fan-out, any other `Workflow`, and deep research still need an explicit request.

## Models tried

Load this section when: someone proposes running a review check on a cheaper model, or asks whether one was tried. The GM,
2026-10-17, on finding no record of these trials, `F383/request.md`, "Amendment 3 (2026-10-17, same session)" - so
every trial, either way, is a row here. The method is `scripts/gates/l7r-gate.sh measure model-trial` (a recorded Opus run with known
findings re-run in a scratch clone of its own at the commit it read, three runs a leg); a check moves only when every run finds every known
finding and raises no false alarm. The tier each check runs on is its row of
`.settings/agent-models.json` (`make agent-model`).

| check | tried | when | result | record |
|---|---|---|---|---|
| record-format | Sonnet (the alias at the time), medium and high | 2026-09-19 | missed findings; stays Opus | `F251/research.md` R5, R7 |
| escalation-check | Sonnet, at the agent's pinned effort; four recorded drafts, three runs a tier | 2026-11-26 | cut a question the recorded verdict sent to the GM in 3 of 3 runs, and 2.7 times the tokens and seconds; stays on its pinned tier | `docs/process/GM_ESCALATIONS_FILTERED/measurements/2026-11-26/escalation-levers/m14-results.md` |
| source-reader | Sonnet (the alias at the time), high | 2026-09-19 | missed findings; stays Opus | 251 R5 |
| spec-fidelity-verify | Opus at medium effort | 2026-09-19 | missed findings; stays high | 251 R5 |
| quote-check, escalation-check | Opus at medium effort | 2026-09-19 | held; medium | 251 R5 |
| settlement-review, fix-check | Sonnet (the alias at the time), high | 2026-10 (feature 294 T34) | found the seeded fault 3 of 3; ON SONNET | `F294` |
| spec-fidelity, glyph-check, impl-drift, building-review, modal-form, modal-research, modal-depiction | Sonnet 5.5 | 2026-10-17 | each missed a known finding in all or most runs; stay Opus. Sonnet found two real modal errors Opus had missed | `F383/research.md` R10 |
| spec-fidelity, MODE 4 (the plan review of a task's section) | Sonnet 5.6, medium; three recorded cases | 2026-12-28 | right in 9 of 9 runs, 37% less price; moved to Sonnet by the GM ahead of more cases, as `plan-review` (S2609); one in ten read on Opus too | `docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6/results.md` |
| note-mark-check | Sonnet 5.6, medium and high; one bundle | 2026-12-28 | missed the known gap in 3 of 4 runs; back to Opus (S2610) | the same |
| builder-step-check | Sonnet 5.6, medium and high; eight steps | 2026-12-28 | refused a sound page in 5 of 6 runs; back to Opus (S2610) | the same |
| session-desk | Sonnet 5.6, medium; nine live runs read, none replayed | 2026-12-28 | nothing done wrong, 58% less price; ON SONNET | the same |
| translation-check, intro-check, record-style, source-applicability, size-audit, round-arbiter, source-filter | - | never | on Opus untried | - |
