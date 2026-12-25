# The list: every rule ruled enforced, units d to f

Load this file when: you look for what holds a rule of those units once its text is deleted (feature 496 T07; spec FR-002).
[The list's head file](../list.md) says how it was made, what its short names mean and what it leaves out.

## Unit d, the opening, Principles XIII to XVI and Governance

| id | the rule | what enforces it |
|---|---|---|
| GV-07a | a green `make done` is what shows code complies | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen" |
| GV-07b | a shipped map carries its review record | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`, its second part. Owed on an occasion, not by every map |
| XIII-02a | nothing lands that turned a check of the gate red | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen" |
| XIII-05a | a drawn output passes its checks | `PUSH_NEEDS_GREEN_GATE`, for what the gate draws: `make seeds`, which "refuses while any fails", and the Mode A sweep (`rust/mode_a/src/pool_sweep.rs`) |
| XIII-05b | and holds its research claims | `RESEARCH_CLAIMS_CHECKED`: the index "refuses the push on a claim owed a check or a finding the delta introduced". The claims switch stands at `report` (2026-12-18), where claims are reported and do not refuse |
| XIII-17a | a waiver is the round arbiter's to grant, never the session's (GM 2026-10-10) | `ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first`: "any other process stop - a cap, a waiver, a stuck choice of route - is `make arbiter-ask SUBJECT= WHY=` before the GM; no guard enforces it". Held by the decision alone |
| XIV-06b | a defect a plan section leaves says why, and the open task it is filed as | `PLAN_LINTED_BEFORE_REVIEW`, its deferral form: refused is an item that defers a defect "without why it is not fixed here, the task it is filed as and the open task it lands before" |
| XV-01a | a session does not stop with its feature's work open and nothing running | `SESSION_SET_DOWN_CHECKED`: such a session "is told to go on or set the feature down"; a dispatched builder by `BUILDER_STOPS_READY_TO_LAND` |
| XV-02b | where "fix it and make it work" is among the choices it is the answer, and is not put to the GM (GM 2026-08-23) | `GM_ESCALATIONS_FILTERED`: "A required fix is never put to the GM". His words of 2026-08-23 stand in no other file: see below |
| XVI-02a | an exception written into a spec or a plan is ruled on by an independent agent, never by its author | `SPEC_REVIEWED_BEFORE_BUILD`; `PLAN_REVIEWED_BEFORE_TICK.tick_held`. The contract's MODE 2 and MODE 4 look for the exceptions the author did not label |
| XVI-04a | a spec is reviewed against the GM's words by an independent agent, or its work does not land | `SPEC_REVIEWED_BEFORE_BUILD`: "the shipping refuses work whose spec review is missing"; `scripts/gates/review-gate.sh`, its first part |
| XVI-05 | the reviewer is given the request as written, not the plan or a paraphrase | the contract, MODE 2: "If the caller supplies only a plan, a summary, or a paraphrase, STOP and say so" |
| XVI-06 | its question: does the spec implement what was asked, and does it add anything that was not | the contract, MODE 2, questions 1 and 2 |
| XVI-08 | past five rounds the round arbiter rules, and its `accept` stands as the verdict (GM 2026-08-30, 2026-10-10) | `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`: "a spec review's 5"; `SPEC_ROUND_CAP` in `rust/guard/src/guards/review_round_hooks.rs`; `SPEC_VERDICT_READ_ONCE`: "an arbiter's ruling on the spec as it reads now" |
| XVI-10a | an amendment of an accepted spec is reviewed again on five fresh rounds (GM 2026-09-12) | `LATER_ROUND_READS_DIFF`: the round within the pass, "restarting at a recovered FAITHFUL"; the same guard's `new_pass` |
| XVI-14 | a round arbiter's ruling reaches the GM only as a `for_gm` question that `escalation-check` keeps | `GM_REVIEW_AFTER_LANDING`: "a ruling's prose handing him a decision without `for_gm` is refused"; `rust/gate/crates/arbiter/src/arbiter.rs`. It stands in Principle XIII too. Added by T07 |
| XVI-15 | the agent that rules on an exception or a spec runs on Opus | `TIERS` in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`, which pins `spec-fidelity` and `spec-fidelity-verify` to `opus`. The pin names no version (the text says Opus 5). Added by T07 |

## Unit e, Principles I to V, VII to IX, XI and XVII

| id | the rule | what enforces it |
|---|---|---|
| I-06a | the author is not the only reviewer: a map or a sheet, on its occasion | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`. Live documents cite Principle I for this alone |
| V-01a | text between the SOURCE markers is never changed by an agent: an Edit whose anchor lies wholly inside a block, or a Write that drops or alters one | `GM_SOURCE_BLOCKS_UNEDITABLE`: "a session never edits it"; `rust/guard/src/guards/source_block_hooks.rs` |
| V-02 | only the GM changes such a block, or an agent he has told to | the same guard's escape, `SOURCE_EDIT_OK`, refused with no reason: "Say what they told you"; recorded, by `GUARD_ESCAPE_STATES_REASON`. That the reason is his is not checked |
| V-03 | a block is a frozen excerpt: one that differs from `l7r.md` today is not corrected, and no sync is excepted | V-01a's guard refuses it like any other edit, and its message says so: "Drift is EXPECTED". `decision.md` does not say it, so T11 may carry the sentence there |
| IX-02a | nothing contradicts the setting the notes establish, a named Fortune, clan or figure included: a particular modal | `modal-research`: "nothing contradicts the GM's canon the bundle carries"; its answer is owed at the push (`RECORD_CHECKS_OWED_BY_WORDS`, `scripts/gates/entry-gate.sh`) |
| XVII-01 | no session creates or edits a README (GM 2026-08-24) | `README_WRITTEN_BY_GM`: "A session writes no README in the project's tree"; `rust/guard/src/guards/readme_hooks.rs`. The GM's words stand whole in no live file but the constitution: see below |
| XVII-02 | the one exception is the GM's to make, and is never silent | the same decision: "The escape is `README_OK` with a reason quoting the GM", recorded by `GUARD_ESCAPE_STATES_REASON`. That the reason is his is not checked |

## Unit f, Spec Kit's files

| id | the rule | what enforces it |
|---|---|---|
| SP-01 | no feature branch (GM 2026-07-27) | `NO_LOCAL_BRANCHES`: "a local branch made by hand is refused"; `rust/guard/src/guards/no_branch_hooks.rs` |
| SP-03 | a feature's number comes from `make claim SLUG=` (GM 2026-09-07) | DW-03: `rust/gate/crates/author/src/claim.rs` |
| SP-05 | a slug the claim refuses is renamed, not forced | the same `claim.rs`: it refuses a slug not in kebab case or in use ("pick another") and has no option to force one |
| SP-07 | the directory is the claim, and the claim makes it | `claim.rs`: "THE CLAIM IS THE DIRECTORY", made before the lock is released |
| SC-01 | no feature branches, Spec Kit's work included; a worktree's branches are the tools' own | SP-01; the header of `no_branch_hooks.rs`, which keeps `staging`, `develop` and a handout's `task/` branch to the tools |
| SC-02 | the script takes its number from the claim, not from a scan of its own | SP-03. With the script gone the claim is the one thing that numbers a feature |
| TT-02 | every task says `research: rendering` or `research: physical` when it is made (GM 2026-08-27) | XII-21a: `rust/gate/crates/task/src/task_add.rs` writes the line |
| TT-03a | a `physical` task is not complete until its research boxes are ticked: the pass, `source-reader`, recorded and cited, `quote-check`, `source-applicability` | XII-21b: `rust/gate/crates/checks/src/checks/documents/research_boxes.rs` and the tick's refusal |
| TT-07a | a `research record` feature does not close until each question it changed has a checked claim, or a line saying no code decides it and what was searched (GM 2026-10-10) | `rust/gate/crates/claims/src/claims/impl_check.rs`, asked by `rust/gate/crates/cohort/src/close_check.rs` |
| TT-08a | prose and code use American spellings and hyphens only, but for the GM's writing and quotations | `HOUSE_STYLE_CORRECTED` |
| TT-09a | a spec's first review reads all of it; a later round reads what changed and looks for contradictions, and does not read the rest again | `LATER_ROUND_READS_DIFF`, which hands the round the diff; the contract of `spec-fidelity-verify` |
| TT-10a | a figure reaches a reviewer as a record that can be run again; one with no key or label makes the round `NOT-REVIEWABLE`, which spends no round (GM 2026-09-13) | `spec-fidelity`'s contract, "FIGURES: re-run them"; `SPEC_LINTED_BEFORE_REVIEW` finds one with no key |
| TT-11a | no task is ticked or pushed while the plan's review is missing or older than the plan (GM 2026-09-13) | `PLAN_REVIEWED_BEFORE_TICK.tick_held`, `push_held` |
| TT-12 | its reviewer is given `request.md` verbatim, the spec and the plan, and finds the decisions itself | `spec-fidelity`'s contract, MODE 4, "find the decisions yourself" |
| TT-13b | `make maps` picks the scope itself | VI-15: `rust/gate/crates/pool/src/maps.rs` |
