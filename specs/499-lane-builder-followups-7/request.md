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

## 2026-12-21: repairs and fix-ups outside the builder total, one summed fix count on the status line (499 T81)

(the GM, 2026-12-21, about 05:50Z, the status line's form for the fixes, as 499 T81's task line quotes it)

> 5 + 3doc + 1fix / 6 builders

## 2026-12-20: the remaining crate splitting first (499 T91)

(the GM, 2026-12-20, as 497's request.md records it, the ask 499 T91's task line quotes)

> We should prioritize the remaining crate splitting and the tool reuse, since those sound like really big levers.

## 2026-12-21: the status line's queued count with no run list (499 T85)

(the GM, 2026-12-21, about 05:06Z, of the status line's queued count, as 499 T85's task line quotes it)

> I've stopped seeing the number of queued tasks

## 2026-12-21: the pool's tree limit the builder limit plus three (499 T89)

(the GM, 2026-12-21, about 06:05Z, as 499 T89's task line quotes it)

> the tree limit should effectively be the builder limit plus three ... two repairs and one fix-up running while all builders were active

## 2026-12-21: raise the build slots, then the builders

(the GM, 2026-12-21, about 14:40Z, on a measure-reader's finding that builds spent 44% of their time waiting for a build slot at the host's lowest CPU pressure)

> When you say they spend their time waiting "even when the CPU is quiet", that implies we can have all build slots filled even with o quiet CPU?! How is that possible?! If so weshould definitely raise both the build slot and builders, I agree! Please do things in the order you suggested

The order: the compiler tokens 8 -> 12 first (L7R_BUILD_TOKENS in the stand-in's environment from 14:45Z, so each builder started after it; 477 T621's fit puts 12 at about 6.7 GiB against memguard's kill near 9.3), measured on slot wait and memory peaks; then the builders 6 -> 7 -> 8, each measured on hand-ins an hour and memory peaks.

## 2026-12-21: re-measure the limits after a change in build efficiency (RN-224)

> the laptop doesn't freeze when we hit RAM problems FWIW, but I'm guessing the current limits were from before we did all those crate splits, which save a lot of RAM on average

> please fix that message even though another repo owns the memguard

> This general process of noting the RAM bottleneck and adjusting builders after changes in build efficiency should go to our process reviewer notes

(the GM, 2026-12-21, about 14:45-14:55Z, on the 8 compiler tokens - set from 477 T621's 12-16 memory fit, before the crate splits - and the steps to 12 tokens and 7 and 8 builders)

## 2026-12-20: a terminal closed by the session's restart (499 T25)

> I don't want that to happen in the future

(the GM, 2026-12-20T20:35:16Z, of the terminal tab a watched `claude respawn` of the coordinating session closed)

## 2026-12-21: a builder's memory logged, then a cap set from it (RN-226)

(the GM, 2026-12-21, about 15:15Z, after memguard killed 499 T25's builder's 4.7 GB `script` capture)

> Interesting. Okay. Um, this then leads me to wonder whether there should be some maximum amount of RAM that a single builder is allowed to take up. Like, I don't have a sense of what that should be, but basically, anytime a builder is taking up 4.7 gigs of RAM, then that means that it's gone haywire. And by haywire, I don't mean that it's doing something it didn't intend, but rather that it is taking an action which it has not realized the significance of on the performance of our system. And I think CPU is something where I'm not really as concerned about that. But for RAM in particular, then this is something that I want the process reviewer to think about. So, um, we should pass this along to this process reviewer notes, while also maybe thinking about adding some kind of check ourselves. Like, I don't know if we actually have logging on this, so that maybe is something to add where, like, we probably could figure out something like peak RAM usage or I don't know. When, when we're thinking about time turns and tokens, then we log a lot of stuff. And since each builder gets its own process, then I think it should be possible to figure out the RAM usage of that process more or less. I mean, I understand that, like, shared libraries make that tricky, you know? So the numbers might only be approximate, but I think that's fine because we don't need, like, a byte-accurate figure so much as we are interested in kind of, like, categories and thresholds and what the 10th percentile looks like and the median and the 90th percentile, et cetera. Does that seem like some logging that we would be able to add? I mean, I know that a lot of this would be mechanical and therefore probably relatively cheap to do. Um, and I don't know that we need to do something as rigorous as, like, taking the RAM every 10 seconds or recording it on every turn. And honestly, recording it on every turn would be the wrong move anyway, because we might then be recording it at its low points rather than its high points, you know? But surely there is some kind of logging that could be done in a tool-based mechanical way that takes samplings of the RAM that a builder uses, like maybe 10 seconds after it starts and then every minute afterwards or something. I don't know, something like that. That was just a suggestion. I don't know if 10 seconds after and then every 60 seconds after is the right move, but then that lets us kind of figure out, uh, average and maximum recorded. In a mechanical way that is probably relatively cheap, I would think. I assume that what we are logging is already logged in kind of a structured way that is easily parsable with tools and especially with our tools, and that we therefore could make this kind of a change without it being that big of a deal. Does that sound right?

> And then I guess once we have those measurements, we could probably figure out, like, what the maximum amount of RAM that a builder probably needs is, which I'm guessing is only a couple of gigs. Like, I would think certainly not more than three, and even that seems like an outlier. But that's the kind of thing I wouldn't want to have to reason at in advance and would prefer to make as a decision based on measurements, you know?

## 2026-12-21: guess and check vs measure twice, cut once (RN-228)

(the GM, 2026-12-21, about 15:35Z, on raising the builders from 6 to 8 or 9 without measuring first)

> Also, unrelated to that, but is there really any reason not to just bump the number of builders up to, like, eight or nine? Because before, your argument against doing that was that it probably wouldn't help because we would just spend more time throttled on waiting for builds. But, like, that's not really a downside either, is it? I mean, worst case scenario, it's not faster, and best case scenario, if we make the change now, then things get a lot faster immediately. So, is there, like, a big potential downside that I'm not seeing where you need to take careful measurements before doing the increase?

> For what it's worth, this also feels like a good category of question to pass along to our process reviewer notes, because part of what the process reviewer needs to do in its, like, checklist-based approach to things and as its general guidelines and as part of its sensibility is think about when a measurement is worth spending the time, turns, and tokens to even take in advance versus just doing something because the thing itself is low risk to try. Like, some things we really want to measure in advance because the- there are real costs associated with guessing wrong, and then in other cases, it is cheaper, quicker, and easier to just try something and then see if it works. Now, I don't have a huge amount of confidence about which category this is in here, but I'd like to hear what you think about that, and I would like this question to also be passed along to the process reviewer, and not just about this thing that we are considering in particular, but that kind of general question of under what circumstances we guess and check versus when we take a measure twice, cut once approach.

> In fact, I would love for "guess and check" vs "measure twice, cut once" to be the way the process reviewer records this and talks about these two categories, since they make a lot of intuitive sense to me.
