# Feature 490 - request

The GM's words this feature comes from.

## 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks

On 477's 600+ tasks (99 open) and 485's 179 (87 open), and files of megabytes some tools read whole (477 plan-review.json 1.6 MB, archive/ 2.6 MB):

> If something gets read in full by tools and it's multiple megabytes, that seems like a really big freaking deal. And if round histories are growing too, then frankly, it sounds like we might want to close out this feature just as a precaution, and then hand this general question off to the process reviewer for later. And then, I don't know, like maybe in the short run, until the process reviewer is able to take a systematic look at this, we could limit ourselves to, I don't know, like no feature growing beyond 100 tasks or something. Like, once it hits its 99th task, then by the time it files the 100th task, it does so in a new feature, either by closing out that feature and moving things over or by filing a new one and leaving the old one. I think that we should close out the feature entirely as a preference, but I guess if the remaining tasks are in progress in the sense of all either being worked or still being, like, scheduled, where all, every task is either currently being worked or is scheduled to be worked, then there's no need to preemptively close it out and move the tasks because we can instead just let the feature close on its own. But this feels like something that is worth being a little paranoid about until we have a chance to have a lot more confidence and assurances about it than we have right now. And also for that matter, um, I'm not sure that it's okay for tasks.md to even be 40 kilobytes, frankly, because doesn't that get loaded, like, constantly? I mean, I understand that that's, like, a sensible size for a single markdown file to be, but for something that is getting loaded just, like, so constantly, assuming that it is, which I might be wrong about, then that's probably the type of file that we want to keep really small. Although, I guess maybe that just gets handled for us if tasks go into their own individual files, because then we don't have a single tasks.md file at all, and then this concern is moot. And then presumably, we would have, like, a directory for completed tasks, and then moving a task file from open to completed would be part of what happens when we tick it off, I guess, I would assume. Does that sound right to you?

> I mean, I do understand what you're saying about trying to make a more systemic fix, but I'm just concerned that, like, if we end up splitting up the large files or archiving things off, but it's still part of the feature that our sub-agents might end up loading in, then it's just kind of a rake to step on or a pit to fall in, or whatever. You know? It's, it's a foot gun, potentially. That's my concern. What do you think?

(the GM, 2026-12-16 ~16:5xZ)

## 2026-12-18: the conversion trials go first, and the rollout waits for his go

> Yeah, that sounds good. I mean, I still want you to stop and wait for my go-ahead before running, like, a big rollout. And in all likelihood, I will wait on doing the rollout until the other queued tasks are done, although I guess we would probably think about whether the rollout should come before or after the spec kit decommission, since I could see the argument for that either way. And if you do trial three and it just kind of goes well and you don't see any obvious ways of improving it, then yeah, go ahead and present me its numbers in terms of, like, what it spent its time and tokens on and turns, and then I'll decide whether to proceed. And if you do see improvements, then go ahead and make the improvements and then do trial four and so on. And I will look at the final thing before giving the go-ahead. And I want you to prioritize the trial in the sense that, um, since I think it's more or less just, like, one to two builders at a time, that if you give them the highest priority, then that will make sure that the trial can proceed without really significantly impacting our other work. Does that make sense? If that sounds good, then please proceed with it. Otherwise, we can talk more.

(the GM, 2026-12-18, on trials 2 to 5 of the process-decision conversions)

## 2026-12-19: ten trials, not five, and two or three good ones in a row before a rollout

> To be honest, it sounds like we already know that we need to extend the trial, because we've had multiple times in a row that each conversion is worse than the last. And although we are still applying fixes, I just don't see how we could have any confidence after trial number five that we're actually good, right? So, we should probably extend the maximum number of conversions that we do one at a time with possible fixes in between by five, so that instead of the five that we had set aside for this one, it will basically be extended to 10. And then, honestly, we should probably have, like, two or three successful conversions in a row that don't require major fixes before we think we're good for the rollout. So, why don't you make that adjustment to the parameters of the trial so that when I go to sleep tonight, some amount of that can run overnight along with the other efficiency improvement fixes since we've got dozens of things queued, which I imagine will still be going in the morning when I wake up. But we ought to have made some progress between now and then, so hopefully that will, uh be good. How does that sound?

(the GM, 2026-12-19 ~04:27Z, on trials 1 to 4's figures)

His correction the same night, to the session's first reading, which had also asked that a trial cost no more than trial 3:

> To be clear, it doesn't have to be less than trial 3 per se, since some process decision conversions might be inherently more work.  Like if another decision is larger, has more rules, is referenced in more places, etc then it might take longer.  But we should achieve 2-3 conversions in a row where afterward there were no obvious problems or improvements afterwards.

(the GM, 2026-12-19 ~04:45Z)

So a conversion is SUCCESSFUL when, after it, there is no obvious problem to fix and no obvious improvement to make; its cost is read
against its own size (bytes, rules, sites cited), never against a fixed bar. The session aims for three in a row, its choice within his
two or three. The rollout still waits for the GM's go-ahead.
