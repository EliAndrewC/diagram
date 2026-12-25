# The GM's words behind the reviewer's notes, 2026-12-05, part 1 of 2

His words of that day that no `request.md` holds, each under its item's id; the note of that id points here (503 T25).

## RN-073: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-073, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Okay, so it is presumably worth thinking about how to improve our landings to main even if it's not usually a bottleneck.  Why does it get so backed up?  I thought we could iterate on what has been promoted to develop and land, but is it something like, we iterate and by the time we iterate, more stuff has been promoted?  Or does it just take so darn long to go through all the promotion gates that it backs up solely because of that?  Or is it that our "fix in place" policy is too rigid, and it makes sense to apply it to things like lint errors or minor tweaks, but then we end up applying it to things like "oh, this mostly works and we could just land this now, but let's go through a time-consuming new fix that could be a task"?  I realize there is tension here, because we try to fix in place to avoid filing more tasks than we are closing, so "just file tasks so we can land" has a huge downside we've worked hard to avoid, and I don't want to undo that.  But at the same time, there is a balance, and I want to make sure we're striking the correct balance.  What do you think?  Either way please pass this along to our process reviewer notes.
<!-- END SOURCE -->

## RN-074: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-074, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Okay, sounds good. And to be honest, 10 - 45 minutes is a HUGE range, and 45 minutes in particular is quite a long time for a SUCCESSFUL landing!  That will be worth its own look when we're ready, separate from these other questions.  Your other ideas are all good though and I look forward to seeing them proposed in the meantime.
<!-- END SOURCE -->

## RN-075: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-075, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> we've talked a lot about the ratio of tasks closed to tasks open, but there is a specific type of situation that you mentioned earlier that really is its own separate kind of thing that should be counted separately> oftentimes, we will have a feature or a set of tasks within a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than that. sometimes we complete a task and then file a new feature that has 50 tasks already filed. and if we were counting that as being kind of part of the same type of measurement that we take when we do a bunch of work on a part of the code base and fix some bugs, but then break some things as we are fixing them, then it is really going to distort those measurements and metrics. Because, you know, if we make five bug fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is another bug that was already present that we had never noticed. and all of those situations are extremely categorically different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10 more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of recognizes the inherent differences between these things.
<!-- END SOURCE -->

## RN-076: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-076, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> To be clear, I am NOT saying those are the ONLY categories - those were examples.  The process reviewer might need to periodically assess the categories for itself, including when creating them in the first place!
<!-- END SOURCE -->

## RN-077: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-077, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> it does seem good that we first try to locate the bad commit by looking at which tests or crates failed and then matching them to the commits that changed those files. That all does seem good. But then, do we think that doing linear testing is the correct fallback for that? With a small number of commits, it probably doesn't matter very much, but if we ever have a lot of commits, then I wonder whether something like a binary search would be better, or taking a percentage at a time. Like, taking the first third of commits instead of the first one commit, rounding down or something. These are just ideas, and I don't think that we should change it now. And I am only mentioning it so that we can hand off this question to the process reviewer, which might be able to look up whether our process here is the established best practice that we are simply implementing, in which case we should probably just keep it because it is the idiomatic way that this works, or if there is some better solution that's already been established that we should copy, or if it is just really unclear and people are doing different things and we need to work it out for ourselves.
<!-- END SOURCE -->

## RN-078: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-078, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Let's say that we eject two commits. ... if we eject two commits, does a single builder end up handling both of them, or does that end up being two different tasks or whatever? I think it probably should be just one, right? Like, that does seem optimal to me. But what is the current behavior, and why?
<!-- END SOURCE -->

## RN-079: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-079, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Well, I mean, if the thing that is broken is that there are failing unit tests, for example, then I guess just all of the correctness checks are fundamentally things that have the same shape of repair, which is keep iterating on them until failing correctness checks pass. So even if the two tasks that produce the commits are from completely different features, which are completely unrelated and from different parts of the code base, it still seems like a single builder feels intuitively right to me, because the only thing that that builder is really doing is getting the checks to pass. So why is two ever better than one then? Obviously, all of this, this question and our exchange here, is good context to pass along to our process reviewer notes, regardless of what we end up settling here and now.
<!-- END SOURCE -->

## RN-080: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-080, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Okay. Well, I feel like the rerun gate should be partial, right? I mean, even if they rerun fast, that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able to skip them probably massively speeds up the process, right? And then as for one fix-up per batch, that seems fine for now, and I don't want to change that part now, even though I do want to change the rerun gate to be partial now. But I think that the question of whether one fix-up per batch or multiple fix-ups per batch are better is something that I would like the process reviewer to look at. I would similarly like the process reviewer to look at whether or not the fix-up starting immediately and doing things iteratively seems to be better or worse in practice. Like, we could try it both ways and then check, which again, I don't want to do now, but that's the kind of thing that the process reviewer should be able to, to check. And in fact, to be honest, um, here's an idea that I think the process reviewer should generally be able to do for this kind of thing, which is tunable or configurable, which is that we could A/B test this in the sense of having some random percentage of executions do things one way, and then other times it is done a different way, and then our measurements can tell us over a large sample size which one seems to work better. And even ideally, we would look at not only the overall numbers on what seemed to work better, but perhaps what degenerative cases we had, where when it worked a lot better in one case than another, then was that for a specific class of types of changes? Because that is the kind of thing that we could perhaps detect and optimize around if it turned out to be the case that some categories of changes had very different behaviors in terms of how their problems are most efficiently fixed. Like, if some of our static checks benefit from one type of approach, but then lint errors or unit test failures benefit from a different type of approach than the checks which read the code and enforce research citations being a certain way, then that would be a good thing to know. So please pass all of that along to the process reviewer for when we start it so that the notes reflect this, and then go ahead and make that change to make reruns partial, unless there's some reason why we aren't doing that that I'm unaware of.
<!-- END SOURCE -->

