# Inventory, unit f: the rules of ours in the Spec Kit files this feature deletes

Load this file when: you need the ruling on a rule this project wrote into a Spec Kit skill, script, setting or template, or which
templates are ours (feature 496 T06; plan D2; spec FR-007, US3 scenarios 2 and 3).

**What was read**: the tree at commit `120dd190c6`. Line numbers below are its files'. Nothing is deleted or moved by this file.

## How the files were found

The sha256 of each of the 54 tracked files under `.specify/` and `.claude/skills/` was matched against the two manifests Spec Kit wrote at
its install (`.specify/integrations/claude.manifest.json`, `speckit.manifest.json`; 19 entries), on 2026-12-18.

- **5 are as installed** and hold nothing of ours: `speckit-taskstoissues/SKILL.md`, `check-prerequisites.sh`, `setup-tasks.sh`,
  `checklist-template.md`, `constitution-template.md`.
- **7 are not judged here**: `constitution.md` (units a to e), `affects.json`, and five of our templates, which stay (below).
- **42 are changed or in neither manifest**, 250,539 bytes, the figures plan D2 gives. Each was read. Our lines were told from Spec
  Kit's by each file's diff from its first commit, `0eea0aa9b8` (2026-05-27); the changed ones stood at their manifest hash there.
  A file in neither manifest and never changed since is taken as Spec Kit's own.

## How a rule was ruled

By unit a's rules ([its head file](a-verify-and-workflow.md), "How a rule was ruled") and unit c's on a check an agent makes. "No check
found" rests on searches of `docs/`, `scripts/`, `rust/`, `.claude/` and the `Makefile` on 2026-12-18, not on a reading of every process
decision. A rule another unit rules too takes that row's ruling, and the row names it. **part-1** is
`docs/process/spec-kit-and-reviews/part-1.md`.

## Counts

| file | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| `speckit-specify/SKILL.md` | 10 | 4 | 6 | 0 |
| `extensions.yml` and the scripts | 5 | 2 | 0 | 3 |
| `tasks-template.md` | 25 | 9 | 9 | 7 |

No row rests on a RETIRED mark, so all 10 dropped rows are for T08 to rule on: SC-03, SC-04, SC-05, TT-01, TT-03b, TT-05b, TT-07d,
TT-09b, TT-11b and TT-13c.

## `.claude/skills/speckit-specify/SKILL.md`

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| SP-01 | 85-87 | no feature branch (GM 2026-07-27) | enforced | `NO_LOCAL_BRANCHES`: "a local branch made by hand is refused"; `rust/guard/src/guards/no_branch_hooks.rs` |
| SP-02 | 87-90 | a session exports `SPECIFY_FEATURE=NNN-slug`, the directory's own name | wanted | Home: `docs/process/worktrees/part-4.md`, "NO FEATURE BRANCHES"; stands there with `SPECIFY_FEATURE_DIRECTORY`, which this file leaves out. Its reasons there are how `common.sh` and `setup-plan.sh` read the two, which go. T11, 2026-12-19: stands in the home named, unchanged. |
| SP-03 | 94-95 | a feature's number comes from `make claim SLUG=` (GM 2026-09-07) | enforced | DW-03: `rust/gate/crates/author/src/claim.rs` |
| SP-04 | 95-96 | it is never computed by scanning `specs/` | wanted | DW-04. Home: `docs/process/worktrees/part-3.md`, "Concurrent sessions"; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| SP-05 | 101 | a slug the claim refuses is renamed, not forced | enforced | the same `claim.rs`: it refuses a slug not in kebab case or in use ("pick another") and has no option to force one |
| SP-06 | 102 | `PEEK=1` only looks, and is not used in place of the claim | wanted | Home: that section, its item 1; stands there ("looks without claiming"). T11, 2026-12-19: stands in the home named, unchanged. |
| SP-07 | 97-98, 105 | the directory is the claim, and the claim makes it | enforced | `claim.rs`: "THE CLAIM IS THE DIRECTORY", made before the lock is released |
| SP-08 | 116 | the GM's request is saved verbatim as the feature's `request.md` | wanted | Home: part-1, beside "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS", which lacks it. Not enforced: `spec-fidelity` stops where it is handed a paraphrase (XVI-05), but no check was found that the file is there or holds his words. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "The route", its step 2, which T15 wrote. |
| SP-09 | 169 | a speed feature's requirements hold maps to the research, not to identical output, unless identity is what is right, as in a cache (GM 2026-10-18) | wanted | Home: `docs/process/efficiency-tooling/part-4.md`, "Speed work may ALWAYS change maps"; stands there. `CLAUDE.md` says it too. T11, 2026-12-19: stands in the home named, unchanged. |
| SP-10 | 170 | a port's or any change's requirements hold it to working, never to its bytes; that the same code and seed give the same output is another matter (GM 2026-11-18) | wanted | XIII-04, XIII-06 and XIII-10. Home: the same part-4, the next bullet; stands there. `spec-fidelity`'s contract asks for a requirement that breaks it to be changed; nothing refuses one. T11, 2026-12-19: stands in the home named, unchanged. |

