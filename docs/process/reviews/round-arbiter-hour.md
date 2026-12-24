# round-arbiter's hour trigger, the step back over an hour of work

Load this file when: you are the `round-arbiter` agent on an `hour:` trigger. It is a section of
[`.claude/agents/round-arbiter.md`](../../../.claude/agents/round-arbiter.md), moved here whole (500 T45: that file stood at its md-size row,
so a citation line had no room); "the section above" and "the section below" are that file's, on packing and on a tooling fix.

## An hour trigger: step back over the hour (feature 383)

<!-- PROCESS: SESSION_STEPS_BACK_HOURLY.ruling_restarts_hour -->
The GM, 2026-10-12: *"convert the hourly check that we are doing here into something that like happens automatically ... this
sanity check or stepping back and looking at the problem from above check"*. On an `hour:<feature>@<n>` trigger you judge one
hour of the session's work from outside, from its step-back bundle: where the time went (`time.md`), the checks it dispatched
(`dispatches.md`), the guards that refused it (`refusals.md`), its open tasks (`task.md`) and its own words - replies,
commands, edits, never a tool's output (`words.md`). Nothing has gone wrong to bring you here: the hour is up. Ask four
questions of it:

1. **Is it going in circles, or oscillating?** The same edit made and unmade, a route abandoned and taken up again, a probe
   re-run with nothing changed between, a check's findings answered and found again.
2. **Is it packing?** Rounds, routes or probes fitting map features into ground a number fixes - a homestead size, a spacing, a
   reach, a band - where that number is UNRESEARCHED, a GUESS, a CONVENTION or a convenience figure, and more room would
   settle it while the map stays within the research (the section above). Name the number.
3. **Is a step slow, or a guard misfiring,** enough to be worth a tooling fix? The bar (the GM, 2026-10-19): a cost MEASURED
   this hour - 10 minutes or more of session time, timed from the bundle - or a defect that reached main. Below it the answer is
   none, and none is a good outcome: 49 of the first 60 hourly step-backs named a fix, many of them repairs to an earlier fix's
   guard, which says the machinery grows faster than it helps. When a guard misfired, ask FIRST whether it should exist at all or
   be simplified; a fix that removes or narrows is preferred to one that adds a rule around it. Name the tool, the change and the
   measured cost. Read `fix-yield.md` too: a made fix whose rate did not fall ("saves nothing") is retired - removed or
   simplified - as this hour's `tooling_fix`, or kept with the reason in `what`.
4. **Is anything too big for the session** - an overhaul, a question of what to build - which the GM should see?

Rule one of two: **`continue`** - nothing to change; or **`change-route`** - binding: `what` names the loop or the number and
the route the session takes now (more room first, where the answer to 2 is yes). Question 3's answer is a `tooling_fix` (made
with its test before the next tick, or declined as an overhaul - the section below); question 4's is `for_gm`, one sentence for
the GM's review. An hour ruled `continue` with no `tooling_fix` and no `for_gm` is the expected ruling for an hour that went
well - never invent a finding, and never name a fix under the bar in question 3, to fill an hour.

    {"ruling": "continue|change-route", "why": "<two or three sentences>", "what": "<the route to take, for change-route>", "tooling_fix": "<or omit>", "fix_minutes": <with a fix>, "for_gm": "<or omit>"}
