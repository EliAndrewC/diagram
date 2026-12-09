# The GM's standing rulings that no spec records, part 10 of 12

The head, with what this file is for and which part holds each entry: [../gm-rulings.md](../gm-rulings.md).

## RN-071: His fifty-second message (2026-12-04, afternoon): THE PROMPT CACHE - what never changes goes first, what changes goes last

The GM's words for the process reviewer, item RN-071 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-11.md`, "His fifty-second message (2026-12-04, afternoon): THE PROMPT CACHE - what never changes goes first, what changes goes last", which points here.

<!-- SOURCE: GM NOTES -->
> Do headless builders also get the benefits we get from workflows w.r.t. caching the system prompt?  That's a pretty big deal for token savings.  If a subagent gets to reuse the cache for its system prompt but a headless builder does not, then that's a huge issue.

> I mean, it sounds like these headless builders might bypass a LOT of the token savings we've implemented, if I understand you correctly.  And it sounds like the system prompt is being populated with things which can invalidate it because they change from agent to agent?  That seems really bad!

> Like, in general, we need to make esure that everything is putting asmuch as it can into the system promopt, where "as much as it can" means all of the content that dosesn't change.  Or if anything does change it goes at the very end.  This should all get passed along to the process reviewer notes since this is a hugely important thing for that to keep an eye on when we build it.
<!-- END SOURCE -->

## RN-072: His fifty-third message (2026-12-04, afternoon): A TRIAL JUDGED ON THE METRIC WE CARE ABOUT

The GM's words for the process reviewer, item RN-072 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-11.md`, "His fifty-third message (2026-12-04, afternoon): A TRIAL JUDGED ON THE METRIC WE CARE ABOUT", which points here.

<!-- SOURCE: GM NOTES -->
> Yes please start the trial. Th9ugh we've done this before and I suspect we end up measuring the wrong thing, so I'm worried that we'll end  up seeinga higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse evenif it's not the one we actually care about. That's another good note to pass along to the process reviewew notes.
<!-- END SOURCE -->

## RN-073: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-073 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Okay, so it is presumably worth thinking about how to improve our landings to main even if it's not usually a bottleneck.  Why does it get so backed up?  I thought we could iterate on what has been promoted to develop and land, but is it something like, we iterate and by the time we iterate, more stuff has been promoted?  Or does it just take so darn long to go through all the promotion gates that it backs up solely because of that?  Or is it that our "fix in place" policy is too rigid, and it makes sense to apply it to things like lint errors or minor tweaks, but then we end up applying it to things like "oh, this mostly works and we could just land this now, but let's go through a time-consuming new fix that could be a task"?  I realize there is tension here, because we try to fix in place to avoid filing more tasks than we are closing, so "just file tasks so we can land" has a huge downside we've worked hard to avoid, and I don't want to undo that.  But at the same time, there is a balance, and I want to make sure we're striking the correct balance.  What do you think?  Either way please pass this along to our process reviewer notes.
<!-- END SOURCE -->

## RN-074: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-074 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Okay, sounds good. And to be honest, 10 - 45 minutes is a HUGE range, and 45 minutes in particular is quite a long time for a SUCCESSFUL landing!  That will be worth its own look when we're ready, separate from these other questions.  Your other ideas are all good though and I look forward to seeing them proposed in the meantime.
<!-- END SOURCE -->

## RN-075: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-075 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> we've talked a lot about the ratio of tasks closed to tasks open, but there is a specific type of situation that you mentioned earlier that really is its own separate kind of thing that should be counted separately> oftentimes, we will have a feature or a set of tasks within a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than that. sometimes we complete a task and then file a new feature that has 50 tasks already filed. and if we were counting that as being kind of part of the same type of measurement that we take when we do a bunch of work on a part of the code base and fix some bugs, but then break some things as we are fixing them, then it is really going to distort those measurements and metrics. Because, you know, if we make five bug fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is another bug that was already present that we had never noticed. and all of those situations are extremely categorically different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10 more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of recognizes the inherent differences between these things.
<!-- END SOURCE -->

## RN-076: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-076 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> To be clear, I am NOT saying those are the ONLY categories - those were examples.  The process reviewer might need to periodically assess the categories for itself, including when creating them in the first place!
<!-- END SOURCE -->

