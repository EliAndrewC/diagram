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

## 2026-12-23: replaying the changes a bug slipped through, to try a review's prompts (RN-244)

> Hmm. So, I don't think we need to make that change now. I mean, I was kind of just saying the types of things I thought it was
> already doing, not things that I think it should do per se. I know that we have had the plan reviewers like kind of catch that sort
> of thing, just basically because of my words or whatever kind of implying them. But, I guess that is a good question. I don't think
> we need to make that change right now, but I think an open question that we should hand off to the process reviewer is kind of doing
> a measurement of like, hey, when we find that there are bugs or follow-up tasks that we realize later could have been caught by our
> plan reviewer kind of asking more questions up front, like, "Hey, are we sure that this is all of the places that need to be
> modified?" Or like, "Are there other places in the code that we need to make sure to look at where we might need to also do
> something in order to not have an integration bug slip through or an edge case not be handled or whatever?" Like, basically, when we
> find those sorts of bugs, how many of them do we think would have been caught by that kind of upfront plan review? And then we could
> even maybe run a trial and then see how many of them go away if we make that change. Or, I mean, I think like a really interesting
> type of trial that we could potentially do is literally like if we're aware of bugs that have slipped through that are in this
> category. And actually, come to think of it, this is a really interesting type of test for us to do about process changes when it
> comes to adversarial reviewers. I know I'm rambling, but this actually seems like a good idea that I want to get out, so please bear
> with me. We are able to look at our Git history and then find out kind of like here are examples of changes where something slipped
> through. You know, there was a bug because we changed the code in some places but not others, for example or there was an edge case
> that we didn't consider. So, we have the ability actually to create like a Git work tree that has that exact like kind of point in
> time where the bug was introduced, checked out kind of where that builder was working. And then so we can reproduce the exact
> circumstances where the bug slipped through, and then we could run like three trials in three different copies of that work tree
> where we ask a new version of the plan reviewer, "Hey are there any edge cases or whatever?" And then see whether different versions
> of these prompts and checklists will tend to catch the problem or not. And we can also not only look at that, we can look at how
> much time they take and how many tokens they burn. And then that kind of thing allows us to then say, "Okay, great. Here are the
> prompts that efficiently find a larger percentage of these problems in advance," and then improve our ratio of tasks closed to new
> bugs open by kind of making the tooling more brittle or whatever. And we can do this not only on like one specific test. We can do
> that on a sampling. You know, we could identify five of them or 20 or whatever number we think gives us a good sample, or you know,
> maybe three from each of several different categories or something. You know what I mean? And I think that's the kind of thing that
> I don't want to do that right now because we're in the middle of a bunch of other stuff. But our process reviewer should probably
> have a process for doing that. Like, that should be part of the kind of way that it considers whether to make this kind of change.
> And then obviously after it makes the change, it can see how well it seems to be working into the future. But like, that feels like
> something that might be a good idea. Now, we have to be careful because if you go too far back in time, then your new prompt might
> not apply. Like, it might not be applicable. So, for example, we still haven't finished our process decision rewrite, and I think
> that once we have all of our process decisions in place with all the rules documented and all of the references to them strewn
> throughout the code, that is the kind of thing that is meant to be load-bearing in terms of understanding what things need to be
> updated, right? So, if we were to look at changes that were older than that, then those will not be necessarily comparable, and they
> might not respond to the same prompts. Like, prompts and checklists that are effective under the new regime might not be valid under
> the old one and vice versa. So, I think that with that in mind, we should hand this idea off to the process reviewer and make sure
> that the process reviewer notes encompass it so that it can implement this kind of thing in the future. But not only do we not want
> to spend the time on it now, I don't think that the project is in a state where it makes sense to do it now. Sound good?

## 2026-12-23: small fixes must be quick enough to make, and small representative tasks test that (RN-245)

