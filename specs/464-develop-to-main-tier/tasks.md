# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T179 the tier review of batch lane-163: the fix-up f9bcca78be's own finding f219 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The audit's threshold can't fail. Its second clause compares "the first day's builder median" with the general-purpose Agent median of 40,804. But the audit's own `command` also counts headless `--agent builder` transcripts, and headless builders already started at a 32,973 median before this change. A day with mostly headless builders therefore clears "at least 4k under" even if `omitClaudeMd` did nothing. The first clause (paired probe at least 1.5k under) is already met by the recorded 2,193, so it tests nothing on the first audit either. Fix: compare each launch kind with its own "before" median (Agent 40,804, headless 32,973), each with its own margin.
      research: rendering
- [ ] T180 the tier review of batch lane-163: the fix-up f9bcca78be's own finding f220 (scope, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - No task tracks the gap the fix-up found, that `omitClaudeMd` still lets the user's `~/.claude/CLAUDE.md` (5,638 bytes) into a headless `--agent builder` launch. It is only written into `dev/audits/builder-agent.md` and `common.md`, and the GM's purpose for T103 was to "tightly control how much got loaded into each subagent". Fix: file it as a task under 470, so the work outlives this batch's record.
      research: rendering
