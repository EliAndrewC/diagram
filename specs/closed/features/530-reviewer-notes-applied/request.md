# Request: what the process reviewer's notes ask for that can be done now

The GM, 2026-12-25, 3:06 PM ET, verbatim (dictated):

> Okay. So something that we can probably start doing right now is filing a new feature, which is probably an overhaul feature, where we go over our process reviewer notes and then figure out which of the things that are there can we today either add as new process decisions or add as updates to existing checklists or add as new checklists or add as fixes to existing write-ups of existing process decision rules, et cetera. And I think we have some process by which we kind of check off things that we've done or indicate it so that later on when we look at our process reviewer notes, we know which things we consider to be fully done and which things we have partially done and which things we haven't even started yet. But this seems like a good way to do that.
>
> And then we can basically have this feature be about doing that type of overhaul, which is not the only thing that the process reviewer is about, but is an important part of what the process reviewer notes are about. And I think that this is a segment of it that we can do now, whereas other parts of it are more involved and kind of involve entirely new types of sub-agents and other sessions that run and things like that. But this feels very achievable to me now, and it has the benefit of being largely documentation work. I mean, not all of it will be, because some of the new process rules might be things that we would need to actually implement new hooks or tools for. But things that involve just changing our write-ups or updating our checklists or things like that you know, kind of feel like things that we can probably knock out now in parallel with the other stuff we're doing, because that will use mostly documentation slots. Does that make sense? Do you feel like that's something that we can start taking on now? If so, then go ahead and file that feature and then get started on it. But if you have any questions up front, then let's talk about them now before you even file the feature.

## What the session found, 2026-12-25 (not the GM's words)

- The notes: 264 items (RN-001 to RN-264) in 21 parts, 256 KB, under `docs/process/reviewer-notes/`.
- The way to check them off exists and has never been used: `docs/process/coverage.jsonl` holds one row an item, `UNCOVERED`, `COVERED` by named idents or `DECLINED` with a reason (`REVIEWER_NOTE_NEVER_LOST`). All 264 rows read `UNCOVERED`. `make coverage-bundle`, the `coverage-check` agent and `make coverage-checked` judge a COVERED row; no ruling was ever recorded.
- It has no mark for "partly done" but the splitting of an item into parts, each with a row of its own, and `COVERED` means a decision speaks to the concern, not that the concern is solved.
- Many items are likely done already without a mark: 528 wrote decisions for what was built, RN-240 to RN-264 were worked on as they came.

## The GM, 2026-12-25, 3:09 PM ET, verbatim: marking what is addressed, and where the marks are kept

> And for the thing that you said about a good share of the notes to be done already, that's a great point. And I think that part of what we should be doing here is marking off which of our process reviewer notes kind of have already been addressed in full, which of them have been addressed partially, but maybe not measured or if we don't know if we're doing a good job or whatever, and which ones have been not even started. Like, that's you know, gonna be important for making sure that we sort of haven't missed stuff, you know? And I don't know. Honestly, that information about the notes feels like it's maybe metadata that shouldn't result in checked-in files, you know? Kind of for the same reason that task metadata is not checked in. What do you think?

The session answered yes.

## The GM, 2026-12-25, 4:01 PM ET, verbatim: yes to the ten examples

> Yeah, those 10 look pretty good, so I think you can go ahead and work on rolling out the rest. Thank you.

What the yes was asked for, in the session's words: the ten changes of `example.md`; the start, one batch at a time until three in a row show no
fault in the method and none that every batch would meet; and that the rest then go on without asking them again, unless they want to be asked. The
session had put it to them as `Q1`.
