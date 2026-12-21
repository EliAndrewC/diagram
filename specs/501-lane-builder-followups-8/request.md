# Request: lane and builder follow-ups, seventh feature - 497's overflow

497 reached 99 of its 100 tasks on 2026-12-20; this feature takes what it can no longer file. The GM's words below are copied from
497's `request.md`, where the session's earlier words of the GM's on the cap stand too.

## 2026-12-19: a feature at its task cap is left open, not closed

On the session's plan to close 490 at its cap of 100 tasks and move its open tasks to 495:

> Hold on. When we reach a 100 task limit, I didn't think that we had to close the previous task. I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there. But it sounds like we actually close out the existing task. That seems unnecessarily complicated.

(the GM, 2026-12-19, at about 16:10Z)

> We did have a step where we manually closed out one very large feature that had over 700 tasks in it, but that was meant to be a one-time thing, not the general process going forward.

(the GM, 2026-12-19, minutes later)

Read by the session as in 497: a full feature takes no more tasks, its successor takes the new ones, and it closes when its own tasks
are done; nothing is moved.

## 2026-12-20: at the weekly soft cap, running work finishes and no new task starts (499 T10)

> I want existing promotions and validations and builders to complete, but no new tasks to start

(the GM, 2026-12-20, as 499 T10's task line quotes it)

## 2026-12-20: the Stop hooks under the soft cap's pause (499 T23)

> Do any of our stop hooks need to be updated to not fire on every stop when the soft cap is active?

(the GM, 2026-12-20, as 499 T23's task line quotes it)

## 2026-12-20: process decisions sorted for the factory's extraction, per-repository settings, and tags (RN-221)

> Here's another thing I would like to talk about with regards to our process decisions. We have discussed and documented the fact that our software factory code that handles our lanes and the way that we build stuff and everything is meant to eventually be extracted out of the diagram repository into its own separate project. And that means that many of the process decisions that we currently have are things that will also be extracted. However, many of the process decisions are themselves specific to the diagram repo, because they are about maps and things of that nature. So my expectation is that when we extract our processes into a general software factory, then at that time, we will make sure that new process decisions are either repo-specific or core to the general software factory, or maybe just things that can get pulled in, you know? Like, if we pull in some third-party library or if we have a shared library that is used across different projects for sharing process decisions that we do not always want to be in place, but which would make sense for some projects, then that's something that we want to be able to do. In the long run, that will probably also mean being able to have per-repository settings for some of these things. So right now, there might be settings and decisions and numbers and counts and toggles for many of our process decisions, which are basically hardcoded, which would become configurable, not at a global level, but at a per-repository level. Or, I suppose, a per-user level. You know, like, that's probably a thing that we will eventually want, and you should hand what I'm saying off to our process decision notes for later so that that does not get lost, even though it's not something that we are concerned about now. However, this probably means that process decisions need some kind of tagging or labeling so that we know what kind of process decision they are. You know, like if this is specific to maps or... I don't know. Like, to be honest, I'm not entirely sure what kind of tagging is useful or appropriate. But that probably is useful for a variety of reasons, and that itself means that we probably want to do it. Though again, not right now, and I don't even think we need a task for that right now, and I think it's enough for you to take this message and hand it off to the process reviewer notes. Sound good?

(the GM, 2026-12-20, at about 21:40Z. Copied from the session's transcript)

## 2026-12-20: what splitting l7r-gate into one program per area would save (499 T31)

> Please measure how much that would save

(the GM, 2026-12-20, as 499 T31's task line quotes it)

## 2026-12-20: the l7r-gate split approved, high priority (499#0)

> Yes that's enough data for me to approve the whole thing, so please do it and schedule it as a high priority.

(the GM, 2026-12-20, at about 21:50Z, answering 499#0 on 499 T31's measurement: the split by area with the lane calls cut out, 2,060-3,726 s saved over 9 h of l7r-gate builds)

## 2026-12-20: lane-628 bisecting a red no change holds, at splitting run 14 after two hours (499 T34)

> Is there some kind of structural change that we should make? So that this stops happening?

(the GM, 2026-12-20, as 499 T34's task line quotes it)

## 2026-12-20: builders started on a named account, an API key with a budget guard (499 T26)

> when we launch builders we can specify whether they should inherit the currently logged in account or use an API key passed to them via environment variable

> stop assigning builders when we're within a certain distance from being out ... or better yet ... assign them to the other API key

(the GM, 2026-12-20, as 499 T26's task line quotes them)

## 2026-12-20: the status line's builders without the word active, its format a settings file (499 T44)

> I'd also like the word active removed from builders active please

> make it so that kind of formatting can be tweaked by config without any rust changes needed, i.e. the data is interpolated into a formatting string with some checks for length for the conditional stuff

(the GM, 2026-12-20, as 499 T44's task line quotes them)

## 2026-12-20: the finished-run Stop block over the stand-in dispatcher's builder-briefs (499 T64)

> Why do I keep seeing

> Is there some kind of structural change that we should make? So that this stops happening?

(the GM, 2026-12-21T00:56Z by the session's transcript, the first line above his paste of the Stop's `A MAKE RUN THIS SESSION STARTED IS STILL RUNNING` block over `make builder-brief` pid 2479074, the second below it)

## The GM's words 499 T57's trial keeps, carried from 477, 489 and 494 (499 T57)

A builder's l7r-gate build goes ahead of test, lint and pre-warm builds, but not of a short build's first token nor of a build on the
promotion's critical path: these are the GM's words those two rules stand on, copied verbatim from the request files named.

> Can we reserve a builder slot for the promotion queue?

(the GM, 2026-12-17 ~01:2xZ, as `specs/477-lane-builder-followups/request.md` quotes him for 477 T676)

> one commit promoting since 12:11 ... more than half an hour to promote one single commit ... something has become extremely broken about our promotion process in a way that is grinding things nearly to a halt

(the GM, 2026-12-17, as `specs/477-lane-builder-followups/request.md` quotes him for 477 T706, an ellipsis where it cuts his words)

> And then as for the builders spending a lot of their time waiting for build slots, then I agree that that is a problem. And, uh, in general, I guess in queuing theory, this is a well-known problem where if you have some things that are very slow and some things that are expected to be very fast, then you can have a queue really, really build up because the queue is just constantly waiting on the slow things, and then the general solution is to have, like, two queues. You know, this is like the express lane at the grocery store. And so is that kind of what you were proposing when you mentioned making it so that a 0.1-second test does not need to wait nine minutes on a really slow compile? Because if so, then yeah, that sounds good.

(the GM, 2026-12-17, as `specs/489-lane-builder-followups-2/request.md` quotes him for 489 T47)

> Please make sure you evaluate those questions around whether we need "build slots" at all, vs just using the compiler limits, with the ability to designate priority (short) compiles, etc.  That sounds like the key to unlock a major performance improvement, and if we run another 5 hour task overnight that should only be 50 minutes then that will be quite disappoiting.

(the GM, 2026-12-19, at about 22:27 EST, as `specs/494-lane-builder-followups-5/request.md` quotes him for 494 T22)

## 2026-12-21: a count or toggle is a setting the orchestrator changes, never a task (RN-222)

(the GM, 2026-12-21, about 05:01Z, on "I've filed 499 T80 to raise it to 4, and I'm already using 4 when I start doc tasks by hand")

> Then this is something that I see you say a lot, where you have to actually file a task in order to change one of these numbers. So, I think I see you filing a task every time you do something like change the number of builders or change the number of documentation slots or things like that. And that seems like a red flag to me, because if we're just talking about an integer number of things that is allowed to run, then shouldn't that be like a setting in a config file that you can just tweak directly without needing to file a task? I would say that that should be a general rule about how our system works for these kinds of settings. I think that should be generally true with our knobs and toggles and settings of this sort for all of our process decisions. That itself should be a process decision or integrated into one or more of our process decisions that already exist, and our process reviewer should have that as like a generalized part of its whole thing. So please pass off this message to our process reviewer notes. In the meantime, can you identify this and a few other similar things, like number of builders, or like number of compiler slots, or number of quick compiler lanes, or things like that, that we've changed a bunch of times, and I think we're going to want to keep tweaking them. And so I'd like to be able to tweak them quickly just by asking you and having you toggle a number without needing a task. Like, that seems like something an orchestrator should be able to just do. So can you make it a high priority to make it work that way going forward?

## 2026-12-20: builders dispatched whatever validation's batch is doing (499 T39)

(the GM, 2026-12-20, as 499 T39's task line quotes him, lane-628's first pass refusing and no builder started)

> Are we able to structurally fix the scheduler to be able to run in this mode?

## 2026-12-21: research and map work on hold while the work is tooling and process

(the GM, 2026-12-21, about 06:25Z)

> Yeah. So, like, we should consider all research tasks to currently be on hold, and any tasks related to the map and, like, mapping stuff itself, like the actual diagrams and whatnot, to be on hold, because we are currently entirely focused on our tooling and our processes and such. So, how does that affect things?

Held the same hour by make pool-hold, every open task of the research and map features: 488, 487, 480 and 454 (research record), 452 (building plans), 417 and 444 (the hamlet's placement and work budgets) and 478 (the Rust port's map remainder) - 95 tasks, until he lifts it (make pool-hold CLEAR=1 TASKS=...).

## 2026-12-21: why the hook suites are slow in a builder (501 T06)

(the GM, 2026-12-21, about 13:20Z, as 501 T06's task line quotes him)

> why are hook suites so slow? Don't we only run them in a builder when the hooks get updated within that builder? Are the hooks all part of the same crate or something? We should probably split them up if so to make it so we don't need to rerun all of the hook tests when any single hook runs

## 2026-12-21: the default order of the builders' work

(the GM, 2026-12-21, about 16:45Z, on how the scheduler ranks work by default, after the session moved 501 T15, T16 and T09 near the front by hand)

> How is our scheduler by default prioritizing these kinds of things? I mean, I'm glad that you moved these close to the front when I asked, but in general, the priority should probably be first things that I have said I want to come first. So, in this case, that would be like the process, uh, decision conversion stuff that you are scheduling first, so that's good. And then after that should be like catastrophic bug fixes that are just kind of blocking our ability to do anything. And then after that, it should be things that we expect to have a significant permanent positive effect on our throughput. So, these throughput fixes that you're kind of prioritizing and whatnot, uh, probably should by default be scheduled pretty early, right? And then I think that there, there are also documentation tasks and measurement tasks, which I think are able to use the, like, other builder pool like the doc pool, right? Because, like, measurement tasks and documentation tasks don't require a compiler, so they have kind of their own trees and don't run the Rust compiler and stuff. So, they also would get scheduled, especially measurement tasks would get scheduled at a really high priority, but in a way that doesn't necessarily contend with these other things for resources, right? And then speaking of that, uh, how many, like, possible documentation tasks can run at a time, or documentation and measurement tasks if those share a pool? Have we, like, measured or figured out what a good number for that is? Because for a while, I think it was limited to two, and while widening it would not actually change the number of tasks that we have running right now, that probably will change at other times, like before we do the actual process decision rewrite rollout, since that probably will be, uh affected by the number of simultaneous doc tasks that can run.

> And yeah, uh, while I want to prioritize things according to what I said, I think that actually means that actually what I said does need a little tweak in that catastrophic fixes that are kind of blocking everything should actually come before things that I have said should be our top priority, because those catastrophic fixes for things that are, like, blocking everything are necessary in order for whatever I have set our top priority to be to happen. And so, I think that you're right that task 15 and task 16 of feature 501 should come before, uh, trial number 15, and I think that that probably shouldn't require me to rule, because I think me saying that those things are our highest priority, like the process decision rewrites are our highest priority, should be understood to mean that anything such as task 15 and task 16, which interfere with our ability to effectively do them, because they are, like, kind of catastrophic bug fixes, should always come first. Does that make sense, or am I being kind of inconsistent here, and we need to talk more about what the rule actually is in order to ensure that these things are clear for the future? Because I realize that these things are sometimes hard to express in the English language, and so I want to make sure that I'm not doing the thing where I think I'm being clear, but actually am being very ambiguous in a way that will cause problems later.

## 2026-12-21: a builder's memory logged, then a cap set from it (501 T12)

(the GM, 2026-12-21, RN-226; first recorded in specs/499-lane-builder-followups-7/request.md, copied here verbatim for 501 T12)

> Interesting. Okay. Um, this then leads me to wonder whether there should be some maximum amount of RAM that a single builder is allowed to take up. Like, I don't have a sense of what that should be, but basically, anytime a builder is taking up 4.7 gigs of RAM, then that means that it's gone haywire. And by haywire, I don't mean that it's doing something it didn't intend, but rather that it is taking an action which it has not realized the significance of on the performance of our system. And I think CPU is something where I'm not really as concerned about that. But for RAM in particular, then this is something that I want the process reviewer to think about. So, um, we should pass this along to this process reviewer notes, while also maybe thinking about adding some kind of check ourselves. Like, I don't know if we actually have logging on this, so that maybe is something to add where, like, we probably could figure out something like peak RAM usage or I don't know. When, when we're thinking about time turns and tokens, then we log a lot of stuff. And since each builder gets its own process, then I think it should be possible to figure out the RAM usage of that process more or less. I mean, I understand that, like, shared libraries make that tricky, you know? So the numbers might only be approximate, but I think that's fine because we don't need, like, a byte-accurate figure so much as we are interested in kind of, like, categories and thresholds and what the 10th percentile looks like and the median and the 90th percentile, et cetera. Does that seem like some logging that we would be able to add? I mean, I know that a lot of this would be mechanical and therefore probably relatively cheap to do. Um, and I don't know that we need to do something as rigorous as, like, taking the RAM every 10 seconds or recording it on every turn. And honestly, recording it on every turn would be the wrong move anyway, because we might then be recording it at its low points rather than its high points, you know? But surely there is some kind of logging that could be done in a tool-based mechanical way that takes samplings of the RAM that a builder uses, like maybe 10 seconds after it starts and then every minute afterwards or something. I don't know, something like that. That was just a suggestion. I don't know if 10 seconds after and then every 60 seconds after is the right move, but then that lets us kind of figure out, uh, average and maximum recorded. In a mechanical way that is probably relatively cheap, I would think. I assume that what we are logging is already logged in kind of a structured way that is easily parsable with tools and especially with our tools, and that we therefore could make this kind of a change without it being that big of a deal. Does that sound right?

> And then I guess once we have those measurements, we could probably figure out, like, what the maximum amount of RAM that a builder probably needs is, which I'm guessing is only a couple of gigs. Like, I would think certainly not more than three, and even that seems like an outlier. But that's the kind of thing I wouldn't want to have to reason at in advance and would prefer to make as a decision based on measurements, you know?

## 2026-12-21: main's validation left to degrade for now, never by slowing builders (RN-232)

(the GM, 2026-12-21, about 17:55Z, after validation landed nothing on main for 10 hours while promotion to develop carried the work)

> Okay. Main not validating for 10 hours seems like a pretty big deal, which for this exact moment, I will chalk up to just our tooling currently being brittle and that our existing fixes will probably address it. And honestly, even if that is not the case, then it doesn't matter that much since we mostly care about promotion to develop right now, because things landing on main is not a bottleneck because we don't care that much about the main branch specifically. Does that sound right to you? I mean, eventually we will want our validation to be better and not just in the way that you are making fixes now, but really giving it a thorough treatment and making it as efficient as humanly possible while still retaining fidelity. But I guess making it the focus of our attention is probably not good right now because there are other higher priorities given that we don't really care about validation as a bottleneck right now because it is not currently a bottleneck for our work, because things only need to reach develop to unblock new work at the moment.  Does that seem right?

> Okay, yeah. Uh, why would we be waiting for anything to be on main, like, ever? Is that itself a tooling fix? Like, if you have to remember to wait for the correct thing, then the fact that you have to remember should flag this. Um... And then, yes, obviously, uh, it is good if main validation is functional and efficient, because as you say, sometimes it does catch legitimate problems that we would not have to live with for as long. But... Yeah that's a small risk, just like, uh losing 10 hours of work would be a pretty small risk. Like, it could happen, but I'm not, like, super concerned about it at this exact moment. Now, that being said, uh, a thing I do notice is that over time, validation in main seems to be getting worse and worse, probably because we are making just tons of changes to our tooling, which is introducing brittleness. And because main is not a bottleneck, then that means that we are not really taking the care that would be required to keep the wheels greased, so to speak. And I guess something to hand off to our process reviewer notes is that while this is something that we acknowledge as a current temporary circumstance, it is certainly not how we want things to be in the long run. And balancing the efficiency of main against the efficiency of other things will be an important part of the process reviewer, which is dangerous because a thing that has happened multiple times before is that in order to make main more efficient, builders have been made slower, which is not what we want in most cases. I mean, making a builder a few seconds slower in order to make main hours faster is good, but things like making every builder take minutes longer in order to save time in validation is almost never the right move. And the process reviewer kind of needs to understand that, basically.
