Load this file when: working on the `task` crate's `builder_brief` modules (`builder_brief.rs`, `builder_brief/`).

# `rust/gate/crates/task/` - the `builder_brief` rows

These rows of the `task` crate's table were moved out of `CLAUDE.md` by its roll-over at make quick's md-size bar (477 T423);
[`../CLAUDE.md`](../CLAUDE.md) is the index and lists this part. A path a row names bare is under the crate's `src/` unless it
says otherwise; one entry a line, as there.

| crate | look here when | builds on |
|---|---|---|
|  | `builder_brief/handoffs.rs`'s `sources_of` (477 T410; `handoff_of` moved there beside it): a conversion's source notes, `<git common dir>/l7r-handoffs/<feature>-<tasks>-sources.md` (`docs/process/process-format.md`'s `source_notes`), named in a later brief's SHAPE line's place where written; its test `builder_brief/tests/sources.rs` |  |
|  | `builder_brief/procedure.rs` (485 T03): a tagged task's procedure, its opening check before the take, its `PROCEDURE` line |  |
|  | `builder_brief/waits.rs` (moved out of `builder_brief.rs` by 477 T155): the brief's refusals for a task's line - ticked, unlined, unpromoted; 477 T155: a line naming a target only `staging` holds, at a tree starting at `develop`, refused with its hand-in's promotion as its wait (the guard's `shared::builder_queue::policy::unpromoted::Staged`), and a target `develop` or `staging` holds sized as no new mechanism (`unpromoted::known`) |  |
|  | `builder_brief/checks_line.rs` (477 T407): the CHECKS line, a plan review waited on by `make wait-reply FORM=plan-review` |  |
|  | `builder_brief/built.rs` (477 T159): a brief (no lane repair) whose task's own line names standing evidence of being built - a `repair r<n>` a `done` line answers with a commit `staging`, `develop` or `origin/main` holds (not the task's own), or a `key <16 hex>` `docs/records/guard-messages.tsv` records PASS - is refused before a tree is taken, its `make task-withdraw` named; `BUILT_OK` briefs it anyway |  |
|  | `builder_brief/built.rs`'s `evidence` (477 T333): a repair is no evidence where the line says it left the task open (`LEFT_OPEN`: "left open by", "not fixed") or its done commit touches none of the files the line names (where it names any, by path or tail) - 477 T314 (take-main r430) and T306 (r429's fix-up) were refused so on 2026-12-09 |  |
|  | `builder_brief/run_held.rs` (477 T484): a hand brief (no `L7R_LANE_AGENT`) of a task whose run-list builder still lives - a `run-dispatch` move of the lane's log naming it, no `run-ended` move for its output file, its pid living with its marker (`l7r_shared::lane_wake::agent::lives`) - is refused before the take, naming that builder's marker, pid, output and tree; the runner's run-list brief is an ordinary one its pool log line marks no runner's, so 468 T153's rule missed it (477 T480's b5, 2026-12-13); the lane's `dispatch::run::DISPATCHED` and `ENDED` read its constants; its test `builder_brief/tests/runner.rs` |  |
|  | `builder_brief/alive.rs` (477 T489): a hand brief whose tasks a pool tree holds refused where a builder of the asking session (`CLAUDE_CODE_SESSION_ID`) whose brief names that tree moved its transcript within `LIVE_SECS` (the guard's `shared::builder_brief::live`), `HOLDER_OK` its escape; the runner's own brief passes (477 T484's side); its test `builder_brief/tests/alive.rs` |  |
