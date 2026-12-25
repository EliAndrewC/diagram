# The list: every rule ruled dropped

Load this file when: you rule on, or look for, a rule that goes with the constitution or a Spec Kit file and moves nowhere (feature 496
T07, T08; spec FR-002). [The list's head file](../list.md) says how it was made, what its short names mean and what it leaves out.

**On** says what the ruling rests on: `RETIRED`, the text's own mark, or **judgment**, for the session to rule on in T08.

## Unit a, Principle VI and the Development Workflow

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| VI-08 | the roll census, its roster, and its failing a roll that reaches no line of its own | the constitution marks it RETIRED: the census and `tests/rolls.py` went with pytest (449 T213) and nothing replaces them. The aim is VI-07. `test-cost.md` still describes the roster as a gate; T09 corrects it with VI-07 | RETIRED |
| VI-20b | the same: the hamlet pool | not so today: at `rust-only` `make done` rolls no pool hamlet, and at `integrated` its reference step is the reference map. The later rule for what it rolls is VI-09's seeds | **judgment** |
| VI-26 | the Python bookends: the snapshots and their bands, the seed set, the trend read before starting, `perf-log` | the constitution marks them RETIRED, gone with the Python engine (444 T39); `PERF_BOOKENDS_REQUIRED` and `PERF_CALL_COUNTS_GATED` record it. What stands is VI-23 to VI-25 | RETIRED |
| VI-28 | every landing is a real merge commit with its parents | no longer how work lands: of the last 300 first-parent commits on `origin/main`, 217 have one parent and 83 two (measured 2026-12-18, `git log --first-parent --format=%P`). What it protected is VI-27. `docs/process/worktrees/part-3.md` and the message of `repo_safety_hooks.rs` repeat the sentence; T13 and T12 correct them if it stays dropped after T08 | **judgment** |
| DW-01 | significant features start with `/speckit-specify` and run Spec Kit's commands | the commands are deleted by this feature (spec FR-006); the route that replaces them is T15's to write | **judgment** |
| DW-02 | principles are enforced at the plan's Constitution Check | the constitution goes, and no code reads that section (a search of `rust/`, `scripts/` and `.claude/`, Spec Kit's skills left out). Each line of the plan template's check follows its own rule's ruling (spec US4 scenario 2) | **judgment** |
| DW-13 | a paid or long run the tooling was about to start is recorded even when a switch stopped it | the paid remote runs it was written for are gone (`PAID_CI_RUN_CONDITIONS`: "that remote path was deleted, not ported"), and no document or tool was found that asks for this | **judgment** |
| DW-14 | while the scope switch is locked no per-task review runs; the review runs at acceptance and at unlock | the scope switch was retired by feature 185 (`docs/process/switches.md`); when a review is owed is now `REVIEW_OWED_ON_OCCASION`'s | **judgment** |
| DW-18 | a test with a quick form runs it in `make quick` and its full form at the gate | the constitution marks it RETIRED: `make quick` runs no test and no crate's test has two forms. `docs/process/efficiency-tooling/part-3.md` says "the rule stands for what replaces them"; T13 corrects that line if it stays dropped after T08 | RETIRED |
| DW-19b | the `tooling` marker and its hash | went with pytest, as the text says | **judgment** |
| DW-20 | the bad-map corpus replays at the gate | marked RETIRED: `pool/regressions/` is gone | RETIRED |
| DW-21 | a proof of tooling (a cache is faithful, a roster complete) runs at the gate alone | it divided `make quick` from the gate, and `make quick` runs no test today | **judgment** |
| DW-23 | three test trees, and the directory decides when a test runs | gone with pytest, as the text says: a crate's tests live in the crate | **judgment** |
| DW-25 | a sweep of seeds is no gate test: one roll of each engine path at merge, the sweep under `FULL=1` and on AWS | superseded by the GM's later approval (VI-09): `make done` rolls 200 fresh seeds of each field form at `rust-only`. The Mode A sweep runs in the gate too (VI-20a) | **judgment** |
| DW-26b | the same for a test's roll, and `GATE_NO_CACHE=1` | marked RETIRED: the test-roll cache went with pytest | RETIRED |
| DW-28 | a kept sweep runs a subset by default and its full form under `EXHAUSTIVE=1`, the docstring dating its last green | the mechanism went with pytest, as the text says, and no crate's test has a subset form | **judgment** |
| DW-34 | a task that adds a check, a rule or a record carries these steps in its own text | only `tasks-template.md` does it, which nothing of ours reads (plan D2). The steps themselves stay (DW-30 to DW-33) | **judgment** |
| DW-36 | memory entries follow the harness's rules and agree with the constitution | the harness's own prompt governs memory, and the constitution it must agree with goes; no document of ours was found that needs it | **judgment** |
| DW-38 | subagents are used for parallel generation and for work that needs a large context | replaced by what is done now: `COORDINATOR_ONLY_ORCHESTRATES`, under which "agents and builders do the work", whatever its size. Added by T07 | **judgment** |

