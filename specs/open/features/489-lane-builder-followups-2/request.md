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

- `request/03-2026-12-17-a-hook-never-compiles-the.md` (18846 bytes)
  - 2026-12-17: a hook never compiles the gate (489 T01)
  - 2026-12-18: validation back on
  - 2026-12-18: overflow features need no new approval
  - 2026-12-18: the queuing talk - an express lane and shortest-first for compiles
  - 2026-12-18: the go-ahead on the revised queuing plan
  - 2026-12-18: builders' compile and test times by bucket, and batched changes
  - 2026-12-18: task time, turns and tokens by category, compiling and not, at p10/p50/p90
  - 2026-12-18: the overlap rule too broad; the talk's holds kept
  - 2026-12-18: coverage in builders, the no-edit reruns, tool-crate splits, the lane crate's tests
  - 2026-12-18: builder coverage was a misreading; lift the splits and the lane-test chain

- `request/04-2026-12-18-the-status-line-s-builders.md` (14151 bytes)
  - 2026-12-18: the status line's builders, lane repairs shown apart
  - 2026-12-18: the status line's queued count
  - 2026-12-18: the go-ahead on the slot-queuing order (T59, T73, T74 first; T58 held for T74)
  - 2026-12-18: the container's memory limit lowered from time to time; the queued count's waits
  - 2026-12-18: the status line's lane phrase - no tree, no phase beside "stuck"
  - 2026-12-18: the task reviews - what they cost, what they catch, by kind of task
  - 2026-12-18: the status line says each thing once
  - 2026-12-18: the audit's answers - a filing checklist for no-code tasks, validation's review left off
  - 2026-12-18: the runner's limit of two restarts - a reviewer decides from the third on
- `request/05-2026-12-18-spec-kit-and-what-a-feature-a.md` (6876 bytes)
  - 2026-12-18: Spec Kit, and what a feature, a task and a ticked box are for (489#8)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-17: an express lane for short checks (489 T47)

> And then as for the builders spending a lot of their time waiting for build slots, then I agree that that is a problem. And, uh, in general, I guess in queuing theory, this is a well-known problem where if you have some things that are very slow and some things that are expected to be very fast, then you can have a queue really, really build up because the queue is just constantly waiting on the slow things, and then the general solution is to have, like, two queues. You know, this is like the express lane at the grocery store. And so is that kind of what you were proposing when you mentioned making it so that a 0.1-second test does not need to wait nine minutes on a really slow compile? Because if so, then yeah, that sounds good.

(the GM, 2026-12-17T15:41Z, answering the session's proposal; filed as 477 T749, moved to 489 T47)

## 2026-12-19: a feature at its task cap is left open, not closed

On the session's plan to close 490 at its cap of 100 tasks and move its open tasks to 495:

> Hold on. When we reach a 100 task limit, I didn't think that we had to close the previous task. I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there. But it sounds like we actually close out the existing task. That seems unnecessarily complicated.

(the GM, 2026-12-19, at about 16:10Z)

> We did have a step where we manually closed out one very large feature that had over 700 tasks in it, but that was meant to be a one-time thing, not the general process going forward.

(the GM, 2026-12-19, minutes later)

Read by the session as: a full feature takes no more tasks, its successor takes the new ones, and it closes when its own tasks are done; nothing is moved. This takes the second of the two routes of his words of 2026-12-16 ("or by filing a new one and leaving the old one") as the ordinary one, in place of the close-out he then preferred.

(His words as 494's request/03-2026-12-17-a-hook-never-compiles-the.md holds them, copied here by the session on 2026-12-20 so 489's own reviewers read them: 499 T18 amends FR-013 to them)
