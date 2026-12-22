# Tasks - feature 502, 500's and 501's successor at their task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/02-t16-to-t17.md`
- `tasks/03-t18-to-t35.md`
- `tasks/04-t36.md`
- `tasks/05-t23-to-t47.md`
- `tasks/06-t43-to-t51.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T54 [kind: local/tooling] the plan review's bundle omits what a split document holds: make plan-delta leaves out plan/*.md and spec/*.md parts (503) and the decisions files a plan links (507), so its reviewer rules on an index
      research: rendering
- [ ] T55 [kind: local/tooling] a documentation or research session's own script fails by itself before it fills the container: on 2026-12-22 at 20:58 UTC 503 T37's python script grew to 2.5 GiB, in use reached 11.3 of 12 GiB with memory stalled 58% of the time, and memguard killed it (it was already running again). These sessions count as light because they compile nothing, yet nothing limits their scripts. The coordinator's stopgap caps python3 at 2.5 GiB of address space through a wrapper on the session's PATH; build it into the launches of light builders and page sessions, the figure measured over their scripts, the refusal naming a smaller way
      research: rendering
- [ ] T56 [blocking] [kind: local/tooling] a plan.md section repeated byte for byte is read as one section by land_carry's split, and two different sections under one heading are still refused: on 2026-12-22 develop's 502 plan.md held T44's stub eleven times, all identical (crossed filings, T46), and that alone kept check-3588's green of 58.9 minutes from being promoted until the round arbiter allowed one hand move (ask:promote-3588)
      research: rendering
- [ ] T57 [kind: local/tooling] [procedure: process-decision-conversion] conversion 21 of the rollout: `AGENT_MODEL_BY_WORK_KIND` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T58 [kind: local/tooling] [procedure: process-decision-conversion] conversion 22 of the rollout: `AGENT_SHARED_PROMPT_IN_FILE` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T59 [kind: local/tooling] [procedure: process-decision-conversion] conversion 23 of the rollout: `AGENT_STALL_REPORTED` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T61 [kind: local/tooling] [procedure: process-decision-conversion] conversion 24 of the rollout: `ARCHIVE_READ_BEFORE_WEB` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T63 [kind: local/tooling] [procedure: process-decision-conversion] conversion 25 of the rollout: `BUILDER_BRIEF_FROM_TOOLING` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T64 [kind: local/tooling] a tree's handout files the clone's sync merge through the program that holds land: rust/gate/crates/task_tree/src/builder_tree/env.rs runs its own executable with 'land', and since the gate's programs were split that is l7r-gate-task, which answers 'no subcommand land', so every launch is refused while the coordinator's tree is ahead of staging (14 documentation launches on 2026-12-22); every other place in the split programs that runs its own executable with another program's command is found and put right with it
      research: rendering
- [ ] T66 [kind: local/tooling] [procedure: process-decision-conversion] conversion 26 of the rollout: `BUILDER_STOPS_READY_TO_LAND` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T62 [detection] [bugfix] [kind: local/tooling] the agent-stall guard never sees an agent a workflow launched: scan in rust/guard/run_state/src/guards/agent_stall_hooks.rs reads the session's subagents directory alone, and a workflow's agents write under subagents/workflows/wf_<id>/ (1,008 of the 4,104 agent transcripts under ~/.claude/projects, counted 2026-12-22), so one that stalls is reported at no prompt though AGENT_STALL_REPORTED covers every background agent; scan those directories too, with a test, and mend docs/process/iteration-loop/part-2.md, which still says the pairing guard asks the pending mode (no guard does)
      research: rendering
- [ ] T67 [blocking] [kind: speed/tooling] [benefit: 20 min/day, l7r-tools/build.log and check-3590 and check-3591's attempt logs, 2026-12-22 21:46Z to 22:43Z: 7 to 10 minutes of waiting at the start of each of two promotions] a promotion never waits for its tools behind a build of an older staging tip that may not use the reserved compile places: tools_staging (scripts/hooks/lib/tool-source.sh) starts staging's build detached with L7R_BUILD_CRITICAL removed, it holds staging/lock while it waits in line for one of the 4 common places, and the promotion's own wait (tools_staging_wait), which is marked critical, can only ask for that lock: on 2026-12-22 check-3591 stood more than 10 minutes behind a build of 4b99e5a2ac that had waited over 15 for a place and whose tip was already old. A marked waiter's own build runs at once, or the build in line takes the waiter's mark or gives up its lock; and a build still in line whose tip staging has moved past starts over at the new tip
      research: rendering
- [ ] T69 [kind: local/tooling] a grep whose pattern repeats a part more than 200 times (.{0,2600} and its like) is refused before it runs, the refusal printing the same search in Python's re: on 2026-12-22 at 22:51Z a research session's grep -o with .{0,2600} grew to 2.7 GB on one question page and stopped every container for most of a minute, until memguard killed it; measured on a file of 20 lines of 7 KB, a count of 100 takes 5 MB, 600 takes 89 MB and 8 s, 2600 passes 1.5 GB, and Python's re takes 10 MB and 0.09 s. The session's own grep is a shell function, so a wrapper on PATH does not hold it
      research: rendering
- [ ] T70 [kind: local/tooling] [procedure: process-decision-conversion] conversion 27 of the rollout: `CHECK_PASS_OWES_LEDGER_ROW` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T60 [bugfix] [kind: local/tooling] agent-prefix-hooks refuses a prompt identical to an earlier one where another kept prompt shares its block: `verdict` in rust/guard/session/src/guards/agent_prefix_hooks.rs skips only the row it equals and goes on to compare the older and newer rows of its type and model, so after A, then B passed on AGENT_PREFIX_OK with the same 2,000+ characters, A sent again is refused, though the decision passes a prompt identical as a whole (383 T46, plan D41); and `finding` calls two prompts identical when their first 65,536 characters (CAP) are. Pass a prompt equal to ANY kept row before comparing runs, equality judged on the whole prompt (its length or hash kept beside the cut text); changes `AGENT_SHARED_PROMPT_IN_FILE.identical_prompt_passes`; found by 502 T58, read from the code
      research: rendering
- [ ] T76 [kind: local/tooling] [procedure: process-decision-conversion] conversion 28 of the rollout: `CLAIMS_REFUSAL_ROUTED_EARLY` (the GM, 2026-12-22, approving the full rollout: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T68 [kind: docs/tooling] give rust/guard/run_state/src/guards/blocked_fetch_hooks.rs (feature 312) its process ident: a blocked domain is never fetched, cited or archived, and a page's earlier attempts are told before a fetch; today it cites only GUARD_MESSAGE_TERSE.list_capped, and docs/process/ARCHIVE_READ_BEFORE_WEB/CLAUDE.md says both have no owner (found by 502 T61)
      research: rendering
