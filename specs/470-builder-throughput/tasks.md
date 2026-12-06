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
- [ ] T168 the tier review of batch lane-225: finding f293 (edge, on 2586baa00d, 470 T166; carried, not fixed in place, 468 T165) - The new headless margin (`dev/audits/builder-agent.md` threshold, "at least 6k under 32,973") is still almost impossible to fail, which was f219's complaint. The builder estimated the user file's share at "~1.5k" (5,638 bytes ÷ 3.8). The same file's measurement line records it at 2,250 tokens (`--settings claudeMdExcludes`: 30,551 → 28,301). With the measured figure, the case where omitClaudeMd did nothing is about 5.95k (T101's ~3.7k plus 2,250). That is 50 tokens under the 6k margin, and the BEFORE band alone is 32,078–34,320. A day of headless launches can therefore clear the margin on noise. Fix: derive the margin from the measured 2,250. Put it between ~5.95k (no effect) and ~8.15k (the root's ~5.9k plus 2,250), about 7k, and correct the "~1.5k" and "~7.4k" figures in the reasoning.
      research: rendering
- [ ] T169 the tier review of batch lane-225: finding f294 (edge, on 9a42657cf7, 470 T162; carried, not fixed in place, 468 T165) - The task line asks to "log each empty segment with its cause and exit". In the new design a blank segment happens when the kept line is past STALE and the refresh has not finished within WAIT. `--cached` then exits 0 with nothing on stdout, so `usage_cap.py`'s `failures.log` records only "exit 0, empty". The real cause is written nowhere: the line's age, or a refresh that hung, panicked or never started. The detached `--refresh` has its streams sent to `/dev/null` and its exit is dropped. Fix: have `kept::shown` say why it shows nothing (the line's age, whether a refresh started or finished) on stderr, or in a log under `l7r-lane/`. Name that edit in the report if `usage_cap.py` must capture it.
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
