# TASK_TICK_BRANCH: history

Append-only: one dated entry a change.

## 2026-12-08

Made by feature 477 T198, label `RULED`: the GM's interim ruling of 2026-12-08 (`specs/477-lane-builder-followups/request.md`,
"2026-12-08 - a task's box ticks when it reaches develop"), pending the process review he named, as all idents await. No existing
ident covered which branch a tick happens on, so nothing was reversed. The tick moved from the develop-to-main batch's landing
(`land/ticks.rs`) to the correctness tier's promotion (`snapshot/promoted.rs`). Until this landed, the session ticked promoted
tasks by hand.
