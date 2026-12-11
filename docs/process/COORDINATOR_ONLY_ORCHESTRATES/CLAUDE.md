The coordinating session talks to the GM and orchestrates; agents and builders do the work

**The rule.** In the coordinator's tree, with a builder pool standing, the main session does not build. A spec or plan amendment
goes to the `spec-cycle` agent, code and every file but its own few and a small doc edit to a builder (`make builder-brief`), a
carry to the lane, a long script over the event logs to a measurement agent.

**Who and where:**

- `main_session_alone`: every rule but `unbriefed_edits` judges the main session alone; a subagent's call and a session the
  lane's runner started pass;
- `pool_required`: a tree with no builder pool, or none resolved, passes every rule.

**Enforced by** `rust/guard/src/guards/coordinator_hooks.rs`, refusing the main session's:

- `spec_and_plan_writes`: write of a `spec.md` or `plan.md`;
- `code_writes`: write under `rust/` or `scripts/`;
- `carries`: `make carry`, `git merge` or `git cherry-pick` in the coordinator's tree;
- `other_writes`: write of any other file but its own (`tasks.md`, `request.md`, the reviewer notes and their ledgers, the review
  ledger);
- `git_writes`: git write of a file those rules hold, every git form whose paths the command names, judged as an Edit's;
- `log_scripts`: script over the event, pool or lane logs longer than a one-line read;
- `unbriefed_edits`: a subagent's edit of those files with no `BUILDER-BRIEF` line;
- `scratchpad_reads`: Read of a scratchpad file.

**Let through, its own:**

- `small_doc_edits`: a SMALL Edit of a `.md` doc that `code_writes` or `other_writes` holds - at most `SMALL_LINES` (6) lines and
  `SMALL_BYTES` (1,200) bytes a side, no quotation changed, not a generated file, a pool map's notes or a test fixture - told its
  filing, `make file-staged MSG="<subject>" FILES="<the doc>"`, onto `staging` with no task or builder. A doc it still refuses (a
  Write, a shell write, a larger edit) is told this route first, then a builder's.

**Escape**, a reason of two words, recorded: `COORDINATOR_EDIT_OK` for `spec_and_plan_writes`, `code_writes`, `other_writes`,
`git_writes`, `log_scripts` and `unbriefed_edits`, and `BUILDER_BRIEF_OK` in the dispatch for `unbriefed_edits`; `CARRY_HERE_OK`
for `carries`; `SCRATCH_READ_OK` for `scratchpad_reads`.

- `edit_permit`: for the Edit and Write tools, `COORDINATOR_EDIT_OK` stated in any Bash command opens a permit of
  `PERMIT_SECONDS` (600);
- `escapes_separate`: `COORDINATOR_EDIT_OK` and `CARRY_HERE_OK` do not cover each other, and a token with no reason opens nothing.

**Trigger.** A refusal that misfires, or an escape used, as `make guard-log GUARD=coordinator` shows.
