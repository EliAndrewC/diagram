# Spec-kit hooks and the subagent-check TDD procedure

*Project reference, split out of [`../CLAUDE.md`](../../../CLAUDE.md) so it is loaded on demand rather than in every session's context. CLAUDE.md keeps the short always-on version of these rules and points here for the full spec.*

**Load this file when:** the GM asks for a new rule that a REVIEW SUBAGENT should enforce (settlement-review, building-review), or you need the spec-kit auto-commit hook details.

---

**Subagent-check TDD (REQUIRED procedure for improving review subagents)**: when the GM asks for a new rule that a review subagent (e.g. `building-review`) should enforce, do NOT simply apply the fix and write the rule into the agent. The current artifacts contain the motivating defect - that is the failing test. Procedure:

1. Add only the **general, category-level rule** to the agent definition. Never name the specific instance yet - that would test nothing about whether the check generalizes.
2. Run the agent against the artifact that contains the known defect, unfixed.
3. **If it flags the defect**, the rule generalizes: now fix the artifacts, and only now record the specific instance in the agent definition as a validated example for future runs.
4. **If it misses**, sharpen the general rule and re-run - do not shortcut by naming the instance. Escalation ladder from the first application (2026-07): a trait buried in a checklist gets skimmed; adding a protocol step barely helps; what reliably works is making the agent's **output format demand an enumerated sweep** (a mandatory report section listing every item checked) - models do what the required output structure forces.
5. Record the red/green outcome in the artifact's review log.

**Gotcha (harness behavior)**: agent definitions are snapshotted when the session registers them - mid-session edits to `.claude/agents/*.md` do NOT reach agents launched by type, which silently invalidates the TDD run. When iterating on an agent definition, launch a `general-purpose` agent instructed to Read the definition file and adopt it; the registered type picks up the changes next session.

**Spec-kit hooks**: `.specify/extensions.yml` defines auto-commit hooks before each spec-kit step. Spec-kit work happens inside the session's own worktree (`/diagram/.worktrees/coordinator`; [`worktrees.md`](worktrees.md), "The layout"), where committing is the session's job - the auto-commit hooks may run there. Never run them against the checkout `/diagram` or `/host-l7r-repo`.

---

## The spec-kit doctrine in full

*CLAUDE.md keeps each rule in a line or two; this is the record - the GM's rulings and the
incidents behind them.*

**When to use spec-kit:**

