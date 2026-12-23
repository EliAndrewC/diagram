# Process reviewer notes, part 20 (the GM's notes of 2026-12-23 on, RN-241 on)

<!-- item: RN-241 -->
The GM's words: `specs/511-lane-builder-followups-10/request.md`, "2026-12-23: throughput is the goal, not fewer stalls (RN-241)", from "Minimizing stalls isn't the goal".

Slots, launch bars and limits are judged by throughput, the work finished in an hour before and after, never by stalls, waits or memory alone.
A stall is a cost only through the work it delays; a machine with no stalls may be one with too little to do. What a session measured first on 2026-12-23 was the stall by memory in use, and on it alone it lowered the bar at which builders start from 7.5 to 6.5 GiB and proposed fewer documentation builders; the GM stopped the second. A change that takes work away needs the figures of what was finished on both sides: tasks landed, research pages filed, builder and session turns an hour, at like kinds of work, with what else changed in the time named. Work lost to a kill at the memory cap counts against the higher setting.
Raising the count is done the same way: not before the fixes expected to carry it are live, then by small steps, each with its measurement.
The reviewer's look: every process decision that sets a count, a cap or a bar - what was measured when it was set, whether throughput was, and which of them were tightened on a proxy and never loosened.

<!-- item: RN-242 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: a step added to every builder for a fault seen once; the checklist it must pass (RN-242)", from "A thing which keeps happening with our builders".

The pattern: a real fault is seen, a step is added to every builder or hand-in so that it cannot recur, and the step's cost, paid every time, is never weighed against the fault's. RN-210 (coverage) and RN-213 (a check moved earlier because validation found the fault) are earlier cases; both notes stood uncovered, so no check asked their questions when the next steps were added.
The case measured on 2026-12-23: 501 T91 (2026-12-22) made hand-ins wait in a line, to cure lost swaps. Its audit entry gave its cost as "three flock processes and one more commit a hand-in" and named no waiting; over the 24 h to 10 AM ET the waits in that line summed to about 55 hours (`base:turn` Phase lines of `l7r-events/`), and all of `make builder-done` to about 140 hours. 495 T16 (2026-12-19) had each hand-in that touches the checks' linked crates build its own checks program: 58 min over three hours of the same morning.
For the reviewer: who weighed each step a builder pays for, on what figures, and whether its real cost was read afterward; whether the steps that stand were each asked if promotion or validation could do them once for all; and whether an author's own statement of a step's cost was ever checked by another.
