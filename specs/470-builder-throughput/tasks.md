# Tasks - feature 470, builder throughput: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, the pool trees, pre-warm, build slots, briefs and handouts, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 470 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `470 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T86 T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T93 the tier review of batch lane-160: the fix-up f216bf13f9's own finding f210 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - `from` takes `log[i+1].utc` whether or not that later handover read this session's transcript, but `carried` reads it only when `log[i]` has a `transcript` field, which every line written before T89 lacks (both lines in this clone's log.jsonl, session c6fd72d1, lack it). Resuming such a session after another session's handover drops its GM words between `log[i].utc` and `log[i+1].utc`, which the read from `since` before this fix-up kept. Fix: use `log[i+1].utc` only when `log[i]["transcript"].as_str() == Some(transcript.as_str())`, otherwise `since`, and add a fixture case with an own line that has no `transcript`.
      research: rendering
- [ ] T94 the tier review of batch lane-160: the fix-up f216bf13f9's own finding f211 (scope, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The commit adds an empty `468-t147-done.log` at the repo root (another task's marker file, not part of this fix and unused). Fix: `git rm 468-t147-done.log`.
      research: rendering
- [ ] T96 the tier review of batch lane-161: the fix-up cc8c6ada24's own finding f213 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - In `rust/guard/src/guards/pool_idle_hooks/handover.rs`, the last assertion of `a_fresh_coordinator_after_clear_is_handed_the_latest_handover_once` ("a handover whose file is gone is handed to no one") still logs the gone file under session `"s2"`. The new session check in `take` (`session.json` notes `s1`) now returns `None` before the file is ever looked at, so the assertion passes without testing a missing file. The shared test was fixed for the same reason (s2 became s1); this one was not. Fix: log that line as `{"session": "s1", "tokens": 252_000, "file": gone}` so the missing file is what it rejects.
      research: rendering
- [ ] T105 the prompt cache order (the GM's rule, docs/process-decisions.md 2026-12-04): every launch writes ~20k tokens of prefix fresh - builders read 11.7-13.0k of system prompt and tools, then write the rest (environment and working directory, both CLAUDE.md files, gitStatus, the brief); defined agents often read 0 and write 7-14k (scratchpad cache-headless-vs-subagent.md, cache.py). Put what is stable first: find the Claude Code settings or launch shape that keep the working directory and git status out of the early prompt or after CLAUDE.md (disabling the git status block; launching from one fixed directory and naming the tree in the brief's last line), apply it to the lane's headless launches (rust/gate/crates/lane/src/dispatch.rs, dispatch/builder.rs) and to the in-session dispatch, keep each brief's fixed text ahead of its task-specific lines, and measure first-request cache_read before and after per launch kind
      research: rendering
- [ ] T106 [bugfix] the sampler's build-slot step-down undid the GM's 5-builder trial within 10 minutes: builders set to 5 at 12:45:22Z (his words: 'Yes please start the trial'; docs/process-decisions.md, 'The 5-builder trial, judged on task throughput alone': slot waits are reported, never deciding), and at 12:55:47Z l7r-builders-auto.json stepped the count to 4, 'build-slot waits over 6 min a tree-hour for 10 min (26.0 now)' (rust/gate/crates/measure/src/measure/sampler/adjust.rs, SLOT_LINE 6.0 and SLOT_DOWN_S 600, both GUESS). Exactly the GM's worry: 'going back down to 4 builders anyway because some other metric gets worse even if it's not the one we actually care about'. Add a recorded knob (make tiers SET=, with REASON) that turns the slot-wait reason off as a step-down cause while keeping memory, process slots and host io as hard reasons; set it on for the trial and give the step back at once; report the slot-wait minutes the trial then pays, as a reported figure
      research: rendering
- [ ] T108 [bugfix] the pool-idle Stop guard demands a handout that make builder-tree will refuse: 2026-12-04 ~13:20-13:35Z, after take-main repair r213 landed on staging but before the correctness tier moved develop, every builder-brief was refused ('at start-base develop, origin/main could not be merged onto develop's tip'), yet the guard blocked three Stop turns in a row naming a free tree and a pick (463 T148, 468 T153), each answered only with POOL_IDLE_OK - forced turns that needed no decision (the GM's hook-chatter rule, 449 port-talk fifty-first message). The guard runs the handout's own base check (merge-main onto develop) and stays quiet while it would refuse, naming the wait once
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T107 builder-brief-hooks refuses a marked builder dispatch sent as general-purpose/claude/no type, naming subagent_type builder (rust/guard/src/guards/builder_brief_hooks.rs; T103 made .claude/agents/builder.md but only a note of make builder-brief asks for it, so a general-purpose builder still loads both CLAUDE.md files, 27,859 bytes)
      research: rendering