- **Feature work** (a new generator, a new tier, a new tool, a new guard) -> invoke `/speckit-specify` and follow through plan -> tasks -> implement. The Constitution Check section in `.specify/templates/plan-template.md` is the gate that enforces the constitution at plan-time; skipping spec-kit on feature work means skipping that gate.
- **Tweaks and iteration** (wording fixes, regenerating one item, fixing one bug) -> just do the work directly. The constitution still applies, but the formal spec/plan/tasks flow is overkill.
- **Ambiguous cases** -> ask before chain-firing `/speckit-specify`.
- **A FEATURE IS FILED ONLY WITH THE GM'S APPROVAL** (GM 2026-10-10, feature 377: *"I have had problems where past Claude Code sessions have seen that there was work to be done, and then without asking me, filing a [spec-kit] feature for it, and then maybe they told me, but they told me in the middle of like two days worth of scrolling text where there's no way that I would have ever even seen it ... So I think that spec kit features should not be filed without my explicit approval"*). Found work that is not yours to do now is PROPOSED, in the turn's final message where the GM will read it, never only mid-stream; and the proposal prefers extending and reopening the feature the work came from over a new number (the GM, on feature 376: *"I probably would have preferred for the existing feature to be extended and then reopened rather than filing a new feature"*). A feature the GM approves carries `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"` in its `spec.md`: three words or more, the GM's own (a picked `AskUserQuestion` answer is quoted with its question). From feature 377 on, `scripts/hooks/feature-approval-hooks.sh` refuses a `git add` or commit that would stage a NEW feature without it, reading the GM's own messages in the session's transcript (typed prompts, messages sent mid-turn, answers to questions), with no escape; spec-lint's check 6 re-checks the form at the push for a commit the hook could not see (outside a session, or inside a `make` target). A feature to approve is not a reason to stop work: put the proposal in the final message and carry on. Reopening is the GM's preferred path and needs no approval when the session does the work and closes the feature again; what needs it is a reopen that LANDS open (amendment 1, the GM: *"the thing that I want to be asked about before it happens is having the number of features with open work that is not handled increase without my knowledge"*), refused at a session's `sync-with-main.sh done` or `push` for any feature number, by `make speckit-todo`'s own open/closed rule. New features before 377 are never checked.
- **Every task is classified `research: rendering` or `research: physical` when it is created, and a physical task carries its research as checkboxes** - `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed` and `source-applicability confirmed` (the `source-applicability` agent judged each new source BEFORE its numbers, claims or details reached a map or a rule) - that must be ticked before the task is. A rendering task is a map convention with nothing physical behind it (a caption's wrap); a physical task is about how a place was built, farmed, planted or lived in (a house's distance from the paddy). "The record already answers it" ticks the research-pass box WITH the pointer; enforced by `tests/test_task_research_boxes.py` at the gate.
- **Run the chain end-to-end, unattended** (GM 2026-08-15). Spec-kit here is externalized working memory - the same discipline that keeps a handoff to a human from dropping work: break it down, write it down, mark things off only when verified. It is NOT stage-gate ceremony, and the constitution is maintained pragmatically rather than artisanally. When implementing a spec-kit feature, run specify -> plan -> tasks -> implement straight through without pausing for GM approval between stages, answer each stage's own questions yourself, and record every resolved decision in the artifact where it arose.
- **Stop-and-ask calculus** (GM 2026-08-15): interrupt the run ONLY when a wrong guess would be expensive to unwind - an hour-plus of implementation that might be thrown away buys a question first. When a choice is cheap to adjust after the fact, make the call, finish the task, report what was chosen, and offer the adjustment. **A question about how the PROCESS goes - a cap, a waiver, a stuck choice of route - goes to the round arbiter first** (`make arbiter-ask`; about a spec or plan review's round, with `REVIEW=spec|plan`, so an accept stands as that review's verdict - feature 409; a plan question whose SUBJECT names a task (`451-T79-third-plan-round`), or a round's `#T<n>`, is that task's: its section's blocks and its task verdict alone, every other block still owed - 451 T92; feature 379, GM 2026-10-10: *"things should go to the arbiter at the point where they were previously coming to me"*); a question about what to build stays the GM's. Asking beats redoing; redoing beats blocking on trivia. **This covers AMBIGUITY about what is wanted, and nothing else.** Difficulty in delivering something already known to be wanted is governed by constitution **Principle XV (Keep Going)**, and there the answer is to keep working.
- **THE GM STARTS WORK AND LEAVES** (GM 2026-08-23, constitution XV, NON-NEGOTIABLE). Stopping to ask "which of these should I do?" does not cost seconds of their attention - it costs the whole span until they return, and they come back to find the work where they left it. When a path forward exists, TAKE it; if one avenue is blocked, work the parts that are not. The only reason to stop is a genuine belief the thing cannot be done at all. If the options list contains "fix it and make it work", that is the answer and it does not need confirming. Two limits: this is never a license to exceed ordinary authorized work, and persistence means continuing to make PROGRESS, not continuing to make CHANGES - when stuck, the next step is a MEASUREMENT, not another speculative edit.
- **DO THE LITERAL THING; AN EXCEPTION IS NOT YOURS TO APPROVE** (GM 2026-08-24, constitution Principle XVI, NON-NEGOTIABLE). Asked for X, build X - never "X except where Y". This is the exact tension the project's own answer to spec-kit creates: sessions are told to answer their own questions rather than stop constantly, and the failure mode of that instruction is a session quietly resolving a question the GM had already answered. **The resolution is that exceptions are presumed wrong.** If one still looks necessary, an independent Opus subagent decides - given the GM's request VERBATIM - and the honest question to put to it is "am I carving out a case contrary to what I was told?". If it agrees, carry on and raise it with the GM once the implementation WORKS; the GM starts long work and comes back to a finished thing, so a mid-flight question costs them the whole span. The motivating case is a spec that said "farmhouses before lanes EXCEPT the connector and the field spur" when the GM had said "farmhouses before lanes".
- **A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS, BY SOMEONE ELSE** (same principle). Before implementation, hand the finished `spec.md` and the GM's request AS WRITTEN to an independent subagent: does this specify what was asked, and does it add anything that was not? Not the plan - a spec graded against its own plan is being checked for self-consistency, which a wrong spec passes. Adjust and re-review up to **five** times; if the FIFTH round still returns changes, the round arbiter rules before a sixth (feature 379: never the GM first; its `accept` stands as the verdict at the review gate), because that many failures means a persistent misunderstanding another attempt will not find. The cap exists to end an argument going nowhere, NOT to cut off a review still finding new, smaller things each round. **Watch the number**: if features start hitting five, the drafting is the problem, not the cap. **THE CAP COUNTS THE INITIAL REVIEW ONLY** (GM 2026-09-12: *"we should probably clarify the five round cap on reviews. That is intended for the initial creation of the spec ... it is completely fine to go past five rounds because what you're really doing is you're resetting the counter every time you make a change ... once the spec is accepted, then we set the counter to zero the next time that any changes are made mid implementation or later"*): the five rounds are the spec's first acceptance; a spec amended AFTER it was accepted - mid-implementation, because the design changed under measurement, or later - is re-reviewed on a counter reset to zero, five rounds again from the amendment.
- **One constitution for the whole repo, deliberately** (GM 2026-08-15): spec-kit's Constitution Check reads a single file, and the domain separation the project needs already exists in layers - the constitution carries universal principles; each domain's operational doctrine lives in its auto-loading directory CLAUDE.md (the diagram skill's is the exemplar); SKILL.md stays the usage-facing index. A rule that applies to only one domain belongs in that domain's CLAUDE.md, not in a forked constitution.

## The trial form (feature 438)

A TRIAL is a question a measurement answers, asked before any decision to build - "would arrays make the geometry faster?",
"does fewer candidates cut the search's time?". Start one with `make trial SLUG=<slug>`: it claims the number as `make claim`
does and writes a trial brief (`spec.md`, `**Form**: trial`, from `.specify/templates/trial-template.md`) - the question, the
GM's words, the measurement, the trial's own decision rule, the evidence, the time.

- **Measure first.** The brief is not reviewed before the measurement: while the trial runs (its status not `Done`) its pushes
  go through with no fidelity verdict, so its evidence is committed and pushed as it is measured.
- **Review once.** When the evidence is fixed and the status turns `Done`, the brief takes its one review (spec-fidelity,
  MODE 2, on the brief with its evidence) - feature 437's spec, reviewed while its evidence changed beside it, took three
  rounds and a round-arbiter ruling (`specs/437-array-geometry-trial/report-trial.md`).
- **No engine code while running.** A spike is committed, measured and reverted, so a running trial's pushes change nothing
  under `l7r/` on net. A push that does change the engine - a spike that won and lands - owes the brief's verdict first, and
  lands as any engine change does.
- **Its verdict names its branch**: the brief states which branch of its own rule was taken and the measurement that took
  it, and the review checks the verdict against the rule (feature 440; trial 439's verdict misread its own rule).
- **Its time** is reported as feature 437's was: `make feature-report F=<n>`'s split and a per-step breakdown.
- `make trial SLUG=<slug> APPROVED="<the GM's words>"` writes the approval line, so the brief's first commit passes the
  approval guard.
- `make trial-review F=<n>` bundles the Done brief, its request and research for its one review and prints the dispatch. For a
  trial that landed no engine code (its Status: set down, or stopped at the measurement) it asks the reviewer to check each figure
  against the command output recorded beside it (a fenced block, which the trial writes) and re-run only what has none; a trial
  whose spike lands gets the ordinary full review (feature 442).

The review gate holds the first and third rules (`scripts/gates/review-gate.sh`, its trial clause). For where the time is
before a performance trial, `make work-budget` reads each stage's counted operations by function.

## Regressions and defects: the full rule

**FIXING IT IS THE EXIT.** Principle XIII's three ways out are not a menu (GM 2026-08-23): FIX is the expected outcome, REVERT requires a WRITTEN impossibility investigation rather than a preference, and a waiver is the GM's to grant after a fix has genuinely been attempted. A session that has found a path forward takes it.

**NO KNOWN REGRESSIONS - and nothing merges to main carrying one** (constitution Principle XIII, NON-NEGOTIABLE, GM 2026-08-17: *"never count our work as being done when there are known regressions. Nothing should EVER be merged back into main if even one single new regression was added."*). Two separate bars, and work routinely clears the first and fails the second:

- **A regression is measured, not remembered.** It is anything that passed before your change and fails after it - a test, a pool artifact, a cohort seed, a rate. Take the baseline on unmodified code in a **detached worktree** (`git worktree add --detach /tmp/base HEAD`), never by stashing - a stash mutates the tree under any review agent currently reading it. **And check each failure the baseline worktree reports against your own tree before calling it pre-existing**: a fresh worktree carries no GITIGNORED artifacts, so tests that read them fail there for reasons that have nothing to do with the code. The reverse is the dangerous half - the same gap can make a test pass ONLY in the worktree, hiding a real regression from the moment the baseline is taken.
- **Pre-existing failures are NOT regressions** - they do not block your push, and that distinction is exactly why the baseline is mandatory. They are NOT left alone either: one you find is fixed in the work at hand (Principle XIV). The old wording here - "they stay ledgered and are not fixed under someone else's feature" - was struck by the GM on 2026-10-01 (*"I didn't think that we had a rule about not fixing someone else's pre-existing failure under your feature ... We should strike that as a rule ... We should definitely fix the pre-existing failure"*), after it led a session to escalate a bug it had already traced instead of fixing it.
- **A differing output is not a regression** (constitution XIII, the GM 2026-11-18: *"remove any references to things needing to be bitwise identical or anything like that as an exactness standard"*). A port or change whose bytes, pixels, wording or order differ from what it replaces regresses nothing while everything works - its tests pass, it does its job for its callers, its research claims hold, a drawn output passes its checks, and a ported check still does its job (its red fixtures still fail, the sheets it passed still pass; one fixed on purpose changes as fixed). A review, a check or the round arbiter that holds work to byte-for-byte agreement is applying a standard the project does not have; a differential's difference is a signal to read, not a refusal. Reproducibility (the same code and seed, the same output) and integrity hashes are not this standard and stay.
- **None of these excuses one**: it is small; it is "only" a cohort seed or a fixture; you documented it (a ledger entry tracks a regression, it does not permit one); the change fixes more than it breaks; or the residue "ROTATED" because a re-roll moved which seeds fail. On rotation specifically - where per-seed comparison survives, a check that passed on a seed and now fails is a regression; where the re-roll makes per-seed comparison meaningless, the pass RATE must not drop **and** every newly-failing check must be individually diagnosed.
- **Three exits only: fix it, revert it, or get the round arbiter's waiver** (`make arbiter-ask` - feature 379) for that specific regression. If you cannot fix it, STOP and say so - the work stays in your tree, **unfiled and unpushed**. Neither `make file-staged` nor `sync-with-main.sh done` is run on a regressed state; committing inside your own tree is still fine and correct (mid-task work is sacred).

**FIX DEFECTS WHERE YOU FIND THEM - bugs before new code** (constitution Principle XIV, NON-NEGOTIABLE, GM 2026-08-17: *"anytime we are working on the diagram skill and you in the course of implementing a feature come across some new defect - even if it is a defect that did not have anything to do with what you were working on - I would like you to fix it as part of that work ... in general, we should fix bugs before writing new code."*). A defect you find while doing something else is fixed IN that work, with the same verification anything else gets - not filed, not deferred to "its own pass". The **only** exception is a fix that would be a complete overhaul or a giant architectural change (a stage reordering, a new subsystem, a placement engine rewritten), and deferring one is a deliverable rather than a shrug: it carries the MEASUREMENT that establishes the defect, the mechanism, and an implementation sketch. **A defect is a wrong outcome, never a difference** (constitution XIV v2.36.0, feature 449 T196; the GM 2026-11-19: *"don't spent a lot of time 'fixing' things which are not actually wrong like things which are different than you expected but still work perfectly well and are in line with our research and produce maps which look fine"*): a map that reads wrong, a research finding contradicted, a check that passes bad work or refuses good work, a tool that crashes, hangs or answers wrongly - not a difference from what was expected, from the Python or from a convention's wording, nor a gap no reader of the map would see. A claim the code does not literally match where the behavior is fine is fixed by restating the claim.

- **Do NOT reach for Principle XIII's "pre-existing failures stay ledgered."** That clause is about what BLOCKS a push. This one is about what you owe a defect you have actually seen. A pre-existing failure you never touched does not stop you shipping; one you found gets fixed.
- **Most of these arrive from the review subagents**, which are pointed at a DELTA and reliably find things outside it - that is an independent reviewer working, not scope creep. Same for a defect a diagnostic surfaces or a number that proves wrong while you were measuring something else; a comment describing code that no longer exists is corrected as words, as a claim is restated.
- **The why is compounding** (the GM's own reasoning): the point of these generators is to expand them onto a foundation whose behavior is known-good. Every defect left in place is one the next tier inherits and builds over, entangled by then with work that assumed it. Keeping the floor level is what lets the building get taller.
- **Record a fix that FAILED, at the point of change.** A cheap wrong lever that measurably did nothing saves the next session from pulling it again - see the front-row lane cap's two recorded dead ends in `hamletgen/homesteads.py`.

## Measured, enforced, escalated (feature 375)

The GM, 2026-10-10: *"anything that requires someone to just remember to do the right thing is not tenable"*. Feature 372's waves
105-111 cost about 120 dispatches for a dozen rows, the time going to loops, not fixes; feature 375 built each fix into the
tooling. **Measured**: a hook writes every tool call to the feature's event log, and `make feature-report F=NNN WRITE=1` turns
it into where the time went - every feature closes with one. **Decide, then check**: a task's decisions carry a verdict before
its checks run (`make decide`); a page is frozen while its checks run; a round's own edits go in once. **Owed by what changed**:
a pop-up's checks are triaged against the blocks that moved; a procedure claim is owed by its own line. **Escalated without
stopping**: a tripwire (a third round, a block that comes back, two red gates, checks out of proportion to the change) owes the
`round-arbiter` one binding ruling - continue, accept or process fault - in place of the GM's waiver. A ruling stays in the
arbiter's log; it reaches the GM only as a `for_gm` question that escalation-check keeps, the one door to him (feature 432,
the GM 2026-10-26) - `make gm-review` lists his kept questions, `make gm-reviewed` records his answer. The full record: `specs/375-enforced-wave-process/`.
A ruling's `tooling_fix` is made, not lost (feature 379, the GM 2026-10-10: *"always implement this kind of tooling change
when recommended by the arbiter"*): it is an open item that holds every `make tick` and the closing check until `make
arbiter-fix-done` (what was built, its test), which stays in the arbiter's log, or, for an overhaul of a process, `make
arbiter-fix-declined`, a question for the GM owed escalation-check (feature 432) - never a feature filed. A fix built in `rust/`
inside the task being landed (which `make land-tooling` refuses) takes `LANDING=<the task> FILES="<the fix's files>"`: pending on
that task until `make land` of it writes its done row into its own tick commit, fix and tick in one push (451 T182).

## Review subagents

**Review checks run on their OCCASION, in the background, never per task (GM 2026-08-26; feature 294, GM 2026-10-01)** - the GM looking at the map is the faster reviewer of a change that moves things under rules already judged; a check runs when what it judges is new or changed (an element new to a map, a glyph redrawn or re-placed, a map new to the pool, a declared occasion). Doctrine and the ledger in [`docs/guidance/process/reviews.md`](reviews.md). Every pass is a row in [`review-ledger.md`](../../records/review-ledger.md) - verdict, what it caught that the author missed, and what it missed that the GM then saw - so "is it pulling its weight" is a total, not an impression.

**Every subagent check runs on the TIER its file pins - a model and an effort - whatever the session runs on** (GM 2026-09-07: *"our subagent checks should all specifically use the Opus model, regardless of what the main claude code session uses"*; GM 2026-09-19, feature 251: tiered by model and effort, judgment on Opus, the mechanical parts moved into scripts). `rust/gate/crates/checks/src/checks/documents/agent_models.rs` holds the table and fails the gate on a file that omits either key, inherits, or disagrees with it. A downgrade stands only after SEEDED-FAULT runs - the new tier re-run on recorded checks with known findings (`scripts/gates/l7r-gate.sh measure model-trial`), **three runs a leg** (GM 2026-09-21). The count is the correction feature 260 left behind rather than made: 260 replaced the bar for whether a check may READ LESS, because "it reports the same findings" asks two open-ended reports to agree and no pair of runs ever does. The seeded-fault rule is not broken that way - its target is fixed in advance, which is the same structural fix - but it was written "a run", singular, while feature 256 measured that ONE run of a judging agent is not a stable oracle (both legs of most pairs caught what the other missed, and `spec-fidelity` was left unsettled pending *"a three-samples-a-leg run"*). A single run invites a downgrade on variance, in either direction, and nothing catches a review agent that has quietly started under-calling. Three is 256's own number, inherited rather than measured; measuring where the verdicts stop moving would mean re-running 251's cases three a leg across several agents, and is a feature rather than this line. On 2026-09-19, before the count was written down, Sonnet for `record-format` and `source-reader` and medium effort for later `spec-fidelity` rounds each missed a recorded finding and went back up, while `quote-check`, `entry-drift` and `escalation-check` held at medium; the follow-up runs then put `record-format` on Opus at medium (every finding hit at about two thirds of the cost) and confirmed the rest (`research.md` R7). Later `spec-fidelity` rounds are routed by `review_round_hooks.rs` to `spec-fidelity-verify`, the same review on a shorter contract, and are refused first when the feature directory still carries the old value of something the change replaced (`make stale-terms F=<n>`, feature 253 - a cheap net with a narrow, measured reach: it sees a value left behind, not a sentence made false). An ad-hoc agent is dispatched with an explicit `model` - `sonnet` to read, fetch, translate or extract, `opus` for anything that judges, `haiku` only for a plain description of a page (it misread a table's columns where sonnet did not) - and never with none: the census (`make agent-census`) found 72 ad-hoc runs with no model, 62 of them on Fable.

**What every dispatch of a check shares lives in its agent file (GM 2026-10-17, feature 383 amendment 6).** Only a subagent's system prompt - a defined agent's file - is reused across launches: its first message, which holds the
instruction files and the launch prompt, has no cache breakpoint, so anything in it that is not identical as a whole is written
to the cache fresh (383 research R16) (1.25x the input rate at the 5-minute tier
subagents get; a read is 0.1x). Measured over 1,395 runs of 2026-10-10..17 (`make subagent-cache`, research R13 of 383): a
defined agent dispatched minutes after another of its type writes ~2.5-3.5k tokens fresh on its first call - its prompt and the
harness's environment block - and reads its agent file from the cache; `spec-fidelity`, keeping the instruction files, wrote
~25.8k fresh even back to back, and the ad-hoc triage agents ~29.2k; the modal checks' bundles each repeated the guidelines,
15-17k characters. So: a check dispatched again and again is a DEFINED agent (the claims and modal triage became two); text its
bundles would repeat is in its agent file (`make agent-sync` writes the modal guidelines there, its Rust test
`rust/gate/crates/reviews/src/reviews/agent_sync/tests.rs` keeps them in step, feature 449 T136); a bundle carries only its unit (two
bundles of a check shared under 2,000 characters; the test that held them to it, `test_bundle_shared_text.py`, went with the Python
unit tests, feature 449 T78); a prompt repeats nothing of another of its type, wherever it would sit - only the agent file is reused across launches, text placed first in a prompt is not (383 research R16, a proxy capture) - and a wave of 4 or more of one type goes through the `check-wave` workflow, which wakes the session once (383 amendment 7; `agent_prefix_hooks.rs` refuses a 4th hand launch within ten seconds, `workflow_hooks.rs` holds each unit to the Agent guards). A defined agent's file is read when a
session starts: a change to one reaches a session's dispatches after it restarts.

**Review subagents are pre-authorized (GM 2026-07-27).** Claude Code's default system prompt tells a session not to call the Agent tool unless the user asked - a sensible default that nonetheless sits ABOVE CLAUDE.md in the instruction hierarchy, so it silently outranked the mandate to run `settlement-review` before shipping a Mode B map, and maps went out unreviewed with nothing warning. The fix is [`scripts/container/append-system-prompt.md`](../../../scripts/container/append-system-prompt.md), loaded via `--append-system-prompt` by the `claude()` wrapper that `setup-dev-env.sh` installs into `~/.bashrc`: it lands AFTER that line with the same authority and grants standing authorization for the review agents only. **If a review agent ever gets skipped again, check `type claude` first** - the wrapper is per-container and dies with a rebuild. Since 383 amendment 7 it also authorizes `Workflow` for a wave of 4 or more of the named check jobs, through `check-wave`; broad fan-out, any other `Workflow`, and deep research still need an explicit request.

## Models tried

Load this section when: someone proposes running a review check on a cheaper model, or asks whether one was tried. The GM,
2026-10-17, on finding no record of these trials: *"I have checked and I cannot find any record of us having tried those"* - so
every trial, either way, is a row here. The method is `scripts/gates/l7r-gate.sh measure model-trial` (a recorded Opus run with known
findings re-run in a scratch clone of its own at the commit it read, three runs a leg); a check moves only when every run finds every known
finding and raises no false alarm. The tier each check runs on is `rust/gate/crates/checks/src/checks/documents/agent_models.rs`.

| check | tried | when | result | record |
|---|---|---|---|---|
| record-format | Sonnet (the alias at the time), medium and high | 2026-09-19 | missed findings; stays Opus | `specs/251-tiered-subagent-checks/research.md` R5, R7 |
| escalation-check | Sonnet, at the agent's pinned effort; four recorded drafts, three runs a tier | 2026-11-26 | cut a question the recorded verdict sent to the GM in 3 of 3 runs, and 2.7 times the tokens and seconds; stays on its pinned tier | `docs/records/measurements/2026-11-26/escalation-levers/m14-results.md` |
| source-reader | Sonnet (the alias at the time), high | 2026-09-19 | missed findings; stays Opus | 251 R5 |
| spec-fidelity-verify | Opus at medium effort | 2026-09-19 | missed findings; stays high | 251 R5 |
| quote-check, entry-drift, escalation-check | Opus at medium effort | 2026-09-19 | held; medium | 251 R5 |
| settlement-review, fix-check | Sonnet (the alias at the time), high | 2026-10 (feature 294 T34) | found the seeded fault 3 of 3; ON SONNET | `specs/294-settlement-review-rethink/` |
| spec-fidelity, glyph-check, impl-drift, building-review, modal-form, modal-research, modal-depiction | Sonnet 5.5 | 2026-10-17 | each missed a known finding in all or most runs; stay Opus. Sonnet found two real modal errors Opus had missed | `specs/383-tooling-caches-and-hourly-step-back/research.md` R10 |
| translation-check, intro-check, record-style, source-applicability, size-audit, round-arbiter, perf-audit, source-filter | - | never | on Opus untried | - |

## The development workflow of the root CLAUDE.md, in full

(moved VERBATIM from the root CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the root keeps one line per rule and an index)

Spec-driven development under `.specify/memory/constitution.md`; this file operationalizes it. The
full doctrine with the GM's rulings and the incidents behind them: `docs/guidance/process/spec-kit-and-reviews.md`.

- Feature work (a new generator, tier, tool or guard) is a spec-kit feature: `/speckit-specify` ->
  plan -> tasks -> implement. A tweak (a wording fix, one bug, one regenerated map) is done directly.
  Ask before chain-firing on an ambiguous case.
- A spec number comes from `make claim SLUG=<slug>` (one lock over every tree; `PEEK=1` looks
  without claiming). It prints the `SPECIFY_FEATURE` and `SPECIFY_FEATURE_DIRECTORY` exports; export
  BOTH. Commit the spec directory and land it (`make file-staged` under the staged tiers) as soon as
  `spec.md` exists. No feature branches: commit in your own tree (`/diagram/.worktrees/coordinator`);
  `staging`, `develop` and the task branches are the tools' (`docs/guidance/process/worktrees.md`).
- Open work lives in `specs/` only (feature 330: the old backlog directory became features). **A feature is filed only
  with the GM's approval** (feature 377, GM 2026-10-10: *"spec kit features should not be filed without my explicit
  approval"*): propose it in the turn's FINAL message, never only mid-stream, and prefer extending and reopening the
  feature the work came from over a new one. A session may reopen a feature to do work itself and close it again
  without asking; a reopen that LANDS open needs the approval too (amendment 1: the count of features with open work
  never grows without the GM). Once the GM says yes, the `spec.md` carries
  `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`; from 377 on, a commit staging a new feature without
  it, or with words the GM did not write in the session, is refused (`feature-approval-hooks.sh`). Ask `make
  speckit-todo` what is open: filed, planned, in progress. Each spec names what it touches in an `**Affects**:` line (tags from
  `.specify/affects.json`: the diagram kinds, tooling, research, ...), and its stage - `now`, `village`, `town`, `provincial city`,
  `capital` - is derived as the earliest among its tags (`BY=affects` groups by tag, `AFFECTS=<tag>` lists only that tag's; `CHECK=1`, run at the push, holds it). Everything owed when a tier is scripted is ONE feature, that tier's placeholder
  (`placeholders` in `.specify/affects.json`: 380 village, 381 town, 382 provincial city; GM 2026-10-10): a new item owed at
  a tier is added to its placeholder, never filed on its own (`CHECK=1` refuses one). A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
- Every task is `research: rendering` or `research: physical`; a physical task carries the boxes
  `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed` and
  `source-applicability confirmed`, ticked before the task is (`rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, the port of `tests/test_task_research_boxes.py`, feature 449 T131).
- Every feature ends with `make feature-report F=NNN WRITE=1` - where its time and dispatches went, from the hooks' event
  log; its last `make tick`, a closing status line and `make gm-reviewed` refuse without it, and without any measurement
  another spec carried to it (`Carried: SC-nnn -> NNN <key>`). A feature lands with the GM's review open when it has a row
  for him (a kept question, `make accept`); `make gm-review` lists them, his decisions first (feature 432). (Feature 375.) A row the GM discussed in the session and
  agreed needs no more action IS his review: run `make gm-reviewed F=NNN WORDS="<his words, verbatim>"` in that turn (GM 2026-10-10).
- Decide first, then check (feature 375): a task's decisions carry a verdict before its checks run - the plan-stage review,
  or `make decide F= T=` on a plan section naming the task (`make task-start` names the task). A tripwire is not the session's
  to judge: its refusal names `make arbiter-bundle`, and an advisor asked about a loop is handed that MANIFEST too.
- **A task built inside another task's section** (feature 451 T307 part 2; T393 in T391, T398 in T394, T366 in T359, T395 and
  half of T297 in T313, T410 in T308 had no way out: their stubs refused the tick, their carried code the withdrawal). The host's
  section says so on a line of its own, `Built here: T<n> - <what>`, which `make decide` holds to an OPEN box whose plan section is
  its unfilled stub (or none) and the host's plan review therefore rules on. `make land F= T="<host> T<n>"` (either order; or
  `T=T<n>` alone once the host is ticked) then ticks T<n> with ` built inside T<host>` appended to its box, removes its stub and
  writes a `TaskBuiltInside` event line; T<n> is judged by the host's plan gate and its current CLEAR verdict, not an Approach block of
  its own. Refused, in the first pass as at the tick: its own section filled in, the host's section not CLEAR, the host neither in
  the landing nor ticked. `make task-withdraw` still refuses a task whose code is carried.