## RN-081: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-081, `docs/process/reviewer-notes/part-12.md`; copied from `docs/gm-rulings/part-10.md`.

<!-- SOURCE: GM NOTES -->
> Oh, incidentally, one other thing I want the process reviewer to be able to look at, which I actually am not 100% sure is something that can be measured, but I hope it is, and it's how long my human messages to our Claude Code sessions stay queued and not delivered. Because I think that a big part of the design of our orchestrator process is that the orchestrator thread is for coordinating other things, and it does do some actions itself because it is more efficient for it to do certain things, especially things that involve updating some of our specs and docs and things, you know? Like what you've been doing here in this session, it makes sense for you to do, as far as I have seen, without passing it off to sub-agents, which would be less efficient, both in terms of time and tokens and everything. However, if we find that my messages to you are often queued for long periods of time, like not just a handful of seconds, like a single-digit number of seconds, especially if it's under five seconds, but for much longer periods of time than that, then that feels like it is likely to be a process issue, because it probably means that our main Claude Code session is just doing more stuff than it should be doing. If there are blocking calls that are happening that are making the session unavailable for me, the human, to be able to ask questions or things like that. So let's make sure that that is one of the many and ever-growing things that the process reviewer knows to look at and monitor, if it is even possible for it to track that.
<!-- END SOURCE -->

## RN-082: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-082, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> Okay, yeah. And I mean, one thing you should add to the process reviewer notes is that as with all things, while I do consider this to be suboptimal, like the current state of affairs is suboptimal from a user experience perspective, if it turns out that the costs of doing things differently are significant, then everything is about trade-offs, and it might be that what we are doing now is actually the best combination for my needs. So as an example, if we made this specific problem better by massively increasing the number of sub-agents that we use, but those sub-agents consume a lot more tokens and also do a worse job because they lack the context that the main session has, then I would not want that. Now, on the other hand, if the sub-agents take longer in wall clock time and use a very small marginal increase in the number of tokens that is below the threshold of something that I would notice or care about, and in exchange for that, the main session is available to me considerably more, then that is a good trade-off, even though neither one is strictly better than the other. So, this kind of thing is inherent to everything that the process reviewer needs to care about, but I felt that I should mention these specific sensibilities here to make sure that they are part of the notes in particular.
<!-- END SOURCE -->

## RN-083: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-083, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> How often does this happen and how much does it delay us in general? ... This seems like a good question to put to the process reviewer in the long run, regardless of what we are able to answer now. But I am also curious.
<!-- END SOURCE -->

## RN-084: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-084, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> Well, it's the first case that we've noticed. We don't know whether it is the first case. I suspect this has happened a number of times before. And, yeah, I mean, it does seem like a good idea to maybe have some kind of hook or something that if a builder exceeds a certain amount of time active, or if its task looks like it's going to take more than a certain amount of time, or both, then I guess it can escalate that to you, and then you can make a determination about whether that is called for in this case or if that was something that just seems excessive given what we are trying to accomplish. Because it sounds like in this case, we probably don't need quite so many measurements, and when the task was created, then probably the plan reviewer just didn't think very hard about whether the juice was worth the squeeze, so to speak. And I mean, obviously, taking more measurements is good because having a larger sample size is always good, but that has to be weighed against other factors, like whether or not we are going to tie up an entire builder for hours. And in this case, it was probably exacerbated by the fact that it's not just taking up a builder, it's doing so many compiles that it's taking up a compiler slot. So, it probably made every other builder slower as well, if I had to guess, which seems like a different problem. And I don't think that we need a rule that, like, measurement tasks that involve running the compiler a lot need to be deprioritized or whatever, but those kinds of tasks probably do need to be given some extra scrutiny in a way that is both built into our tooling and part of the process reviewer. So, why don't we pass this along to the process reviewer? And other than that, I think you're right that this can just be in the shakedown's watch list rather than filed as a set of tooling improvements at this exact moment, even though I believe that we will want tooling improvements for this. But I'm happy to wait and let the process reviewer do that and make recommendations rather than treating that as something that we feel like we have to fix now or even file now.
<!-- END SOURCE -->

## RN-085: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-085, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> And it makes me nervous that we are once again falling into the trap of making a hook to address a problem that we saw, but then having that hook create a whole bunch of extra turns that eat up a lot of time and tokens. Is that what's happening here? If so, then in addition to trying to address it in some way, we should also pass this along to the process reviewer notes as yet another example of something that we keep falling victim to.
<!-- END SOURCE -->
