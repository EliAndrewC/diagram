The coordinating session talks to the GM and orchestrates; agents and builders do the work

- `main_session_alone`: every rule but `unbriefed_edits` holds the main session alone, not a subagent or the lane's runner;
- `pool_required`: a tree with no builder pool resolved passes every rule.

**Refused** in the coordinator's tree by `rust/guard/src/guards/coordinator_hooks.rs`, the main session's:

- `spec_and_plan_writes`: write of a `spec.md`, a `plan.md` or a part under `plan/`;
- `code_writes`: write under `rust/` or `scripts/`;
- `carries`: `make carry`, or `git merge` or `git cherry-pick` of a revision, in the tree; `--abort` and `--continue` pass;
- `other_writes`: write of any file but `tasks.md`, `request.md`, the reviewer notes and the ledgers;
- `git_writes`: git write of a held file, judged by the paths it names;
- `log_scripts`: a read of the event, pool or lane logs past one pipeline of `ONE_LINE_COMMANDS` commands, a loop or an
  interpreter;
- `unbriefed_edits`: a subagent's Edit or Write of a held file with no `BUILDER-BRIEF` line;
- `scratchpad_reads`: Read of a file in any Claude scratchpad, not only the session's own.
- `archive_merge`: write under a feature's `archive/` while a merge is in progress in the tree (its `MERGE_HEAD`), no
  escape passing it; the route is `git merge --abort`, then `make archive-split F=<feature>`.

**Let through:**

- `small_doc_edits`: an Edit of a held `.md`, never a spec or plan, of at most `SMALL_LINES` lines and
  `SMALL_BYTES` bytes a side, no quotation changed or added, not a generated file, pool notes or fixture;
- `git_discards`: a git discard, the committed text put back, of a file `other_writes` holds; a conflict side or another
  revision is no discard.

**Escapes**: `CARRY_HERE_OK` for `carries`, `SCRATCH_READ_OK` for `scratchpad_reads`, `BUILDER_BRIEF_OK` in the dispatch for
`unbriefed_edits`, `COORDINATOR_EDIT_OK` for the rest but `archive_merge`, which has none.

- `edit_permit`: `COORDINATOR_EDIT_OK` used in a Bash command opens the Edit and Write tools for `PERMIT_SECONDS`;
- `escapes_separate`: `COORDINATOR_EDIT_OK` and `CARRY_HERE_OK` do not cover each other; a token with no reason is refused.