## Unit b, Principles X and XVIII and the Technical Standards

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| X-04d | where practical a `test:` commit precedes the `feat:` or `fix:` one | not how work is committed: a builder hands in one commit, and none of the 15,782 commits on `origin/main` since 2026-11-01 opens `test:` (measured 2026-12-18, `git log --format=%s`). The clause says the order of work is the principle, and that is X-04a | **judgment** |
| X-05c | the engine code the Rust port replaces is exempt, each file listed with its reason (GM 2026-11-02) | the Python engine is gone and `docs/settings/coverage-exempt.json` has no entry. `rust-tooling.md`: "no Rust file is ever exempt". The decision stays in `COVERAGE_FLOOR_FULL`. The GM's words: see below | **judgment** |
| X-07 | no exception is swallowed: re-raise, log or handle a known type | the principle's opening binds this clause to the Python, and no Python file is left in the code (a few inline lines in three scripts: TS-01). Nothing says the same of a Rust error thrown away; whether to want that is for T08 | **judgment** |
| X-08 | no `print` in production code | as X-07: it binds the Python alone, and printing is how the Rust tools, all command-line programs, answer | **judgment** |
| X-12c | a function is measured in statements, never raw lines | replaced, as the clause says: the Rust cap "counts LINES, not logic units" | **judgment** |
| TS-01 | the Python is 3.14, the container's own | no Python file of ours is left in the code: the last the text names, `scripts/gates/codeid.py`, is deleted. Three scripts still run a few inline lines on the system's `python3` (`scripts/take-tip.sh`, `scripts/gates/review-tree.sh`, `scripts/container/install-onnxruntime.sh`), and none asks for a version | **judgment** |
| TS-03 | `l7r/` never gains an `__init__.py` | it kept Python's import of the webapp's half of `l7r` working, and no Python file is left under `l7r/` to import. The test that held it (`tests/test_namespace_portion.py`) went with pytest. `l7r/diagram/CLAUDE.md` still states the rule and names that test: T09 corrects it if this stays dropped after T08 | **judgment** |
| TS-04 | tests live under `tests/`, laid out as the source is | not so since pytest went: `tests/CLAUDE.md` says "The tests are Rust: each crate's own", and `tests/` holds the guard suites and fixtures | **judgment** |
| TS-07 | what is left of `pool/regressions/` awaits the GM's ruling | the directory is gone; DW-20 rules on the same corpus | **judgment** |

## Unit c, Principles XII and XIX

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| XII-09d | where the record is silent or contradicts itself, the GM rules | replaced by the GM's words of 2026-10-25, held by `escalation-check`'s test 5: on a choice the record is silent on, the session "takes a knob rolled per settlement, or the algorithmically easier route, and says which - never the GM". The doctrine still states the old rule ("only if it is silent does the GM rule", and its part 1, step 4): T10 corrects both if this stays dropped after T08. What XII-08a asks of a question that does reach him stands | **judgment** |
| XII-14a | `/speckit-plan` records both gates in its Constitution Check | the command and the constitution both go with this feature (spec FR-004, FR-006). What the gates ask is XII-01 to XII-05 | **judgment** |
| XII-15b | an entry ends with a `**Sources:**` line | replaced by the footnotes (XII-17a) and by feature 292: the record's rules say "no `Sources:` roster". `research-record-rules/part-2.md` still says the roster stays: T10 corrects it | **judgment** |
| XII-15g | findings older than the rule are re-sourced when next revisited, not wholesale | its occasion is past: the sweep of 2026-09-06 brought the record's 780 footnotes under the rule (`research-record-rules/part-2.md`), and what still lacks a source carries an absence note | **judgment** |
| XII-16c | the interactive map's references modal links each source | replaced by the GM's ruling of 2026-09-05 (feature 180): "instead of listing individual sources on the references modal, we will list the questions which we asked and researched", and those pages link the sources. `l7r/diagram/interactive/CLAUDE.md`, "The references are QUESTIONS, not sources", holds it. Added by T07 | **judgment** |
| XII-19b | the note names the language and the translator | replaced by the GM's ruling of 2026-09-29 (feature 292), which the record's rules quote: this project is presumed the translator, the language is the original's own, and only another translator is named | **judgment** |
| XIX-07a | every plan's Constitution Check asks the principle | the Constitution Check goes with the constitution (plan D5). What it asks is XIX-01 to XIX-06 | **judgment** |