## `.specify/extensions.yml` and the scripts

| id | file, place | the rule | ruling | ground, or home |
|---|---|---|---|---|
| SC-01 | `extensions.yml`, the `before_specify` note | no feature branches, Spec Kit's work included; a worktree's branches are the tools' own | enforced | SP-01; the header of `no_branch_hooks.rs`, which keeps `staging`, `develop` and a handout's `task/` branch to the tools |
| SC-02 | `create-new-feature.sh`, "THROUGH THE ONE ALLOCATOR" | the script takes its number from the claim, not from a scan of its own | enforced | SP-03. With the script gone the claim is the one thing that numbers a feature |
| SC-03 | the same comment | a number given by hand is a deliberate re-use of a claim, and is honored | dropped | an option of the script, which goes. `make claim RENUMBER=` is how a number is changed on purpose. T08, 2026-12-19: stays dropped, on this ground. |
| SC-04 | `extensions.yml`, the same note | Spec Kit's scripts, run in a worktree, find that worktree and not the checkout | dropped | it is about scripts that go, and so does its test, `rust/gate/crates/author/src/speckit/tests/worktree.rs`. T08, 2026-12-19: stays dropped, on this ground. |
| SC-05 | `setup-plan.sh`, "Never over an existing plan" | an existing `plan.md` is never replaced by the template | dropped | `setup-plan.sh` is the one thing found that copies the template. If the route T15 writes has a tool that copies one, the rule is wanted again, in that tool. T08, 2026-12-19: stays dropped with its script; a tool T15 writes that copies a template refuses to replace an existing file, as T15's line now says. |

`common.sh`'s changes (449 T143: the gate read in place of Python, an uncalled function deleted) say how it was ported and hold no rule.