- **The two ways back out of a task** (feature 451 T359; 2026-11-26: `make land` refused T322, T323, T356 and T358 for their
  unfilled plan stubs, and a task started by mistake held every landing that carried its edits until its mark was moved by hand).
  `make task-withdraw F= T="<task(s)>" WHY="<two words or more>"` closes a FILED task found to be a duplicate or no defect, with no
  landing: its box is ticked with ` Withdrawn YYYY-MM-DD: <why>` appended to its line (a ticked box, so every reader of a closed
  task takes it and the next tick archives it), its unfilled plan stub leaves plan.md, and who and why go to the feature's event
  log as a `TaskWithdrawn` line; it commits nothing and prints the paths it changed. It refuses, every reason together, a task
  started in any tree, already ticked, with a plan section filled in or reviewed, with a commit of its own since `origin/main`, with
  an open research box under its line, or the feature's last open box - each of those is a landing or a tick, not a withdrawal.
  `make task-unstart F= T=<task>` undoes a `make task-start` in THIS tree: the mark is removed and an `unstart` row appended to
  `task-starts.jsonl`, which every reader of that file takes, with every earlier start of that task in that tree, as no start
  (the mark is one a task and the log agrees with it) - but for the static-runs guard's count, which reads every start as written:
  an unstart and a new start reset no count of `make static` runs; another tree's mark is refused with the command to run there, and a
  bundle is unstarted whole under its first task. `make task-withdraw` also refuses a task a builder holds a pool tree for
  (`make builder-tree-release` first, 451 T366), and a withdrawn box's removed stub owes no plan review: where a box is
  ticked `Withdrawn YYYY-MM-DD:` (`speckit::withdrawn_box`) and its removed block was a block of the unfilled template
  (`plan::template::stub_block`, the test the command removes a section by), the plan gate's scope passes over it, so it holds no
  later tick or push; a FILLED block removed beside a box written by hand in that form is answered for as any ticked task's is.
