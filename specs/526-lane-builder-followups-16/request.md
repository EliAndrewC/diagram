# Request: lane and builder follow-ups, sixteenth feature - 524's overflow

524 reached 99 task ids by 2026-12-24, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for opening it, and this file holds none. Those its opening rests on stand where they were recorded, uncopied:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, 489's part
  `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: overflow features need no new
  approval", the words `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` applies;
- on the work itself, `specs/524-lane-builder-followups-15/request.md` and the requests it names.

That 526 is the feature taking 524's overflow is the session's choice (its dispatch of 2026-12-24), not his words.

## 2026-12-24: a rule agreed on is carried through everywhere, and an exception to it goes to the GM (RN-259)

The GM, about 1 PM ET, on a hand-in's record listing what main lacks:

> Wait, so we're comparing to main again? Not develop? Why is the hand in comparing to main when we keep saying over and over again, develop is the correct branch to do for all of this stuff? What the heck?

And on the coordinating session's own builds of the tools, dictated:

> And I guess there are probably more things, because I did list a bunch of other stuff. I'm reading your notes for that now, and... I'm sorry, why do we have shared tools for develop and also your own coordinator copy and also promotions own copy? Why are there those three different... things, exactly. And yes, I agree with your... levers mostly, although... Like, like you mentioned the one about your own builds, and again, I don't understand why you have them. Why do you have your own... copies of tools? That makes no sense. Like, I thought the whole point that we established is that develop will compile the canonical copies of the tools, and then we use those. Like, am I... This is another repeated pattern where I, I guess the process reviewer probably needs to take a pass at this at a certain point, but basically, over and over again for months, a thing that will happen is I will lay out a rule, and I will say, "Hey, here is what we are building. We want to only compile the tools in one place, and then everyone uses those tools. We don't want everyone to compile their own version. That's bad. It's the thing that is taking up the most time. We have agreed that it is a bottleneck, so stop doing it. Get rid of all of the other places where it happens." And then I say that, and you agree, and then we make that a rule, and then it's in our project guidelines, and then we sometimes even integrate it into our checklists. And then over the course of weeks, I find out that there are lots and lots of places where we have not done the conversions, where we have not enforced the rule, and where, when I ask about it, you talk about it as if it is not a bug that we've just found, but it's as if like, "Oh, well, yes, we did make that rule, but of course we're still maintaining three separate copies of the tools in violation of the fundamental principle we agreed to." And then when we look, it's like, "Oh, yeah, we're doing that for no reason." Like, there's no reason for it. Now, I can't say for sure that that's what's happening here, because I haven't dived into it, but that's just what it looks like at a glance. So, this is fundamentally a big part of what the process reviewer is about, which is why I want this added to the process reviewer notes. But in this particular case, I'm emphasizing it because I really badly need you to understand that when we say that something is important to do for performance reasons, then if there are exceptions, you need to think, you need to think about that and then either realize that they don't actually apply, or in those rare cases where there really is an important consideration that you have reason to believe that I have not considered that should stop us from doing it all the way and making the other conversions, you must escalate that to me. Now, we have a lot of checks to stop you from escalating things to me, because most of the things that you have tried to escalate to me are things that do not need to be escalated. But this would be the actual example where it's really fundamentally not okay for me to direct you to do a thing, for you to agree, and then for me to find out over and over again over a period of weeks that the reason why we are wasting time and money is because you didn't do the thing that I asked you to do. And so, like... I mean, I hope it's clear that I am saying this in the context of a blameless postmortem. Like, I'm trying to apply systems thinking to this, because just yelling at you to do better is not a solution any more than that would be a solution for a human intern who made a mistake, you know? You-- It's important for us to recognize the underlying causes of failures, and if we see that failures are systemic and repeated, then we have to think about the systemic solutions to them. So, I hope that it is clear that that is the context in which I am conveying this, and that I am hoping that you can work with me to figure out, in the long run, when we pick up the process reviewer work, what it is that we can do about this. And then in the short run, how do we unbreak our really horribly broken processes that are horribly broken in part because we haven't actually done the work that I keep saying we need to do, and that you keep agreeing we need to do, and then we just end up not doing it.

## 2026-12-24: hand edits have a checklist of their own (RN-260)

The GM, in the same message:

> As for hand edits, it sounds like we should have a checklist for hand edits that's separate from the checklist for kind of more considered things.

## 2026-12-24: the reviewer samples the coordinating session's own messages (RN-261)

The GM, about 1:15 PM ET, naming the notice of a background command's end as the example:

> Our orchestrator session still seems super-chatty, e.g. is this really a message which belongs in the main session?

And a few minutes later:

> A thing that the process reviewer should probably do is periodically look at just all of the messages that are in the main orchestrator session over the last hour. I mean, I'm not saying it needs to do this literally every hour. That seems like it's probably wasteful. But from time to time I don't know, once a day or something, look at an hour worth of messages or a random sampling or whatever, and then say like, "Hey, are there a bunch of messages here that should not be in the main session because it wastes turns and tokens?"

## 2026-12-24: a problem the session names comes with its fix (RN-262)

The GM, 2:29 PM ET, after the session wrote of a held tree "That was too slow on my part" and proposed nothing:

> Also, if something has to wait 20 minutes for its ruling and it was too slow on your part, then what is the tooling fix that we are going to make in order to have that not happen in the future? And do we need to expand our checks of your messages? 'Cause we have stop hooks that I think run our messages through a separate LLM checker to specifically ask whether you have promised to do something without filing a task for it. And so, does that need to be widened? Because I'm surprised and considered a problem that you clearly identified a problem, and then there was no proposed fix for it or anything. You know?

## 2026-12-24: the coordinating session ends the sessions it started without asking (RN-263)

The GM, about 3:05 PM ET, after the session asked leave to end a duplicate session of its own:

> Why are you not allowed to end another Claude session on your own? If it's an agent that you started, then why is that not okay? Your job is the orchestrator. That's a key part of your responsibilities. You shouldn't have to ask me.

And two minutes on:

> What do we need to do in order to make it clear for the next time this comes up that you don't need to ask me in the future?

## 2026-12-24: a fix of a flaky test put onto develop at once (526 T42)

The GM, 2:28 PM ET, as the task's line records it:

> if we have failing flaky tests, can we expedite getting the changes actually on to develop when they are critical showstopper bugs that are ruining our ability to have good throughput?
