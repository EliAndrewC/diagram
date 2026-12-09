# COORDINATOR_ONLY_ORCHESTRATES - The coordinating session talks to the GM and orchestrates; agents and builders do the work

**The rule.** In a clone with a builder pool, the main session does not build. A spec or plan amendment goes to the `spec-cycle`
agent, code and every file but its own few to a builder (`make builder-brief`), a carry to the lane, a long script over the event
logs to a measurement agent. A promise to do better is not enforcement: a guard holds it.

**Enforced by** `rust/guard/src/guards/coordinator_hooks.rs`, refusing the main session's:

- (a) write of a `spec.md` or `plan.md`;
- (b) write under `rust/` or `scripts/`;
- (c) `make carry`, `git merge` or `git cherry-pick` in its clone;
- (d) write of any other file but its own (`tasks.md`, `request.md`, the reviewer notes and their ledgers, the review ledger);
- (e) script over the event, pool or lane logs longer than a one-line read;
- (f) a subagent's edit of those files with no `BUILDER-BRIEF` line;
- (g) Read of a scratchpad file.

**Escape**, a reason of two words, recorded: `COORDINATOR_EDIT_OK` for (a), (b), (d), (e) and (f), and
`BUILDER_BRIEF_OK` in the dispatch for (f); `CARRY_HERE_OK` for (c); `SCRATCH_READ_OK` for (g).

**Trigger.** A refusal that misfires, or an escape used, as `make guard-log GUARD=coordinator` shows.

**Files here**

- `why.md` - load when changing, disputing or re-measuring the rule.
- `history.md` - load when tracing when a part was added.
- `measurements/` - load when re-measuring what the guard sees.