## `.specify/templates/tasks-template.md`

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| TT-01 | 21-25 | a task that adds a check, a placement rule or a number carries its cycle plan in its own text | dropped | DW-34. The steps it lists stay, in DW-30 to DW-33. T08, 2026-12-19: stays dropped, on this ground. |
| TT-02 | 27-32 | every task says `research: rendering` or `research: physical` when it is made (GM 2026-08-27) | enforced | XII-21a: `rust/gate/crates/task/src/task_add.rs` writes the line |
| TT-03a | 32-46 | a `physical` task is not complete until its research boxes are ticked: the pass, `source-reader`, recorded and cited, `quote-check`, `source-applicability` | enforced | XII-21b: `rust/gate/crates/checks/src/checks/documents/research_boxes.rs` and the tick's refusal |
| TT-03b | 33 | and they are ticked in that order | dropped | nothing found reads the order, and `make task-add` writes the boxes in another (recorded and cited last). T08, 2026-12-19: stays dropped, on this ground. |
| TT-04 | 34-35 | where `research/` already answers it, the pass is ticked with the pointer | wanted | XII-21c. Home: part-1, "Every task is classified"; stands there. XII-21c names the doctrine as a home that lacks it: T10 takes one of the two. T11, 2026-12-19: stands in the home named, unchanged. |
| TT-05a | 38-39 | "recorded and cited" means the finding in `research/`, the rule where it lives, the label and the sources | wanted | Home: `docs/guidance/research/research-doctrine/part-4.md`, "Every rendering decision is recorded in one of five classes"; stands there but for the sources. T11, 2026-12-19: stands in `docs/guidance/research/research-doctrine/part-4.md`, the sources added. |
| TT-05b | 36-37 | every source carries a READ or SUMMARY-ONLY label | dropped | replaced by XII-18a and XII-20a: a source is cited only once read, so none is cited on a summary. T08, 2026-12-19: stays dropped, on this ground. |
| TT-06 | 41-44 | a source is judged before its numbers, claims or details reach a map or a rule (GM 2026-09-07) | wanted | XII-22d. Home: the record's rules, "A source is judged before it is used"; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| TT-07a | 48-57 | a `research record` feature does not close until each question it changed has a checked claim, or a line saying no code decides it and what was searched (GM 2026-10-10) | enforced | `rust/gate/crates/claims/src/claims/impl_check.rs`, asked by `rust/gate/crates/cohort/src/close_check.rs` |
| TT-07b | 48-50 | and the feature has a task for it, after its research tasks | wanted | Home: `research/CLAUDE.md`, "A finding is checked against the code before its feature closes", which has the lookup and not the task. His words: see below. T11, 2026-12-19: stands in `research/CLAUDE.md`, and in the doctrine's part 4, which names where his words stand. |
| TT-07c | 55-56 | the check fixes no code unless the spec asks, and a DRIFTED verdict is a result, not a failure | wanted | Home: the same section; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| TT-07d | 54-55 | a claim on code outside the hamlet scope, the magistracy's `compound_model.py`, enters the index too | dropped | that file is deleted (`rust/mode_a/src/compound.rs`: "THE PYTHON IS DELETED"). T08, 2026-12-19: stays dropped, on this ground. |
| TT-08a | 59-65 | prose and code use American spellings and hyphens only, but for the GM's writing and quotations | enforced | `HOUSE_STYLE_CORRECTED` |
| TT-08b | 59-63 | whoever writes is reminded of it before writing (GM 2026-09-12) | wanted | Home: `scripts/container/builder/common.md`, "House style", which every builder reads first; stands there, and in `CLAUDE.md`. `make task-add` writes no such line on a task, though his words ask for a checklist item: see below. T11, 2026-12-19: stands in the home named, unchanged. |
| TT-09a | 67-72 | a spec's first review reads all of it; a later round reads what changed and looks for contradictions, and does not read the rest again | enforced | `LATER_ROUND_READS_DIFF`, which hands the round the diff; the contract of `spec-fidelity-verify` |
| TT-09b | 67-70, 72-78, 86-87 | a review task names its round, its items, its changed passages and its mode (GM 2026-09-12) | dropped | the same decision has the tooling put them in the round's prompt. The GM, 2026-09-14, two days later: "I want this all to be automatic since instructions are not reliably followed". T08, 2026-12-19: stays dropped, both requests weighed: on 2026-09-12 the GM wanted it explicit because a mention is not followed, and on 2026-09-14 wanted it automatic for the same reason; the tooling now writes it into the round's prompt. |
| TT-10a | 80-83 | a figure reaches a reviewer as a record that can be run again; one with no key or label makes the round `NOT-REVIEWABLE`, which spends no round (GM 2026-09-13) | enforced | `spec-fidelity`'s contract, "FIGURES: re-run them"; `SPEC_LINTED_BEFORE_REVIEW` finds one with no key |
| TT-10b | 84 | `make quick` is run before the review, since its spec lint finds the same for nothing | wanted | Home: `docs/process/reviews/part-1.md`, which was not seen to say it. The lint runs in `make quick` and at the push; nothing found makes it run before a dispatch. T11, 2026-12-19: stands in `docs/process/reviews/part-1.md`, "Invoking a review agent". |
| TT-11a | 89-95 | no task is ticked or pushed while the plan's review is missing or older than the plan (GM 2026-09-13) | enforced | `PLAN_REVIEWED_BEFORE_TICK.tick_held`, `push_held` |
| TT-11b | 89, 97-99, 150 | the review is the feature's first task | dropped | a plan is now judged by block, each task's section at that task (`PLAN_REVIEWED_BEFORE_TICK.tick_scope`), so no one task at the start can stand for it. T08, 2026-12-19: stays dropped, on this ground. |
| TT-12 | 92-93 | its reviewer is given `request.md` verbatim, the spec and the plan, and finds the decisions itself | enforced | `spec-fidelity`'s contract, MODE 4, "find the decisions yourself" |
| TT-13a | 127-137 | a generator feature's phase is two tasks, the reference settlement and then the pool; one with the first alone is unfinished | wanted | VI-14. Home: `docs/guidance/engine/loop.md`. T11, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature", which T09 wrote. |
| TT-13b | 131-134 | `make maps` picks the scope itself | enforced | VI-15: `rust/gate/crates/pool/src/maps.rs` |
| TT-13c | 137-138 | `make done` re-checks the whole pool, so a forgotten second half costs no correctness | dropped | VI-20b: not so of the hamlet pool at `rust-only`. VI-20a keeps it for the Mode A pool. T08, 2026-12-19: stays dropped, on this ground. |
| TT-14 | 140-144 | at its close a generator feature reads the bypasses logged during it and says whether each was justified | wanted | VI-19. Home: `GUARD_ESCAPE_STATES_REASON`. T11, 2026-12-19: stands in `docs/process/GUARD_ESCAPE_STATES_REASON/decision.md`, which T09 wrote. |

