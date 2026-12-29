# Feature work and the subagent-check TDD procedure - part 1 of 4

Part 1 of [feature-work.md](../feature-work.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The feature-work doctrine in full

*CLAUDE.md keeps each rule in a line or two; this is the record - the GM's rulings and the
incidents behind them.*

**When work is a feature, and the route it takes:**

- **Feature work** (a new generator, a new tier, a new tool, a new guard) -> take the route below. The Rules Check section of `.tooling/templates/plan-template.md` is where a plan answers the three standing rules no tool can judge: historical grounding, the GM's setting, and placing things right the first time; skipping the route on feature work means skipping that check.
<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.own_feature_route -->
- **The route**, in order:
  1. The claim: `make claim SLUG=<slug>` takes the number and makes `specs/open/features/NNN-<slug>/` ([`worktrees/part-3.md`](../worktrees/part-3.md), "Concurrent sessions"); export both lines it prints.
  2. The GM's words, as he wrote them, in that directory's `request.md`.
  3. The spec and its review: the coordinating session dispatches `spec-cycle`, whose `spec-amend` writes `spec.md` and whose `spec-fidelity` judges it against `request.md`. The plan's decisions (`plan.md`) are written and reviewed the same way.
  4. The tasks: `make task-add F=<NNN> KIND=<kind>/<domain> TITLE="..."` files each as a file of its own in the feature's `tasks/`, its plan section in the same file ("A standalone task or a feature", below).
  <!-- PROCESS: WORK_PRICED_BEFORE_START.price_told_first, WORK_PRICED_BEFORE_START.spend_beside_share, WORK_PRICED_BEFORE_START.stop_past_price -->
  <!-- PROCESS: WORK_PRICED_BEFORE_START.new_price_is_told, WORK_PRICED_BEFORE_START.no_daily_cap -->
  5. The price: before the first task is handed out the session tells the GM what the feature will take, in points of the week, and writes it in `plan.md` (`**Price**:`). It sets the spend beside the price and the share done as it goes, and stops at one and a half times it ([`WORK_PRICED_BEFORE_START`](../WORK_PRICED_BEFORE_START/CLAUDE.md)).
  6. Each task: its plan section is filled, decided (`make decide`) and reviewed, and the task built, handed in and ticked.

  No tool copies a template into a feature, and none is needed: `spec-amend` writes the first spec and the first plan, each from its template (`.tooling/templates/spec-template.md`, `plan-template.md`), never over a file already there. An open feature has no `tasks.md`: a note about the whole feature goes in its plan or its spec. A closed one keeps its list of the tasks that were ticked while a task was a line.
- **Tweaks and iteration** (wording fixes, regenerating one item, fixing one bug) -> just do the work directly. The project's rules still apply, but the formal spec/plan/tasks flow is overkill.
- **Ambiguous cases** -> ask before claiming a number and starting the route.
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.form_at_push -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.overflow_line -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.proposed_last -->
- **A FEATURE IS FILED ONLY WITH THE GM'S APPROVAL** (GM 2026-10-10, feature 377, `F377/request.md`, "The GM's request (verbatim, 2026-10-10, session "Diagram research")"). Found work that is not yours to do now is PROPOSED, in the turn's final message where the GM will read it, never only mid-stream; and the proposal prefers extending and reopening the feature the work came from over a new number (the GM, on feature 376, `F377/request.md`, "The GM's request (verbatim, 2026-10-10, session "Diagram research")"). A feature the GM approves carries `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"` in its `spec.md`: three words or more, the GM's own (a picked `AskUserQuestion` answer is quoted with its question). From feature 377 on, the hook `feature-approval-hooks` (`rust/guard/shared/hooks/src/guards/feature_approval_hooks.rs`) refuses a `git add` or commit that would stage a NEW feature without it, reading the GM's own messages in the session's transcript (typed prompts, messages sent mid-turn, answers to questions), with no escape; spec-lint's check 6 re-checks the form at the push for a commit the hook could not see (outside a session, or inside a `make` target). A feature to approve is not a reason to stop work: put the proposal in the final message and carry on. Reopening is the GM's preferred path and needs no approval when the session does the work and closes the feature again; what needs it is a reopen that LANDS open (amendment 1, the GM, `F377/request.md`, "Amendment 1 (2026-10-10, same session)"), refused at a session's `sync-with-main.sh done` or `push` for any feature number, by `make open-features`'s own open/closed rule. New features before 377 are never checked. An overflow feature, a successor of one at its task cap, carries `**Approved**: overflow of <its number> (the GM, 2026-12-18)` instead (the GM, 2026-12-18; 489 T53).
- **Every task is classified `research: rendering`, `research: physical` or `research: sources` (its own work is an internet search for new sources: it waits while research is put off; work on the record and the sources it holds is documentation, S1565) when it is created, and a physical task carries its research as checkboxes** - `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed` and `source-applicability confirmed` (the `source-applicability` agent judged each new source BEFORE its numbers, claims or details reached a map or a rule) - that must be ticked before the task is. A rendering task is a map convention with nothing physical behind it (a caption's wrap); a physical task is about how a place was built, farmed, planted or lived in (a house's distance from the paddy). "The record already answers it" ticks the research-pass box WITH the pointer; a check that had nothing to read stays unticked, answered `none owed: <why>` on its own box (`RECORD_CHECKS_OWED_BY_WORDS.box_none_owed`); enforced by `rust/maps/checks/src/research_boxes.rs` at the gate.
<!-- PROCESS: FEATURE_RUN_UNATTENDED.run_to_landing -->
- **Run the chain end-to-end, unattended** (GM 2026-08-15). A feature's files are externalized working memory - the same discipline that keeps a handoff to a human from dropping work: break it down, write it down, mark things off only when verified. The route is NOT stage-gate ceremony. When implementing a feature, run spec -> plan -> tasks -> implement straight through without pausing for GM approval between stages, answer each stage's own questions yourself, and record every resolved decision in the artifact where it arose.
<!-- PROCESS: FEATURE_RUN_UNATTENDED.costly_guess_asked -->
- **Stop-and-ask calculus** (GM 2026-08-15): interrupt the run ONLY when a wrong guess would be expensive to unwind - an hour-plus of implementation that might be thrown away buys a question first. When a choice is cheap to adjust after the fact, make the call, finish the task, report what was chosen, and offer the adjustment. **A question about how the PROCESS goes - a cap, a waiver, a stuck choice of route - goes to the round arbiter first** (`make arbiter-ask`; about a spec or plan review's round, with `REVIEW=spec|plan`, so an accept stands as that review's verdict - feature 409; a plan question whose SUBJECT names a task (`451-T79-third-plan-round`), or a round's `#T<n>`, is that task's: its section's blocks and its task verdict alone, every other block still owed - 451 T92; feature 379, GM 2026-10-10, `F379/request.md`, "Amendment 2 (2026-10-10, same session)"); a question about what to build stays the GM's. Asking beats redoing; redoing beats blocking on trivia. **This covers AMBIGUITY about what is wanted, and nothing else.** Difficulty in delivering something already known to be wanted is governed by the next rule, and there the answer is to keep working.
<!-- PROCESS: FEATURE_RUN_UNATTENDED.stop_on_evidence -->
<!-- PROCESS: FEATURE_RUN_UNATTENDED.blocked_part_passed -->
- **THE GM STARTS WORK AND LEAVES** (GM 2026-08-23, NON-NEGOTIABLE). His words: `F503/rulings-2026-08-23.md`, "THE GM STARTS WORK AND LEAVES (2026-08-23)". Stopping to ask "which of these should I do?" does not cost seconds of their attention - it costs the whole span until they return, and they come back to find the work where they left it. When a path forward exists, TAKE it; if one avenue is blocked, work the parts that are not. The only reason to stop is a belief, resting on evidence, that no approach is likely to do the thing at all - not that it is hard, that it is taking longer than expected, or that there are several ways to do it and one is nicer. The GM is not asked to choose among options: if the options list contains "fix it and make it work", that is the answer and it does not need confirming. Two limits: this is never a license to exceed ordinary authorized work or to reach for access, systems or actions not granted, and persistence means continuing to make PROGRESS, not continuing to make CHANGES - when stuck, the next step is a MEASUREMENT, not another speculative edit.
- **DO THE LITERAL THING; AN EXCEPTION IS NOT YOURS TO APPROVE** (GM 2026-08-24, NON-NEGOTIABLE). Asked for X, build X - never "X except where Y". This is the exact tension the project's own answer to a stage's open questions creates: sessions are told to answer their own questions rather than stop constantly, and the failure mode of that instruction is a session quietly resolving a question the GM had already answered. **The resolution is that exceptions are presumed wrong**: a good argument for one can always be made, and is no evidence that it is wanted. If one still looks necessary, an independent Opus subagent decides - given the GM's request VERBATIM - and the honest question to put to it is "am I carving out a case contrary to what I was told?". If it agrees, carry on and raise it with the GM once the implementation WORKS; the GM starts long work and comes back to a finished thing, so a mid-flight question costs them the whole span. The motivating case is a spec that said "farmhouses before lanes EXCEPT the connector and the field spur" when the GM had said "farmhouses before lanes".
<!-- PROCESS: FEATURE_RUN_UNATTENDED.changed_ruling_weighed -->
- **WORDS OF HIS THAT WOULD CHANGE A RULING ARE WEIGHED FIRST** (the GM, 2026-12-18, `F489/request/03-2026-12-17-a-hook-never-compiles-the.md`). The literal thing is still the rule, but a remark can read as a new requirement and not be meant as one: "a more limited form of coverage" was built as coverage in every builder, against his standing rule, and took 22% of their building and testing time for 18 hours. Before such words become a rule or code, find what stands and ask: which recorded ruling do they reverse, what would it cost by measure, does a narrower reading fit them, and can it be undone cheaply? Then take the first of these that fits:
  1. **Do it**: they reverse nothing on record.
  2. **Ask him**, through `escalation-check`: two readings stand, and a wrong guess would throw away an hour or more of work.
  3. **Leave it, and tell him so with the reason**: a narrower reading fits his words and keeps the ruling, or a measurement shows that it would do harm.
  4. **Do it, and tell him** that it was read as a change, what it replaces, and why that is or is not a good idea.

  Neither 3 nor 4 is ever done without telling him, in that turn's final message. Answers RN-211.
<!-- PROCESS: SPEC_REVIEWED_BEFORE_BUILD.independent_review -->
<!-- PROCESS: SPEC_VERDICT_READ_ONCE.ruling_stands -->
- **A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS, BY SOMEONE ELSE** (the same rule). Before implementation, hand the finished `spec.md` and the GM's request AS WRITTEN to an independent subagent: does this specify what was asked, and does it add anything that was not? Not the plan - a spec graded against its own plan is being checked for self-consistency, which a wrong spec passes. **The review ends at the first FAITHFUL**: there is no quota of rounds, and a spec already passed is not reviewed again until it is amended. **"This spec does more than was asked" is a finding like any other** (GM 2026-08-24, declining a tighter rule a session proposed): revised and reviewed again, with no stop of its own. Adjust and re-review up to **five** times; if the FIFTH round still returns changes, the round arbiter rules before a sixth (feature 379: never the GM first; its `accept` stands as the verdict at the review gate), because that many failures means a persistent misunderstanding another attempt will not find. The cap exists to end an argument going nowhere, NOT to cut off a review still finding new, smaller things each round. **Watch the number**: if features start hitting five, the drafting is the problem, not the cap. **THE CAP COUNTS THE INITIAL REVIEW ONLY** (GM 2026-09-12, `F503/rulings-2026-09-12.md`, "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS, BY SOMEONE ELSE (2026-09-12)"): the five rounds are the spec's first acceptance; a spec amended AFTER it was accepted - mid-implementation, because the design changed under measurement, or later - is re-reviewed on a counter reset to zero, five rounds again from the amendment, numbered as their own series in the spec's Review history.
<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.rule_in_its_owner -->
- **A domain's rules live with the domain** (GM 2026-08-15): each domain's working doctrine is in the `CLAUDE.md` of its directory, which loads itself there (`map-data/CLAUDE.md` is the example), and a rule that binds one domain alone belongs there, never in a document every session reads.

## A standalone task or a feature

Every task is one file, named by its id, which never changes. Why, with the numbers and what would reopen it: "Every task is a file of
its own" in [`process-decisions/part-11.md`](../process-decisions/part-11.md).

**Which it is.** Ask whether the work has a goal and an end of its own.

- **A feature's task** serves the goal of a feature that is open: file it there.
- **A standalone task** is an improvement or a fix that serves no open feature's goal: one small change, one of several separate fixes, a
  follow-up, a question that one measurement answers. It has no spec and no task cap, and needs no approval from the GM. Never open a
  feature, or a successor of one, to gather such tasks.
- **A new feature** is right where the work needs a spec: a goal several tasks reach together, or a choice to be judged against the GM's
  words before anything is built. It is filed only with their approval ("A feature is filed only with the GM's approval", above).

**What of it needs a compiler.** Ask two things of every task as it is filed, which `make task-add` asks too (the GM, 2026-12-25):

- **Does any of it need a compiler?** None (`LANDS_CODE=none`, or a `FILES=` of documents alone): it is filed as `docs`, for a builder that
  compiles nothing. Some (`LANDS_CODE="<what code>"`): it is one task, the quick documentation work in it included.
- **Would the part that needs none take tens of minutes?** `DOCS_MINUTES=<n>`, 0 where no part could be a task of its own. At 10 or more (a
  GUESS, the setting `docs-apart-min`) that part is a task of its own, filed first, with `WAITS=` only where one part needs the other.

**Is it a speed-up?** Work that makes something faster or cheaper has the type Speed-up beside its others. Where the title or the benefit
speaks of time, processor or memory and the types lack it, `make task-add` writes nothing until told: the type, or `SPEEDUP=no:"<why>"`.
<!-- PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at -->
A Speed-up names the figure it is to lower: `FIGURE=`, a name in `.settings/pace.json`, or `none:"<why no figure counts it>"`.

**Is it there to save tokens?** Work that lets a session or an agent spend fewer has the type Token-efficiency beside its others. Where the
title or the benefit speaks of tokens or context and the types lack it, the same is asked: the type, or `TOKENS=no:"<why>"`. A feature whose
aim it is names the tag `token-efficiency` in its spec's `**Affects**:` line.

**Filing one.** `make task-add` gives the id, writes the file and warns of a field it takes for a misspelling. It is filed with `SORT=`, the sort of work, and the questions of its types' lists go into the file, to be answered there before `make decide` and the hand-in (`docs/process/question-lists/answering.md`). Never write one by hand.

| | a feature's task | a standalone task |
|---|---|---|
| filed by | `make task-add F=498 KIND= RESEARCH= TITLE=` | `make task-add FORM=file KIND= RESEARCH= TITLE=`, with no `F=` |
| its id | `F498.T06` | `S118` |
| its file | in the feature's `tasks/` | in `specs/open/standalone-tasks/` |

The file opens with a header between two `---` lines: `id`, `title`, `kind`, `research` (`RESEARCH=`), and where they apply `type` (`TYPE=`), `waits-on` (`WAITS=`)
`touches` (`FILES=`) and `rule` (`RULE=`), the process rule that a tooling task serves, changes or adds
(`docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/`). Its plan section stands under the header. `make task-files` lists every such file, a malformed one with what is wrong.

**Working one.** The same commands work both, given the id: `make builder-brief`, `make plan-section`, `make decide`, `make builder-done`,
`make tick`, `make task-withdraw`. For a standalone task give `T=S118` and no `F=`. Closing moves the file to its `closed/` folder in the same
change. Who works a task, what is held and the order of the queue are never written in its file.

**References are ids.** Write `S118` for a standalone task, `F123.T118` for a feature's, `F123` for a feature and `F123/spec.md` for a file in
one, never a path, since closing moves the file. In a header a bare number or a lone `T118` is malformed; in prose "498 T06" is understood too.
`scripts/gates/l7r-gate.sh find <id>` prints the path to open.

**What goes straight onto `develop`.** `make file-staged` decides it, and its reply says which way a filing went.

- A filing of files under `specs/` alone goes onto `develop` at once, new or edited, waiting for no promotion: a new feature or task, and a
  change of a spec, a plan, a `request.md` or a task that stands.
- It waits for the next promotion where it carries a file outside `specs/`, takes one away, finishes a task, or edits what `develop` lacks
  or cannot merge cleanly. Such a filing waits whole, so file a new task apart from it
  (`docs/process/FILING_STRAIGHT_TO_DEVELOP/`).

## The trial form, dropped (438; dropped by 502 T20)

A question a measurement answers is a measurement task, whose list ([measurements.md](../question-lists/measurements.md)) opens by
asking what will be decided from it. The form's three last trials (456, 457, 458) were withdrawn unmeasured on 2026-12-22 on the GM's
sign-off (`F495/question-lists/checklists-in-use.md`, "Trial"). For where the time is before a performance measurement, `make work-budget` reads each stage's counted operations by function.
