# Process reviewer notes, part 20 (the GM's notes of 2026-12-23 on, RN-241 on)

<!-- item: RN-241 -->
The GM's words: `specs/511-lane-builder-followups-10/request.md`, "2026-12-23: throughput is the goal, not fewer stalls (RN-241)", from "Minimizing stalls isn't the goal".

Slots, launch bars and limits are judged by throughput, the work finished in an hour before and after, never by stalls, waits or memory alone.
A stall is a cost only through the work it delays; a machine with no stalls may be one with too little to do. What a session measured first on 2026-12-23 was the stall by memory in use, and on it alone it lowered the bar at which builders start from 7.5 to 6.5 GiB and proposed fewer documentation builders; the GM stopped the second. A change that takes work away needs the figures of what was finished on both sides: tasks landed, research pages filed, builder and session turns an hour, at like kinds of work, with what else changed in the time named. Work lost to a kill at the memory cap counts against the higher setting.
Raising the count is done the same way: not before the fixes expected to carry it are live, then by small steps, each with its measurement.
The reviewer's look: every process decision that sets a count, a cap or a bar - what was measured when it was set, whether throughput was, and which of them were tightened on a proxy and never loosened.