## The words these rows quote

| row | the GM's words | date | they stand in |
|---|---|---|---|
| TT-07a, TT-07b | "every feature of this type should have a task in which we look up whether or not our implementation conforms" | 2026-10-10 | `specs/378-research-findings-checked-against-code/request.md` |
| TT-08b | "we can have that as a checklist item in advance as well as having an automated check for it" | 2026-09-12 | `specs/236-catch-mistakes-early-and-cheaply/request.md` |
| TT-09b | "it would not be enough to simply mention in our spec hit constitution that you should not do that. We would need the checklists in the tasks to be very explicit about the fact that that is how this works." | 2026-09-12 | `specs/236-catch-mistakes-early-and-cheaply/spec.md`, quoted |
| TT-11a | "Yes please implement the plan-stage gate as a feature" | 2026-09-13 | `.claude/agents/spec-fidelity.md`, `specs/243-plan-decisions-reviewed-before-tasks/request.md` |

None is lost with these files.

## The templates, ruled ours or unused

The search, run 2026-12-18, once for each name:
`git grep -lE '<name>(\.md)?' -- ':!.specify/scripts' ':!.specify/extensions' ':!.specify/integrations' ':!.claude/skills/speckit-*' ':!specs' ':!docs/records'`.
A template is ours where something outside Spec Kit's commands and scripts reads the file (spec US3 scenario 2).

| template | ruling | what reads it |
|---|---|---|
| `trial-template.md` | ours | `rust/gate/crates/author/src/trial.rs` (`make trial`) |
| `derivation.md` | ours | `rust/gate/crates/trials/src/measure/work_budget_bundle/derivation.rs` |
| `phase-checklist.md` | ours | `rust/gate/crates/land/src/land/cheap.rs` |
| `plan-template.md` | ours | `rust/gate/crates/checks/src/checks/documents/docs_mechanism.rs`, a check |
| `spec-template.md` | ours | `rust/gate/crates/checks/src/checks/spec_figures/tests.rs`, a test |
| `tasks-template.md` | unused | named only in captured commands under `tests/hooks/fixtures/` |
| `checklist-template.md` | unused | named only by a row of `docs/settings/process-citation-baseline.jsonl` |
| `constitution-template.md` | unused | nothing |

## For the tasks that follow

- **T15**: once the commands go, no tool or live document was found that starts a spec from `spec-template.md` or a plan from
  `plan-template.md`; `/speckit-specify`, `create-new-feature.sh` and `setup-plan.sh` do it today. The route it writes says whether a
  writer copies them.
- **T16**: the baseline row naming `checklist-template.md` goes with that file, and `reads` in `rust/gate/crates/author/Cargo.toml`
  names two scripts that go.
- **T12 and T13**: the comment on `no_branch_hooks.rs`'s refusal and the bullet in `worktrees/part-4.md` explain the exports by Spec
  Kit's scripts.

## Files that hold no rule of ours

| files | what was found |
|---|---|
| the skills `speckit-analyze`, `-checklist`, `-clarify`, `-constitution`, `-implement`, `-plan`, `-tasks` | our one change, 2026-06-08: long dashes made hyphens |
| `speckit-git-commit`, `-feature`, `-remote` | the same |
| `speckit-git-initialize`, `-validate` | never changed |
| `extensions/git/`: `README.md`, `speckit.git.commit.md`, `speckit.git.feature.md`, `speckit.git.remote.md` | the same change to hyphens |
| the other 13 files of `extensions/git/`, and `extensions/.registry` | never changed |
| `common.sh` | see "`.specify/extensions.yml` and the scripts" |
| `init-options.json`, `integration.json`, the two manifests, `workflow.yml`, `workflow-registry.json` | never changed |

The other five are the files the three tables above rule. In them, what is not in a row is Spec Kit's own text or says how a
script works.
