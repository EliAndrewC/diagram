# Request: lane and builder follow-ups, tenth feature - 502's overflow

502 reached 99 task ids by 2026-12-23 (UTC), the most the cap allows; this feature takes what it can no longer file. No words of the
GM's were given for this feature, and none are copied here. Those it rests on stand where they were recorded:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, his words of 2026-12-18 as
  `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` quotes them;
- on the work itself, `specs/502-lane-builder-followups-9/request.md` and the requests it names.

That 511 is the feature taking 502's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

## 2026-12-22: the named critical work went unworked while other work was filed and done (RN-239)

Okay. So, like, basically, there are some extremely high-priority critical fixes that we identified nine hours ago, needed to land as soon as possible, and you have spent the last nine hours filing new tasks and then doing those tasks instead of doing the highest priority things that we had identified as being absolutely crucial in order to be able to move forward on stuff. Do I have that right? I'm trying to do a blameless postmortem here just to identify what went wrong for the future, and it sounds like this incident is something that we need to pass along to our process reviewer notes, because this is not the first time that this has happened. This is actually what I would call my most common experience, is that if I am not paying very close attention, then the work that is done will be almost entirely disjoint from the work that I have explicitly and repeatedly said crucially must happen and should be prioritized and should be at the front of the queue. And then I will be told that it is at the front of the queue, it is being prioritized, you understand that it's the most important, and then it will literally not even get worked. So, I am just trying to figure out how to make that not happen, because saying not to do it is clearly not good enough. In fact, the fact that this happened makes me concerned that if we dug into all of those new tasks that you filed and then closed, that half of them would turn out to be bad things that we shouldn't even be doing in the first place. I mean, maybe that's too extreme and that won't turn out to be the case, though I have had that happen before, so I'm not even positive.

How confident are you that the work that you ended up filing and putting first is even real work, or that they are fixing real problems that actually exist in the system? Because if you have spent the last nine hours mostly filing new bugs and then not even doing the high-priority work that we already knew were blockers for being able to do very much, then I don't know. I worry that maybe if we looked at those 10 items individually, they would themselves turn out to be bad things that we would want to rip out. I hope not. I certainly hope that that is not true, though I have had that experience in the past, so that's why I am concerned about it. And the whole point of the process reviewer that we are incrementally trying to get closer to building is to try to make that not happen. So I guess we'll see.

Okay, so there have been times that you have said that you are putting something on the front of the queue. What does that mean if not that you were giving it the highest priority? Like, is that the issue here, where, like, there was some way to put things on the front of the queue that bypasses the priority system, and the fact that that was possible meant that you were doing the wrong thing instead of doing the right thing, because there was a correct way to do things and then a bugged way to do things? In which case, we just need to eliminate the bugged way to do things and make the correct way to do things the only possible way?  Either way, whatever it is that we figure out should also be passed along to the process review or notes, I guess.

## 2026-12-23: what would be a problem is changes breeding more faults over time (RN-240)

So we filed FORTY EIGHT bugs overnight?!  Yikes.  Is our tooling becoming more and more brittle over time?

Okay, so it sounds like many of them are from our comment cleanup where we happen to be noticing bugs which have been around for some time? That's a much better sign than if it was just that many new bugs coming up because we tripped over them.

It's not inherently a problem that we're filing more tasks than we're closing, but it would be a problem if the ratio "every X changes we make produces Y new bugs by introducing additional breakage" is getting worse over time.  That's not something your audit will show, but it is something the process reviewer will eventually need to be able to analyze in a systemic way.

## The GM's words the plan of T22 and T23 quotes, carried from where they stand (2026-12-18 to 2026-12-22)

From `specs/489-lane-builder-followups-2/request/04-2026-12-18-the-status-line-s-builders.md` (the GM, 2026-12-18; 489 T72):

> As for the thing about lane repair builders not counting against the active builder limit, I am glad that that is a thing, but I think we probably want to reflect it differently in the status line. So for instance, instead of saying e.g. `7 / 6 builders active` then when there is a lane repair builder running, I'd prefer to see e.g. `6 + 1LR / 6 builders active` or `4 + 1LR builders active`, etc.
>
> Are there other types of builders that count against the numerator but not the denominator?

