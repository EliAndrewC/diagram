# Feature 489 - request

The GM's words this feature comes from.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 489's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-16-close-out-a-long-lived.md` (18293 bytes)
  - 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks
  - 2026-12-16: moving the open tasks while they are being worked
  - 2026-12-16: measurement tasks rank right after showstoppers
  - 2026-12-16: the map code switched off while the process work runs
  - 2026-12-16: map code kept apart from the process tooling; the extraction later
  - 2026-12-16: Rust build suggestions from another system (not the GM's directives)
  - 2026-12-16: how fast a test should be
  - 2026-12-16: test speed the primary focus, stopped by measurement
  - 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work
  - 2026-12-16: mechanical methods before reading, by default
  - 2026-12-16: big savings for little effort first, on principle
- `request/02-2026-12-17-validation-off-promotion-and.md` (2054 bytes)
  - 2026-12-17: validation off, promotion and builders on

- `request/03-2026-12-17-a-hook-never-compiles-the.md` (18357 bytes)
  - 2026-12-17: a hook never compiles the gate (489 T01)
  - 2026-12-18: validation back on
  - 2026-12-18: the GM approves the move's further successors
  - 2026-12-17: why a crate is split only in half (494 T16)
  - 2026-12-19: the prompt hook times out on a GitHub fetch (494 T45)
  - 2026-12-19: filings put off that need no wait (494 T51)
  - 2026-12-17: a builder slot reserved for the promotion queue (494 T58)
  - 2026-12-19: a change is queued for one stage at a time (494 T47)
  - 2026-12-19: a check moves earlier only where what slips through breaks develop, not because validation found it
  - 2026-12-19: a builder starts from develop alone, never waiting on main (494)
  - 2026-12-19: the weekly usage percentage logged as tasks finish, with whose account it is (494)
  - 2026-12-19: time, turns and tokens logged for each task (494 T86)
  - 2026-12-19: a breakdown of time, turns and tokens beside the task time breakdown (494 T84)
  - 2026-12-19: the coordinator restarts itself onto an update when nothing is disrupted (494)
  - 2026-12-19: the go-ahead on the coordinator's own restart, the first one watched (494 T91)
  - 2026-12-19: whether running the failing tests before the code earns its compile
  - 2026-12-19: the prompt's tree sync goes (494 T93)
  - 2026-12-19: a task built inside another is ticked with no session step (494 T79)
  - 2026-12-19: small savings compound; ask first whether a hook is needed (494 T93, T94)
  - 2026-12-19: a feature at its task cap is left open, not closed
  - 2026-12-19: the build cache drops what nothing can use any more
  - 2026-12-19: the builds that timed out and were rerun (494 T95)
  - 2026-12-18: what the queued count takes in (494 T48)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-19: the prompt hooks took about ten seconds (494 T93)

The words as the line of T93 in tasks.md quotes them, copied here by its builder; they came before "the prompt's tree sync goes", above.

> running the user prompt submit hooks took about 10 seconds just now, which I thought we had fixed

## 2026-12-19: why build slots at all, and the compiler limit alone (494 T22)

His words as 497's request.md holds them, copied here by T22's builder.

> Yeah, figuring out why the short builds went to the regular line does seem good and like a super high-priority task.  And adding another build slot does seem good too, since these short builds also use less RAM so it should be okay to have an overall higher number of build slots, so please do that ASAP.

(the GM, 2026-12-19, at about 22:20 EST)

> Why fewer build slots than simultaneous compiler runs? Is that because a single build can invoke many simultaneous compiler calls?  And if that is what keeps us safe then why do build slots at all?!

(the GM, 2026-12-19, at about 22:27 EST)

> Please make sure you evaluate those questions around whether we need "build slots" at all, vs just using the compiler limits, with the ability to designate priority (short) compiles, etc.  That sounds like the key to unlock a major performance improvement, and if we run another 5 hour task overnight that should only be 50 minutes then that will be quite disappoiting.

(the GM, 2026-12-19, at about 23:06 EST)