- **A bundle of small tasks pays the fixed cost once** (feature 451 T141; the GM 2026-11-22: *"let's do that then, and not bother
  cutting back on new tasks filed. It sounds like we canfilenew tasksjust as fast as we are now if we bundle them together when fixing
  them."*). Open tasks tiny enough to be worked at the same time go as one: `make task-start F= T=Ta,Tb,Tc` (commas or spaces) marks
  the bundle - every member's refusal asked first, nothing written while one stands; a phase task is never a member - under its
  first task, which the event log, the static-runs guard and the plan-round tripwire count it by, so its `make static` runs and its
  review rounds count once. Its ONE plan section is `### Ta, Tb, Tc (bundle)` (the alone-off table) and `### Ta, Tb, Tc Approach
  (checklist part A)` (the 12 items, each answered per task where they differ), with each member's own template headings, which
  `make task-add` wrote, deleted - `make decide` refuses a member whose section stands apart, or a `T=` that is not the heading's
  list. `make closing-checks T=Ta,Tb,Tc F=` judges the members' files together as one task's, another task's red still apart;
  `make decide F= T=Ta,Tb,Tc` prints one MODE 4 dispatch judging every task in it; its one verdict, recorded under the first task,
  is written under each member, so the tick, the push, `plan decided` and the builder-stop guard read it as each task's; `make land
  F= T=Ta,Tb,Tc` lands and ticks them all. Median fixed cost a bundle shares, over 451's 107 landed tasks (measured 2026-11-22,
  `make where-time` and `make feature-report`): 1 builder, 2 review rounds, about 10 min of closing-run time.
- Run the chain end to end, unattended. The GM starts work and leaves: answer each stage's own
  questions, record each decision in the artifact where it arose, and stop only when a wrong guess
  would cost an hour-plus to unwind or the thing genuinely cannot be done. Persistence means
  PROGRESS, not changes: when stuck, the next step is a measurement. A PROCESS stop - a cap, a waiver,
  a stuck choice of route - goes to the round arbiter first (`make arbiter-ask`), never straight to
  the GM (feature 379, GM 2026-10-10: *"things should go to the arbiter at the point where they were
  previously coming to me"*); what to build stays the GM's question.
- Do the literal thing (constitution XVI). Asked for X, build X, never "X except where Y". An
  exception that still looks necessary is put to an independent `spec-fidelity` subagent with the
  GM's request verbatim; if it agrees, carry on and raise it with the GM once the implementation
  works.
- A spec is reviewed against the GM's own words by `spec-fidelity` before implementation
  (`scripts/gates/review-gate.sh` refuses the push otherwise). **Building may begin before the PLAN review returns** (the GM
  2026-11-25, pre-approving the talk's item 6: *"if our plan review takes, let's say, 4 minutes, then we could probably just do
  the first 4 minutes of implementation ... and then we can adjust"*): once the spec is FAITHFUL, a new feature's first task may
  be BUILT while its plan review runs, the builder adjusting the code to the verdict when it comes; the spec review still comes
  before implementation, and what the plan review gates is the TICK and the landing, and neither moves. Why: of 301 task-level plan reviews since 2026-11-19, 224 (74%) were CLEAR on the first
  round, and of the 69 blocked tasks read 5 (about 7%) reversed built work
  (`docs/records/measurements/2026-11-25/reversals/summary.txt`), so work begun early is rarely thrown away; the decision, its falsifier
  and its audit are `docs/process/process-decisions.md` ("Building begins before a new feature's plan review returns") and
  `docs/process/audits/building-before-review-clears.md`. A plan block is still held from edits while its own review runs
  (`rust/guard/shared/src/checks/planhold.rs`): the code moves, the block under review does not. Constitution XVI is unchanged and
  governs: its sentence ("reviewed against the GM's own words before implementation begins") still holds for the spec review. The
  rounds: up to five rounds on the initial acceptance,
  then the round arbiter rules (a sixth round waits for it; feature 379); an amendment after acceptance resets the counter. A plan's decisions are
  reviewed by the same agent before a task is ticked (`make tick`, `scripts/gates/plan-gate.sh`) - block by block since 375
  amendment 11: a changed block owes `make plan-delta F=<n>` (a review of that block alone, on a lean bundle), never the whole
  plan again, and `make plan-archive F=<n>` moves finished sections to `plan-done.md`, which no review reads. The tick
  also moves each ticked task, its lines with it, from `tasks.md` to `tasks-done.md` (feature 449 T142), so `tasks.md` holds the open
  tasks; every tool that counts ticked tasks reads both (`shared::speckit::tasks`), and `make plan-archive` runs the same move by hand (`scripts/gates/l7r-gate.sh tick --archive <F>` the tasks' alone). A later
  round is handed the previous verdict and the diff by `rust/guard/src/guards/review_round_hooks.rs`.
- No known regressions (constitution XIII). A regression is measured, never remembered: the baseline
  is taken in a detached worktree (`git worktree add --detach /tmp/base HEAD`, never a stash) and
  each failure is checked against your own tree, because a fresh worktree carries no gitignored artifacts.
  A pre-existing failure does not block a push, but one you find is fixed in the work at hand
  (XIV; GM 2026-10-01: "We should definitely fix the pre-existing failure"). Three exits: fix it,
  revert it with a written impossibility investigation, or the round arbiter's waiver (`make arbiter-ask`; the GM
  reviews it after landing); fixing is the expected one. A regressed state stays in your tree, unfiled and unpushed.
- Fix defects where you find them (constitution XIV; a defect is a wrong outcome, never a difference), in the same work with the same verification.
  The only deferrable fix is a complete overhaul, and deferring one delivers the measurement, the
  mechanism and a sketch. Record a fix that FAILED at the point of change.
- Review checks (`glyph-check`, `settlement-review`, `fix-check`, `building-review`, `size-audit`) run ON
  THEIR OCCASION (feature 294): an element new to a map, a glyph redrawn or re-placed, a map or sheet new to the
  pool, or an occasion the feature declares in its `tasks.md` `## Occasions` - never because a manifest moved
  (`l7r-gate reviews owed`; `docs/guidance/process/reviews.md` has the table). One unit per agent, on a green gate,
  two rounds at most; every pass is a row of the ledger's measured table with its cost (`make review-cost`). To improve one, add
  the general rule, prove it fires on the unfixed artifact, then fix the artifact. Findings for the
  GM go through `escalation-check` first. Every check runs on the TIER its file pins - a model and an
  effort, never inherited (`rust/gate/crates/checks/src/checks/documents/agent_models.rs` holds the table; judgment is on Opus, and a
  downgrade stands only after seeded-fault runs on known findings - THREE a leg, because one run of a
  judging agent is not a stable oracle; which checks were tried on which model, and how they did: `docs/guidance/process/spec-kit-and-reviews.md`
  "Models tried"). An ad-hoc agent is dispatched with
  its model DECIDED: `model: sonnet` to read, fetch, translate or extract (`haiku` only for a plain description of a page -
  it misread a table's columns where sonnet did not); for anything that judges or builds, no `model` and a line of the
  prompt `SESSION_MODEL: <what it judges or builds, two words or more>`, so it runs on the session's model and follows the
  GM when they switch it (feature 451 T216, the GM 2026-11-24: *"instead of Opus for anything that judges, I'd like it to be
  inheriting the parent session model for anything that judges"*). The line passes only on a type measured to inherit -
  `general-purpose`, `Plan` or `claude`; an `Explore` runs its own definition's model, so it reads, on `sonnet`, or the work
  goes to `general-purpose` (feature 451 T217, measured 2026-11-24). `agent_model_hooks.rs` refuses a dispatch with neither -
  reading work must not land on the session's model by omission - and one that names any other model (`opus`, `fable`),
  which would not follow the switch; a Workflow script's ad-hoc `agent()` call is held to the same rule (`workflow_hooks.rs`). A DEFINED agent launches without this file, the nested `CLAUDE.md` files and the memory index
  (`omitClaudeMd: true`, feature 256, GM 2026-09-19: *"If there's something that a subagent should know, it should be in
  the subagent specification"*) - a rule a check needs is written in its contract, and a new agent file carries the field;
  an ad-hoc agent keeps all three (the tier test enforces the field on every agent file; `spec-fidelity`'s exception ended
  2026-10-17 when three runs a leg found every recorded item without the files - feature 383 research R14). **What every dispatch of a check shares lives in its
  agent file** (feature 383 amendment 6, the GM 2026-10-17: *"any context that subagents share in common is put either into
  their system prompt, ideally, or ... at the very beginning of the prompt"*): only a subagent's system prompt - its agent
  file - is reused across launches; text placed first in a launch prompt is not (feature 383 research R16, a proxy capture),
  so a bundle or a prompt carries only its unit; `agent_prefix_hooks.rs` refuses a large block a prompt repeats from an
  earlier dispatch of its type wherever it sits, and a 4th hand launch of a type within ten seconds (a wave goes through
  `check-wave`, amendment 7), `make agent-sync` writes a shared source
  into its agents' files, and `make subagent-cache` measures what each type writes fresh. The review agents are pre-authorized through
  `scripts/container/append-system-prompt.md`; if one is skipped, check `type claude` first.
- **A decision is recorded where it is made** (feature 451 T320; the GM 2026-11-26: *"the stuff that we have decided not to do ...
  is getting captured somewhere that we are able to look it up later, right? ... I want to make sure it's actually happening"* -
  that day three declined options had a saved measurement and no entry until he asked). Whichever way a decision went - adopted,
  declined, or left for more data - its entry goes in `docs/process/process-decisions.md` (the question, the GM's words if he decided it,
  the measurement with its date and command, the alternatives weighed, its falsifier) or `docs/process/audits/<slug>.md` (`kind: adopted`
  or `declined`). A measurement saved under `docs/records/measurements/` (a `<date>/<name>/` directory or a loose `<date>/<file>`) is
  named by that entry in the landing that saves it: the push's `audit-register` row refuses one no entry names
  (`rust/gate/crates/checks/src/checks/audit_register/measured.rs`, escape `AUDIT_ENTRY_OK="<reason>"`, recorded). A decision
  made in conversation with no measurement is written the same way in the turn it is made - no check reads that one. Every plan
  section asks it (`**Decided by a measurement?**`), and a `[perf]` task's checklist as its question 7
  (`docs/guidance/process/performance-checklist.md`).

### Added since 2026-10-17

(moved VERBATIM from the root CLAUDE.md on 2026-12-04 by feature 470 T101, which slimmed the root to what every session needs every time; lines this section already held in fuller form were not repeated)

- **A feature is filed only with the GM's approval** (GM 2026-10-10), proposed in the turn's FINAL message; its `spec.md`
  carries `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`. A feature the GM asked to be filed - including a
  money research request gm-assistant opens for him - is approved by asking; file it without an approval round, its
  `**Approved**:` line quoting *"you should treat features that I have asked to be filed as automatic approval, and
  therefore you should not ask in the future"* (GM 2026-10-18). `make speckit-todo` lists what is open. Each spec carries an `**Affects**:` line; its stage is derived from it
  (`make speckit-todo BY=affects`, `CHECK=1` at the push). An item owed at a tier goes into that tier's placeholder (380 village,
  381 town, 382 provincial city), never filed alone. A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
- Decide first, then check: a task's decisions carry a verdict before its checks run (`make decide`). The TRIPWIRES -
  a check's third round on one subject, a block an earlier version had and a later dropped coming back,
  a second red gate in a row, check dispatches past 1.0 a changed line - each owe the `round-arbiter`'s ruling
  (`make arbiter-bundle`) before the next check or gate. A ruling stays in the arbiter's log; the ONE door to the GM is a
  `for_gm` question, owed escalation-check until `make gm-escalated` keeps or cuts it (feature 432). `make gm-review` lists his
  kept questions first.
- A builder's brief is SIZED - one task, at most three jobs - and opens with the block `make builder-brief T= F= KIND=` prints
  (`scripts/container/builder-brief.md`); a one-turn edit is the session's own.
- `specs/NNN-*/` - the features. There is deliberately no single active-plan pointer; current status
  is the highest-numbered spec, its `tasks.md` and `git log`. A path in a spec before 329 that starts with
  the old skill directory (`.claude/skills/` + the project's name) now drops that prefix (the specs are history and keep their words); the Markdown that
  feature 329 moved or retired is listed in `specs/329-unskill-the-repo/audit.md`.
