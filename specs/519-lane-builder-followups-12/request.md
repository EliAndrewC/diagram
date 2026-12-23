# Request: lane and builder follow-ups, twelfth feature - 516's overflow

516 reached 99 task ids by 2026-12-23, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for opening it; the section of his below is for one task filed in it. Those its opening rests on stand where they were
recorded, uncopied:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, 489's part
  `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: overflow features need no new
  approval", the words `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` applies;
- on the work itself, `specs/516-lane-builder-followups-11/request.md` and the requests it names.

That 519 is the feature taking 516's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

## 2026-12-23: something must notice resources taken by a process nobody watches

> Silly question, or maybe not so silly question. If there was some stuff just kind of running in the background that was eating up cores and that, like, wasn't attached to any of our builders or whatever, then is that something that our watchdog should check for? I mean, I think something needs to check for it, because essentially there was, like, something broken, right? I mean, there were resources that we needed that were not available for our use because there was something that no one was watching, and I guess the point of the watchdog is to watch for that kind of thing. So I don't know. I mean, I don't know exactly what the design of that would look like, but I feel confident that there is some sort of check that should be done. I mean, not, like, specifically for tail processes in particular, but just for stuff in that general category.

## 2026-12-23: the size of a task's change stands beside its time (RN-249)

(the GM, 2026-12-23, about 5:07 PM Eastern, on the audit of the builders' tasks since the performance fixes)

> I suppose number of lines of code modified including both test and non-test lines seems significant to put this in context, too.  And across how many test and non-test files, across how many crates.  That should probably be a standard thing to consider and maybe even to record in our metrics and have the process reviewer look at - please passthis note along to our process reviewer notes.
