# The GM's request, as written

Feature 503: the repository's top level tidied. NOT TO BE WORKED YET: the GM will say more of what he wants in it.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 503's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-22-about-9-49-am-eastern-opening.md` (19816 bytes)
  - 2026-12-22, about 9:49 AM Eastern, opening the question
  - 2026-12-22, about 9:55 AM Eastern, his answer (the approval)
  - 2026-12-22, about 10:05 AM Eastern: the l7r/ directory, and scripts/ (questions, nothing approved yet)
  - 2026-12-22, about 10:15 AM Eastern: builder instructions to docs/, l7r/ to map-data/ (approved)
  - 2026-12-22, about 10:20 AM Eastern: the measurement records by month (approved); more to come
  - 2026-12-22, about 10:30 AM Eastern: the Python caches (done outside the feature), and which scripts are still needed (for the feature)
  - 2026-12-22, about 10:37 AM Eastern: CLAUDE.md, "Mode A" and "Mode B", and a guide for each folder that needs one
  - 2026-12-22, about 10:45 AM Eastern: docs/gm-rulings.md goes, its rulings process decisions
  - 2026-12-22, about 10:42 AM Eastern: true size IS a process decision; docs/guidance/ to be weighed before it is decided
- `request/02-2026-12-22-about-10-44-am-eastern-docs.md` (11789 bytes)
  - 2026-12-22, about 10:44 AM Eastern: docs/records/, to be weighed before it is decided
  - 2026-12-22, about 10:47 AM Eastern: docs/guidance/ dissolved, on the session's judgment
  - 2026-12-22, about 10:54 AM Eastern: docs/settings/, his questions; the session's view first
  - 2026-12-22, about 11:00 AM Eastern: the dot directories and dot files audited
  - 2026-12-22, about 11:10 AM Eastern: settings and records settled, the list complete, and how it is to be worked
  - 2026-12-22, about 11:15 AM Eastern: comments in code are documentation work

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-25, about 5:34 and 5:41 PM Eastern: which of the work may go now, and links in place of the moved folders

> Clearing out dead scripts, finished settings, and retired agents should be a documentation task, right?  Since it's only deletion?  So we can dothat now.  Same with dropping "Mode A" from the code since that's only comments.  And moving folders sounds like docs only too, right?

And, after the session answered that programs open these files by path:

> And can't we use symlinks not checked into source control to avoid conflicts during the transition period?  Like leaving the `settings/` folder in place with symlinks to the new locations so that there's no conflict?

## 2026-12-25, 9:27 PM Eastern: close these features out first

> Ok, looking at open features:
> 459 looks invalid - should that still even exist? I don't think we want more than one orchestrator, ever
> 496 looks done - we got rid of spec kit, didn't we?  What's even left?
> same for 498 and 503 - I thought those were done or close to it.
>
> I'd like to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.  Any reason we can't finish their work soon?  Like witin the next hour or two?

## 2026-12-25, 9:27 PM Eastern: close these features out first

> Ok, looking at open features:
> 459 looks invalid - should that still even exist? I don't think we want more than one orchestrator, ever
> 496 looks done - we got rid of spec kit, didn't we?  What's even left?
> same for 498 and 503 - I thought those were done or close to it.
>
> I'd like to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.  Any reason we can't finish their work soon?  Like witin the next hour or two?

## 2026-12-25, 9:42 PM Eastern: splitting the Makefile moves out of this feature

> splitting our `Makefile` can probably move out of feature 503 since the rest of that feature was about project organization and splitting the Makefile is a token efficiency thing.
