# 483 - the process ident directory's format

The GM's words, verbatim (dictated). Substitutions: none needed. The trailing "Um," and "Uh," fillers are kept as he said them.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 483's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-the-question-2026-12-07.md` (12938 bytes)
  - The question (2026-12-07)
  - The coordinating session's answer (checked by escalation-check: 3 KEEP, 1 REWRITE)
  - The direction he gave, and the filing (2026-12-07)
  - 483#0 / 483#2, answered (2026-12-07): the rule reaches the code that cites it
  - 482 folded in (2026-12-08)
  - The overnight pilot (2026-12-08)
  - The talk-through, recorded (2026-12-08)
- `request/02-the-gm-s-review-of-the-pilot-2026-12-09.md` (8727 bytes)
  - The GM's review of the pilot, 2026-12-09 (COORDINATOR_ONLY_ORCHESTRATES's CLAUDE.md)

- `request/03-the-gm-s-second-review-of-the-pilot-2026.md` (16904 bytes)
  - The GM's second review of the pilot, 2026-12-10 (history.md)
  - The GM's second review of the pilot, 2026-12-10 (why.md, and named rules)
  - The GM on the spec-cycle's round time (2026-12-12)
- `request/04-the-gm-on-one-procedure-for-every-kind.md` (4354 bytes)
  - The GM on one procedure for every kind of task (2026-12-12)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## The GM on the review tier, carried from 461's request.md for 483 T51 (2026-11-28, late evening)

483 T51 refuses `review-tier` = `staged-to-develop` (no tier asked its review) and files its wiring as T55; its plan review asked for the GM's own words on the knob. Copied verbatim from `specs/461-landing-lane/request.md`, its two sections of 2026-11-28 (late evening), nothing changed:

<!-- SOURCE: GM NOTES -->
> Sure, so I don't have a really strong feeling about whether this should land in the staging to develop phase versus the develop to main phase. though that does actually seem like a setting that should be tunable and something that the process reviewer should be able to look at.
>
> Though with that being said, just because there is a code change needed doesn't mean that anyone who built on something that already made its way into develop would need to go back and change anything, right? I mean, it depends on whether the change that was demanded was addressing an edge case versus fundamentally redoing something about the implementation, right? Because if it's the former, then it seems like it is most appropriate for us to defer the review until the actual landing. But if it's the latter, then that is more of a problem. And so this is something where I think that number of code changes is the wrong metric unless we are classifying those code changes, which, as I am saying this out loud, leads me to appreciate that we will want our process reviewer to have metrics available which perform those kinds of classifications so that it is not considering only a single number, like changes that resulted from the reviewer.
>
> based on this, where do you think this belongs? My gut instinct is that it probably does belong in the landing of develop into main, but I have not looked at what the changes actually were, so I might be wrong, and it might be that that will cost us more than it saves us. Can you take a look and weigh in before we move forward?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Okay, yeah. Given that set of findings, then I agree that develop to main is the correct place to put this because, as you say, the number of defects which ended up landing on develop was relatively low, and the cost of preventing them would be disproportionately high. So It sounds like you are currently building the staging versus develop branch thing and that you are doing so, I hope, bypassing our normal procedures rather than just falling back into the exact pattern that I called out a little while ago, where you just hand things off to builders and then have them do the normal thing, even though we have just said that that's not what we want for right now?
<!-- END SOURCE -->

## The GM on the citation's copied summary (2026-12-15)

(the GM, 2026-12-15, looking at the citation `<!-- PROCESS: NO_POLLING.busy_waits - A wait the harness tracks is not polled: a sleeping loop is refused, a file wait backgrounded -->`)

> which is indeed a lot of tokens.  Do we really need the whole thing? As opposed to just `<!-- PROCESS: NO_POLLING.busy_waits -->`?

(told the summary is there - 483 T02, FR-006/FR-007, plan D5 - so a builder reading a citation sees the rule without loading the ident's files)

> Why do we need it in code though?  Like, is the idea that... what? I'm not even sure, actually.  That if we're rewriting a function then we need to know what rules apply to it to ensure that we don't break one of them?
> Even if that's the idea, it's the wrong level of detail.  We should be able to run a command line tool which takes a list of process rules like `NO_POLLING.busy_waits` and `COORDINATOR_ONLY_ORCHESTRATES.main_session_alone` and then prints:
> - the title of the process decision
> - the rule summary bullet point from the process decision's `CLAUDE.md`
> - the explanation bullet point from the process decision's `why.md`
> Thus avoiding this repetition while still allowing us to pull exactly the information we need without loading the entire file.

(filed as 485 T53, the command, and 485 T54, citations bare and summary.rs no longer requiring the summary; 483's FR-006/FR-007 and plan D5 amended)
