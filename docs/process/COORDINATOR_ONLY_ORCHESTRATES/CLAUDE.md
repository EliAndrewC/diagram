The coordinating session talks to the GM and orchestrates; agents and builders do the work

**The rule.** In the coordinator's tree, with a builder pool standing, the main session does not build.

- `main_session_alone`: every rule but `unbriefed_edits` judges the main session alone, not a subagent or the lane's runner;
- `pool_required`: a tree with no builder pool, or none resolved, passes every rule.

**Enforced by** `rust/guard/src/guards/coordinator_hooks.rs`, refusing the main session's:

- `spec_and_plan_writes`: write of a `spec.md` or `plan.md`;
- `code_writes`: write under `rust/` or `scripts/`;
- `carries`: `make carry`, `git merge` or `git cherry-pick` in the coordinator's tree;
- `other_writes`: write of any file but its own: `tasks.md`, `request.md`, the reviewer notes, their ledgers, the review ledger;
- `git_writes`: git write of a file those rules hold, by the paths the command names, judged as an Edit's;
- `log_scripts`: script over the event, pool or lane logs longer than a one-line read;
- `unbriefed_edits`: a subagent's edit of those files with no `BUILDER-BRIEF` line;
- `scratchpad_reads`: Read of a scratchpad file.

**Let through:**

- `small_doc_edits`: an Edit of a held `.md` doc of at most `SMALL_LINES` lines and `SMALL_BYTES` bytes a side, no quotation
  changed, not a generated file, a pool map's notes or a test fixture;
- `git_discards`: a git discard, the committed text put back, of a file `other_writes` holds.

**Escapes**, a reason of two words, recorded: `CARRY_HERE_OK` for `carries`, `SCRATCH_READ_OK` for `scratchpad_reads`,
`COORDINATOR_EDIT_OK` for the rest, and `BUILDER_BRIEF_OK` in the dispatch for `unbriefed_edits`.

- `edit_permit`: `COORDINATOR_EDIT_OK` in any Bash command opens the Edit and Write tools for `PERMIT_SECONDS`;
- `escapes_separate`: `COORDINATOR_EDIT_OK` and `CARRY_HERE_OK` do not cover each other, and a token with no reason opens nothing.

**Trigger.** A refusal that misfires, or an escape used, as `make guard-log GUARD=coordinator` shows.
