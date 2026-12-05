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
- [ ] T127 the status line's lane segment, the GM's format (2026-12-05): drop the builder count (he sees builders as subagents); show what he cannot see - the correctness tier as '<n> promoting since HH:MM, <m> waiting' (n: the changes in the snapshot under check; m: staging's changes after its freeze; HH:MM the snapshot line's local time, no date or am/pm; 'tier idle' with nothing to promote), and the lane in the same shape ('lane-<n> <stage> <k> since HH:MM, <j> waiting'); counts as the tier's and lane's own 'changes' (a builder's hand-in is one commit; file-staged filings, take-main merges and ejection reverts are not hand-ins and are counted as the tier counts them, each kind named in the code's doc); the line changes only when a count or a start changes (no running clock) - AMENDED (the GM, 2026-12-05, docs/process-decisions.md 'The two stages are PROMOTION and VALIDATION'): the words are the GM's - promotion (staging -> develop) and validation (develop -> main), never 'tier' or a tier number; an idle promotion reads 'promotion queue empty', an idle validation 'validation queue empty'; e.g. '3 promoting since 11:55, 2 waiting · lane-201 validating 6 since 11:50, 1 waiting'
      research: rendering
- [ ] T128 the GM's terms in the docs' definitions (docs/process-decisions.md 'The two stages are PROMOTION and VALIDATION', amended 2026-12-05): CLAUDE.md:98 'The three branches' and docs/worktrees.md 'The three branches and the switch' (:120-145) and :20's table row say PROMOTION for staging -> develop (the correctness tier's checks run in order to promote) and VALIDATION for develop -> main (the lane's batch, its gate and review checks part of it); 'land' and 'check' used generically; no rename of a command, knob or code name; the correctness tier keeps its name for the checks
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