## RN-077: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-077 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> it does seem good that we first try to locate the bad commit by looking at which tests or crates failed and then matching them to the commits that changed those files. That all does seem good. But then, do we think that doing linear testing is the correct fallback for that? With a small number of commits, it probably doesn't matter very much, but if we ever have a lot of commits, then I wonder whether something like a binary search would be better, or taking a percentage at a time. Like, taking the first third of commits instead of the first one commit, rounding down or something. These are just ideas, and I don't think that we should change it now. And I am only mentioning it so that we can hand off this question to the process reviewer, which might be able to look up whether our process here is the established best practice that we are simply implementing, in which case we should probably just keep it because it is the idiomatic way that this works, or if there is some better solution that's already been established that we should copy, or if it is just really unclear and people are doing different things and we need to work it out for ourselves.
<!-- END SOURCE -->

## RN-078: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-078 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Let's say that we eject two commits. ... if we eject two commits, does a single builder end up handling both of them, or does that end up being two different tasks or whatever? I think it probably should be just one, right? Like, that does seem optimal to me. But what is the current behavior, and why?
<!-- END SOURCE -->

## RN-079: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-079 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Well, I mean, if the thing that is broken is that there are failing unit tests, for example, then I guess just all of the correctness checks are fundamentally things that have the same shape of repair, which is keep iterating on them until failing correctness checks pass. So even if the two tasks that produce the commits are from completely different features, which are completely unrelated and from different parts of the code base, it still seems like a single builder feels intuitively right to me, because the only thing that that builder is really doing is getting the checks to pass. So why is two ever better than one then? Obviously, all of this, this question and our exchange here, is good context to pass along to our process reviewer notes, regardless of what we end up settling here and now.
<!-- END SOURCE -->

## RN-080: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-080 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Okay. Well, I feel like the rerun gate should be partial, right? I mean, even if they rerun fast, that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able to skip them probably massively speeds up the process, right? And then as for one fix-up per batch, that seems fine for now, and I don't want to change that part now, even though I do want to change the rerun gate to be partial now. But I think that the question of whether one fix-up per batch or multiple fix-ups per batch are better is something that I would like the process reviewer to look at. I would similarly like the process reviewer to look at whether or not the fix-up starting immediately and doing things iteratively seems to be better or worse in practice. Like, we could try it both ways and then check, which again, I don't want to do now, but that's the kind of thing that the process reviewer should be able to, to check. And in fact, to be honest, um, here's an idea that I think the process reviewer should generally be able to do for this kind of thing, which is tunable or configurable, which is that we could A/B test this in the sense of having some random percentage of executions do things one way, and then other times it is done a different way, and then our measurements can tell us over a large sample size which one seems to work better. And even ideally, we would look at not only the overall numbers on what seemed to work better, but perhaps what degenerative cases we had, where when it worked a lot better in one case than another, then was that for a specific class of types of changes? Because that is the kind of thing that we could perhaps detect and optimize around if it turned out to be the case that some categories of changes had very different behaviors in terms of how their problems are most efficiently fixed. Like, if some of our static checks benefit from one type of approach, but then lint errors or unit test failures benefit from a different type of approach than the checks which read the code and enforce research citations being a certain way, then that would be a good thing to know. So please pass all of that along to the process reviewer for when we start it so that the notes reflect this, and then go ahead and make that change to make reruns partial, unless there's some reason why we aren't doing that that I'm unaware of.
<!-- END SOURCE -->

## RN-081: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-081 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-12.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", which points here.

<!-- SOURCE: GM NOTES -->
> Oh, incidentally, one other thing I want the process reviewer to be able to look at, which I actually am not 100% sure is something that can be measured, but I hope it is, and it's how long my human messages to our Claude Code sessions stay queued and not delivered. Because I think that a big part of the design of our orchestrator process is that the orchestrator thread is for coordinating other things, and it does do some actions itself because it is more efficient for it to do certain things, especially things that involve updating some of our specs and docs and things, you know? Like what you've been doing here in this session, it makes sense for you to do, as far as I have seen, without passing it off to sub-agents, which would be less efficient, both in terms of time and tokens and everything. However, if we find that my messages to you are often queued for long periods of time, like not just a handful of seconds, like a single-digit number of seconds, especially if it's under five seconds, but for much longer periods of time than that, then that feels like it is likely to be a process issue, because it probably means that our main Claude Code session is just doing more stuff than it should be doing. If there are blocking calls that are happening that are making the session unavailable for me, the human, to be able to ask questions or things like that. So let's make sure that that is one of the many and ever-growing things that the process reviewer knows to look at and monitor, if it is even possible for it to track that.
<!-- END SOURCE -->