> So for those 14 tasks, I would like you to hold all of them, and I would like you to list them. Actually, no, let, let's not hold
> them. Let's capture them exactly and then send them to the process reviewer, because I agree that we don't want to do these right
> now, because as you say, they will take a builder's time. However, I think that if there are fixes that are small and should be easy
> to make, and we are choosing not to make them because the overhead of making any fix is so big and time-intensive and painful that
> we find that we are just skipping making fixes for one-line changes that we should easily be able to fix, then that implies
> something is deeply broken about our processes. Which, to be clear, is true today. Like, we know that our processes are broken, and
> that's what we're working on. But I do not believe that the correct thing is to say, "Oh, let's just leave things broken because
> it's too painful to fix small things." Like, that cannot be the solution. That's terrible. That's basically just saying that our
> processes are damaged beyond repair and will only get worse over time because fixing things is too annoying for us to ever bother
> doing it. So, like, I actually want all of these things to be fixed, but I think that a good job for the process reviewer is to say,
> "Hey, this is a good set of r- of representative tasks that should be really easy," right? Like, most of these, we should be able to
> fix the one word that's missing from a help message, and that should just be so quick and easy that we just do it, and then the
> builder that does it is only running for, like, a few seconds or whatever. And then within, I don't know, 10 seconds or something,
> or certainly less than a minute, let's say. Like, less than a minute at the absolute most, and even that seems kind of ex-
> excessive. It is done, and then it's queued into promotion, and then it gets promoted with the rest, right? And then it's very cheap
> in terms of tokens, in terms of CPU, in terms of everything that happens. And, like, if we can get our system to that point, then
> that's a good sign. And honestly, that is the kind of task that we might want to kind of make, where as a test of our system, we
> might have certain types of small representative tasks that are things like change a word in a help message or update a label in a
> report, et cetera. And if those things take a long time or are otherwise expensive in some way, in time turns, tokens, RAM, CPU,
> disk writes, whatever, then we should use that as a sign that something is broken about our procedures, and then we should fix that.
> And that will be a core job of the process reviewer. So for now, yeah, let's drop them. But I want them captured so that the process
> reviewer will fix them later, all of them, all 14 of them. Well, I'm sorry, actually, not all 14 of them. I guess only the 12 that
> that we actually want. The already fixed one and the no longer needed one actually should be closed. But the, the other 12 should
> all be fixed later. But instead of keeping them as open tasks, we should record them for the process reviewer, or maybe we just hold
> them or put them somewhere that they will not kind of show up as open. I, I don't know. I don't really care how we do that. But as
> long as they are captured as things that not only must be fixed eventually, but must be fixed in a way that demonstrates that we do
> not need to shy away from fixing these kinds of small tasks. Does that make sense? Can you pass along my message to the process
> reviewer notes along with any required context? Thank you.

## 2026-12-23: filed against closed is not the measure; follow-up work per task worked is (RN-246)

> I also need to remind you, not for the first time, that it is not inherently a problem if we are filing more tasks than we are
> closing. That can, in many cases, be a sign of the project being healthy, because we are able to move forward with large
> undertakings that require a lot of tasks that will take time to complete. The thing that is a problem is if for every 10 tasks that
> we complete, if bugs are introduced or edge cases not accounted for, or work being left incomplete, that requires us to file nearly
> 10 additional tasks just to make the original 10 tasks actually work the way that we're supposed to have them work. That is the
> thing that would be a problem. Now, there is always going to be some ratio that is above zero for this. Like, it is not realistic to
> expect that for every 10 tasks that we work, that there will never be one additional task that floats out of that on average in this
> way. You know what I mean? Like, a 10 to 1 ratio is very good, and in particular, the effort that it would take to avoid having even
> one new bug filed as a result of 10 tasks worked is probably disproportionate, assuming that those 10 tasks are reasonably sized and
> not the sort of, like, one-word fix to a help message or whatever. However, if we have nearly as much follow-up work being filed as
> the work itself, or God forbid, if the follow-up work exceeds the original work such that every bug fix that we make creates more
> than one additional bug, then we're screwed. But there is a huge distinction between that and then the idea that, for example, we
> will do an audit of the code and then clean up our comments and then file new tasks for longstanding bugs that were introduced a
> long time ago over a period of months. Right? Like, that's the kind of thing where if we were to just look at the naive metric of
> new tasks opened compared to tasks closed, then what we're doing with our code comment work would look like an abject failure, when
> in fact, as far as I can tell, it is not. Does that make sense? I would like for you to pass this along to the process reviewer
> notes, because I want to make sure that this sensibility is captured and understood, and it needs to be encapsulated into our
> checklists and into our tooling and into the way that we track tasks opened and closed, because we already have some work that we've
> put in to categorize things, and tasks which are bugs, for instance, are categorically different than tasks which are new work that
> we have decided to do, which is itself categorically different than tasks which are realizing that a previous task was ha- left
> half-finished, et cetera.
