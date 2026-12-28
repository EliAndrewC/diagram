# `plan`: what a plan section owes before its task is ticked

`l7r-gate plan <verb>`, and the same questions asked in process by the tick, the hand-in and the landing. The rules are the process decisions
each file cites as `PROCESS:`; a file's head comment says how it works and why. `src/plan.rs` holds every verb. In `src/plan/`:

| open | for |
|---|---|
| `sections.rs`, `sections/digests.rs` | a plan read into task sections and blocks, and their digests |
| `status.rs` | which blocks a review still owes |
| `status/scope.rs` | which of them a tick or a push asks |
| `status/kept.rs`, `status/stubs.rs` | the record read at this tree's texts; a stub's leaving, which asks no new review |
| `lint.rs`, `lint/` | what `make decide` refuses before a review: `deferral.rs`, `perf_line.rs`, `task_line.rs` (the GM's words on a task's line) |
| `defer.rs` | the escape `DEFER_FORM_OK=` |
| `approach.rs` | the Approach block, answered before a tick and again after a trigger |
| `template.rs` | the section `make task-add` writes |
| `checklist.rs` | the filing checklist that stands in for the review where no code lands |
| `inside.rs` | a task built inside another's section, `Built here:` |
| `folded.rs` | a finding noted under an open task's box |
| `bundle.rs`, `bundle/` | what a reviewer is given: `cited.rs` (the texts its blocks cite), `rounds.rs`, `rulings.rs`, `task_lines.rs`, `rule_history.rs`, `other_requests.rs` |
| `record.rs` | `make plan-verdict` |
| `history.rs`, `history/index.rs`, `once.rs` | earlier texts of a block, their index on disk, and each file read once a call |
| `elsewhere.rs` | the tree that holds a text the verdict was written on |
| `task.rs`, `task/pushed.rs` | the active task, the plan's archive, and what a push asks |
| `show.rs` | `make plan-section` |
| `split.rs` | `make archive-split`, `plan-split`, `request-split` |
| `questions/answers/should.rs`, `speed_aims.rs` | a speed-up's sum asked for and told to its judge; `make speed-aims`, whether the sums hold |
| `engine_edit.rs` | whether an edit touches the engine |

A task whose procedure replaces the plan review: `procedure.rs` judges it on its close-out. The verbs that write that close-out are the
crate above, [`plan_procedure`](../plan_procedure/CLAUDE.md), which answers `l7r-gate plan` and hands every other verb here.