## Unit d, the opening, Principles XIII to XVI and Governance

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| OP-01 | every specification, plan, implementation and review complies with the constitution's principles | a rule about the constitution itself, which goes. Each principle's own rules are ruled on their rows | **judgment** |
| OP-02 | a principle's number is never reused; one that does not apply is kept in place and marked | it keeps citations by numeral true, and T12 and T13 repoint every one (spec FR-005). For the records left citing a numeral, git history holds the text | **judgment** |
| GV-01 | where the constitution conflicts with other guidance it wins; where it is silent, `CLAUDE.md` decides | one side of the conflict goes. What is canonical after it is the GM's own answer, below. No document was found that says which of two live documents wins; T08 may want that said | **judgment** |
| GV-02a | the GM approves every amendment of the constitution | there is nothing left to amend | **judgment** |
| GV-03 | an amendment is made through `/speckit-constitution`, with a Sync Impact Report | the command goes (spec FR-006) and the report is the change log, carried nowhere (spec FR-004) | **judgment** |
| GV-04 | after an amendment the files depending on it are reviewed and updated | it names the templates and guidance that depend on the constitution. For a process decision, the like is `make claims-owed KIND=process`, which names the citing code owed a check | **judgment** |
| GV-05 | the version: MAJOR, MINOR, PATCH, and none for upkeep (GM 2026-09-06) | no versioned document is left. The GM's words stand in no other file: see below | **judgment** |
| GV-06 | every plan has a Constitution Check, and one that fails is revised before its tasks | as DW-02 (unit a): no code reads that section, and each line of the plan template's check follows its own rule's ruling (spec US4 scenario 2) | **judgment** |
| GV-08 | generated content is checked against Principles III and VII before it joins a pool | it is of the generated prose of gm-assistant's pools (relics, names, vows), which this repository does not hold. Principles III and VII are unit e's; if it rules either wanted, this follows it | **judgment** |
| XIII-19 | the plan's Constitution Check records the principle | as GV-06: the check goes with the constitution | **judgment** |
| XV-07 | a `/goal` means go on until it is met or shown impossible, and a report of progress is no stop | what it asks is XV-01 and XV-02. No document of ours gives `/goal` a rule, and none was found that needs one | **judgment** |

