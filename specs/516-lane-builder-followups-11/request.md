# Request: lane and builder follow-ups, eleventh feature - 511's overflow

511 reached 99 task ids by 2026-12-23, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for this feature, and none are copied here. Those it rests on stand where they were recorded:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, his words of 2026-12-18 as
  `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` quotes them;
- on the work itself, `specs/511-lane-builder-followups-10/request.md` and the requests it names.

That 516 is the feature taking 511's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

## 2026-12-23: a hand-in confirms, it does not test or compile again (T01)

Also: reusing what the builder has already compiled should CERTAINLY be the solution, right?  Like in general I thought the idea was we *never* recompile or retest our tooling unless there's a strong reason. And certainly not at builder hand-in.  I mean, I'munclear why any testing is happening at hand-in at all.  If the hand-in is being kicked off then shouldn't that mean that the testing already happened?!  So shouldn't we merely be confirming that it did and quickly rejecting the hand-in if it wasn't run, or something?

## 2026-12-23: a step added to every builder for a fault seen once; the checklist it must pass (RN-242)

A thing which keeps happening with our builders 

I think, based on my observations, is that you will see a problem that is, in fairness, a legitimate problem and not something made up, and then in order to keep the problem from occurring, you add some kind of step to our builders, which are, to be clear, the most time-sensitive part of our entire system, where it is the most important that things be fast. And then that step will add a significant amount of time and memory usage and computation. Like, there were two different times weeks ago where I specifically said that linting should not happen at the builder level, and then you added it back in because you saw that, like, linting had failed later in the process because a builder didn't catch it. And this issue with handins now taking over 10 minutes... Which really just seems like it is almost entirely stuff that we should not need to do. Like, first of all, I'm not sure why a handin has to wait in line behind another handin. That sounds crazy. I'm not sure what applying the work, checking it, and saving it means as a handin step. So, I'm honestly not sure what you're talking about there. And rebuilding tools is, again, a thing that should definitely not be happening at the handin stage, and should mostly not be happening in the builders at all, unless the builder is modifying that one specific tool. So, I think we need to talk more about what the heck the builders are actually doing that's taking up all this time. But then more generally, I thought that we had checklists for this. Like, are those checklists not in use yet, or are you not using those checklists when you modify a builder? Like, or is this a case where we need a separate checklist that's basically like every time a builder... Like, the-- what happens in a builder is modified, then that checklist comes into play to make sure that we are considering these questions and asking things like, "Hey, are you doing something costly that there's actually no reason to do?" Or, "Are you doing something at the builder level, which means that it will happen five to 10 times as often as it needs to, when in fact it could more easily be done at the promotion or validation stages," et cetera. I thought we already had some of that in place, but it sounds like we don't, because if we did, then we wouldn't have gotten right back here. So, what do you think we can do both in the short run to make our builders, like, unbroken? Because what you're describing to me sounds like just a literal broken process. And then in the medium run, to make sure our checklists are updated, and that the next time you are going to go to modify a builder to add some kind of check or step that takes extra time, that we consult the appropriate checklists to make sure that you're not making the same mistake again. And then I guess in the long run, my message here needs to get added to our process reviewer notes for later.

## 2026-12-23: are plan reviews in builders worth it, and blocking against parallel time in every report and checklist (RN-243)

> So, is this something that we can look up with regards to plan reviews and builders? Because my recollection is that running plan
> reviews within builders is something that we have measured, and in spite of how many time turns and tokens we find it costs, that it
> actually does save us more than it costs. That is my recollection. But can you check whether that is the case?
>
> If it is, then we should keep them where they are, not only for now, but even after validation gets turned back on. Because I think
> we found that we were basically having to file a lot of follow-up fixes for things that didn't get caught until much later, some of
> which got caught in validation and some of which were just bugged because we had half-complete implementations. And while I don't
> object to work being done across multiple tasks, I think that it's bad if we are, like, essentially accumulating technical debt that
> could have easily been caught by just a little bit of upfront work. And also, I think that the way that we do the plan review is
> that we begin the implementation in parallel with the plan review, right? So, even though it uses tokens and theoretically can cost
> time, I thought that it was largely non-blocking time, and thus doesn't actually add to the amount of time that a builder takes. Is
> that correct? Because if that's not happening, then I think that's a problem. But if that is happening, then it's really not a
> problem. And actually, this does speak to, I think, both the analysis that we're doing right now and what needs to go into our
> checklist that we've talked about modifying for when builders are changed. And this should be passed off to the process reviewer
> 'cause this is not the first time this has come up, where when we think about things that are going to take time or, like, affect
> our throughput, then the difference between blocking and non-blocking time is huge, right? Because, like, if the average builder
> takes 10 minutes, and five minutes are taken up by something, but those five minutes happen in parallel with everything else, then
> optimizing those five minutes is low priority, at least when it comes to, like time optimization. Now, it might be that we still
> need to do optimization on that thing that runs in parallel if it takes more RAM than it should, or if it takes more CPU than it
> should, or if it provides zero benefit and eats tokens or whatever. But in terms of saving time, then eliminating time off of
> something that runs in parallel and thus is not the bottleneck is actually not something that is much of a concern. So, that is
> something that I think applies here, though I would like for you to confirm that it does. And then if so, we can add that to our
> builder modification checklist, and then also hand this off to our process reviewer, because I would like for our process reviewer
> to make sure that all of the checklists where this is relevant contain this, and also that I believe our task time breakdowns do
> track some of this. But we should make really sure that the measurements that we are taking kind of highlight and, like, the reports
> that are given to you when you are looking at this kind of don't hide this, if that makes sense. Where, like, when you're looking at
> a report, if it's not obvious which time is, like, blocking time and which time is, like, parallelized time, then that's a problem
> because it means that we will naturally tend to believe that certain courses of action would be helpful when, in fact, they will be
> irrelevant. I hope that makes sense.

## 2026-12-23: the plan review beside the work

> Okay. I mean, I actually don't see any reason why we wouldn't run that in parallel, do you? Like, can we just make that change now?
> I mean, the process reviewer can examine it later, but I can't think of any reason why we wouldn't be doing the review while we're
> doing the work, you know?
>
> Yeah. I mean, the point of running the plan while doing the implementation is that oftentimes we will do an implementation based on
> what is already there, and then our plan review finds edge cases or other things. And then if that happens, then obviously there
> should be a step where we say, "Hey, cool. What you've done is great. Make sure to also incorporate this other stuff that we have
> now found. There are some places that you might not have thought needed to be modified that actually do, or there are some edge
> cases that you might need to consider or make sure that you handle." But most of the time, the work already done will not be for
> nothing. Now, occasionally, the plan review might realize that the whole feature is ill-formed and that everything should be
> canceled or something, or that the feature is good and that the task is fine and that the implementation that's been done so far
> actually does need to be thrown away. And that will happen occasionally, but I think the waste from that is more than made up for by
> the efficiency of running it in parallel, because that usually doesn't happen, right? I mean, I just want to make sure that we're on
> the same page about what I'm talking about and what benefit we think we're gonna get, et cetera.