From the coordinating session's transcript, 2026-12-21T05:44Z (the GM; `specs/499-lane-builder-followups-7/request.md`, 499 T81, holds the form alone):

> Can we combine all 3 of those (CR LR and FU) into `fix`, e.g. this would say `5 + 3doc + 1fix / 6 builders`?  They are all types of fixes, after all. Also, why are only 5 regular builders running?

From the same transcript, 2026-12-22, sent at 17:14Z and again, with its last two sentences, at 17:18Z (the GM, of the waiting tools' memory, 502 T26):

> Yikes. 200 megabytes of RAM, uh, in the tooling, which I'm assuming is like per tool or whatever, does sound like kind of a big deal. So yeah, hopefully that one can be like a high priority to fix. Thank you.  I've had the host session pass along some of its findings, which hopefully will be helpful to you in diagnosing and fixing this. Thank you.

## 2026-12-23: throughput is the goal, not fewer stalls (RN-241)

Minimizing stalls isn't the goal - maximizing productivity is. If we minimize stalls at the cost of slowing things down then that'snot worth it - this is worth keeping in mind now and also for the process reviewer notes.  So let's not start dropping slots if all we're measuring is stalls.  The real measurement, if we want ot consider this option, is before and after throughput.

I agree with not raising the builder count until we have fixes in place we expect to make it work, and then slowly raise it back up with corresponding measurements.

## 2026-12-23: the scheduler starts builders as part of promotion, not validation (RN-247)

Now, as for the automated scheduler doing its starting as part of validation, that sounds like something outdated to me. My guess is that we implemented that back when main, rather than develop, was the branch that things kind of got pulled from for new work. But surely, the automated scheduler should do its starting as part of promotion, not validation, right? And is this something that could be done in the expedited way?

## 2026-12-22: the status line showed four faults and nothing said so (511 T21)

From the coordinating session's transcript, 2026-12-23T04:33Z (11:33 PM ET on 12-22):

> I notice I'm seeing:
> > 14 + 3doc + 9res / 9 builders (empty: light4, light6), 142 queued · 1 promoting since 11:23 (checking) · 118 validating since 8:42 (fix-...
> So this raises several questions:
> - why are there 14 / 9 builders?  Did we raise the count to 14 and then lower it back down to 9? Surely not, so what has gone wrong?
> - why are there 2 empty build queues?  That implies a bug of some sort
> - I thought we turned off validation, so why am I still seeing it show validation happening?
>
> More generally, why didn't you notice any of this?  Should the watchdog be checking things it's not currently checking?  More specifically should it be checking our status line to check for this kind of thing?

The same evening, 04:36Z:

> And to be clear, my 137 was counting the "137 queued" in the status line, which is now 143 queued.
>
> If it turned out 9 builders was too many, then why are we still running that many?!  Why not lower the number of builders or the number of simultaneous compilers?

And 04:39Z:

> Is this a case where, as is often the case when I step away, you just kind of spent the whole evening just going in circles and not actually making progress? Or, like... I'm just kind of unclear on what happened. I mean, basically, while I was here, it felt like we were making good progress, and I kept pointing out the things that were wrong, and then you were fixing them and scheduling them. But there's still stuff, it looks like, that you haven't even gotten to yet that I thought had been queued to be next. For example: `running PostToolUse hooks` still takes many seconds, even though I thought that was a high priority.

## 2026-12-22: why a task prioritization system was not enough (511 T22)

From the coordinating session's transcript, 2026-12-23T04:56Z (the GM, 11:56 PM ET on 2026-12-22), one passage of his message:

> So can you, like, step back a minute and explain how our scheduler works to me? Because I thought that we had the ability to kind of set priorities on tasks. Is that just, like, not the case? When we talk about high-priority tasks and when you talk about marking tasks as a high priority, were you just saying that to mean, like, that you would remember to do something, which is against every core piece of our project guidelines and processes? Or is there some notion of priority, and for some reason, this notion of priority is insufficient to handle what we're talking about? Like, I guess I just don't understand why it is that a basic task prioritization system would not have been enough to cause tasks identified as high priority from getting worked.