## Unit e, Principles I to V, VII to IX, XI and XVII

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| I-01 | UI work is verified at the GM's own viewport, at 100% and 200% browser zoom, before it is done | marked NOT APPLICABLE IN THIS REPOSITORY. The mark's reason, "not browser pages", is no longer so: see the head file's "For T08" | **judgment** |
| I-02 | no clipped text or visuals; sizes of sticky elements, click targets and text | as I-01 | **judgment** |
| I-03 | no unbalanced columns, no large empty region | as I-01 | **judgment** |
| I-04 | a UI change owes contact sheets at four viewports and a DOM audit with no issue | as I-01. No such audit was found here | **judgment** |
| I-05 | and a review pass from the user's side of the page | as I-01. `frontend-review` is gm-assistant's agent; none of that name is in `.claude/agents/` | **judgment** |
| II-01 | frontend work uses the `frontend-design` plugin, one clear direction a page, no default typeface | marked NOT APPLICABLE, with Principle I's reason, and the same doubt. `.claude/settings.json` still turns that plugin on | **judgment** |
| II-02 | Japanese-themed pages pair a display serif, a body serif and a mincho face: Fraunces, EB Garamond, Shippori Mincho | as II-01. None of the three names was found in `docs/`, `scripts/`, `rust/`, `l7r/` or `.claude/` | **judgment** |
| II-03 | one dominant tone and a sharp accent; the palette; a departure is deliberate | as II-01. Neither the paper nor the vermilion hex value was found there | **judgment** |
| III-01 | recurring content is one markdown file an entry, with YAML frontmatter, under a skill's `pool/<category>/`, carrying a category and a clan | of gm-assistant's skills. The only skills here are Spec Kit's; `pool/` here holds maps, whose files `docs/guidance/engine/pool.md` describes | **judgment** |
| III-02 | a pool entry is reusable: it names no specific city, and a clan only where one is implied | as III-01, and against what this pool is: each of its maps is one named place | **judgment** |
| VII-01 | an instance of a pooled kind is generic by default: no city, no campaign-tied samurai, no coordinates | as III-02. Its kinds (relics, names, temples, vows) are gm-assistant's | **judgment** |
| VII-02 | specific scoping only when the user asks for it | as VII-01 | **judgment** |
| VII-03 | content scoped for a session stays out of the pool until it is de-localized | as VII-01 | **judgment** |
| VIII-02 | doubt about the supernatural is carried by thin evidence and soft claims, not by distance | of relics and vows, which are written in gm-assistant: its `relic` skill holds both halves ("Avoid claims that are easily falsified") | **judgment** |
| IV-02 | which home: guidance in the skill's `SKILL.md`, setting reference in its directory, else where the content leans | those skills and directories are gm-assistant's. Which home his words take here is IV-01's | **judgment** |
| IV-03 | `/notes/canonical-source.txt` is the one duplicate allowed | no such file is in this repository | **judgment** |
| XI-03 | long vowels are written out, `ou` and `uu`, with no macron | not how this repository writes: 209 files of the modals and the research questions hold a macron vowel (measured 2026-12-18, `grep -rlP '[ōū]'` over `l7r/diagram/interactive/assets/modals` and `research/questions`). It is the convention of gm-assistant's relics, and stands in its `relic` skill | **judgment** |

## Unit f, Spec Kit's files

| id | the rule | why it no longer matters | on |
|---|---|---|---|
| SC-03 | a number given by hand is a deliberate re-use of a claim, and is honored | an option of the script, which goes. `make claim RENUMBER=` is how a number is changed on purpose | **judgment** |
| SC-04 | Spec Kit's scripts, run in a worktree, find that worktree and not the checkout | it is about scripts that go, and so does its test, `rust/gate/crates/author/src/speckit/tests/worktree.rs` | **judgment** |
| SC-05 | an existing `plan.md` is never replaced by the template | `setup-plan.sh` is the one thing found that copies the template. If the route T15 writes has a tool that copies one, the rule is wanted again, in that tool | **judgment** |
| TT-01 | a task that adds a check, a placement rule or a number carries its cycle plan in its own text | DW-34. The steps it lists stay, in DW-30 to DW-33 | **judgment** |
| TT-03b | and they are ticked in that order | nothing found reads the order, and `make task-add` writes the boxes in another (recorded and cited last) | **judgment** |
| TT-05b | every source carries a READ or SUMMARY-ONLY label | replaced by XII-18a and XII-20a: a source is cited only once read, so none is cited on a summary | **judgment** |
| TT-07d | a claim on code outside the hamlet scope, the magistracy's `compound_model.py`, enters the index too | that file is deleted (`rust/mode_a/src/compound.rs`: "THE PYTHON IS DELETED") | **judgment** |
| TT-09b | a review task names its round, its items, its changed passages and its mode (GM 2026-09-12) | the same decision has the tooling put them in the round's prompt. The GM, 2026-09-14, two days later: "I want this all to be automatic since instructions are not reliably followed" | **judgment** |
| TT-11b | the review is the feature's first task | a plan is now judged by block, each task's section at that task (`PLAN_REVIEWED_BEFORE_TICK.tick_scope`), so no one task at the start can stand for it | **judgment** |
| TT-13c | `make done` re-checks the whole pool, so a forgotten second half costs no correctness | VI-20b: not so of the hamlet pool at `rust-only`. VI-20a keeps it for the Mode A pool | **judgment** |
