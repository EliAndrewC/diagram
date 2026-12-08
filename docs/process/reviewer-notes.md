# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes)

Load this file when: the talk before the port resumes (449 T437) turns to how decisions about the process get made, or a
session is about to record a process decision on its own reading. This file, `docs/process/reviewer-notes.md` (moved from
`specs/449-rust-codebase/port-talk-gm-goal.md` by 479 T01), is the one place a new note for the process reviewer is written;
other files point at it.

Kept verbatim so that a crashed terminal does not lose it (he had just had one). More is to follow in a later message; it is
appended below as it arrives. Nothing here is decided: it is the statement of the problem.

## What prompted it

The session had recorded, as decided under his standing pre-approval, that a builder's closing step also runs coverage on its
own crates. He asked why; the decision had been made on the count of batch gates that failed, where the goal is task
throughput; it was reversed the same night (`docs/process/process-decisions.md`, "Two tiers of checking", "REVERSED the same night").

<!-- item: RN-001 -->
<!-- SOURCE: GM NOTES -->

> Okay, glad that that's already been fixed, but I guess at a high level, my question is how we can stop this general kind of wrong decision from being made in the future. This relates to a overall project goal that I have not quite figured out how to implement but which is something I want to try to achieve, or at least begin putting in place before we resume our port of the scripted map generation.
>
> Basically, a pattern that we have been going through for months is that I will ask for features and then as more features get added, then one of two things will end up happening over time. Or sometimes both. The first thing is that what I asked for gets implemented, but in a way that results in defects or other things breaking or becoming less correct. Now, when I say breaking, I don't necessarily mean like failing tests per se, although that did happen for a while and we just had a bunch of failing seeds for a long time. But I more mean things like our maps drifting out of compliance with our research. In ways that our tests did not explicitly capture, or everything technically working, but then when I as a human looked at the map, then I would see things that were just visually bad, like Village lanes that zigzagged for no reason. Or waterways that nearly connected but did not quite connect, or my request for a feature turned out to be difficult and then was simply abandoned in favor of implementing something that did not meet the specifications that I asked for, etc.
>
> So in order to try to avoid this, then we ended up with a second set of problems, which was that everything would just end up taking much, much longer. I added layers of adversarial subagent checks, I added fidelity map reviews and making sure that things passed on our reference seeds as well as random seeds and making sure generated every as part of our landing, etc., etc., etc. And that all did reduce the number of issues, but it ultimately caused development to slow down. And in many cases, when I went back and checked how often these kinds of safeguards were preventing bugs, then it turned out that some of them were occasionally preventing something from slipping through, but being a large drag on feature throughput, or they were generally not catching anything and were just taking longer than they were worth, or they were catching things that were not strictly speaking bugs, but just like minor wording tweaks that might be a little clearer, which would then cascade and cause us to make dozens or hundreds of other wording tweaks that perhaps made things slightly clearer, but did not ultimately fix anything that was wrong, etc.
>
> So what I have basically been doing for the last several weeks as part of the Rustport activities that we have been engaged with has been to try to make things much faster by moving to Rust and then trying to very slowly and deliberately make sure that I understand every aspect of our development workflow optimized to the point where reasonable, and we are knocking out all of the low-hanging fruit that would otherwise stop us from being able to implement things quickly.
>
> Now, the thing that I'm trying to figure out how to put into place is how to get you to do some of what I am doing. And here's what I mean. The primary way that I am streamlining our efficiencies is by going through the process of closing out tasks and then periodically up to a few times a day or if I am very busy then at least a few times a week asking for a breakdown of how long things are taking looking at what the bottlenecks are and then asking, hey, could this be parallelized or could step that takes a long time be made more efficient, or how would we reduce the amount of time that this takes? And then I basically just ask you those questions, and then you pitch ideas, and then I mostly accept the majority of them, rejecting only the ones that really seem like they would be counterproductive or seem like they would be a bad idea for other reasons. So it must be noted that I do not accept all of your ideas, but for the most part I tend to end up just asking you what might work.
>
> I have more to say but I want to make sure this doesn't get lost since I just had a tmux crash, so I'll share more thoughts in a followup message.

<!-- END SOURCE -->

## His second message, the same evening (2026-11-26, about 01:00 UTC on the 27th)

<!-- item: RN-002 -->
<!-- SOURCE: GM NOTES -->

> Okay, thanks. I will want some number breakdowns on the 21 tasks that have landed under 2 tiers. Before we move forward, but for now I will finish my thought.
>
> At one point, I tried adding a new type of reviewer or arbiter that for long-running sessions would look at what we had done over the past hour or two every so often and then see whether there were any inefficiencies that we might address. I ended up turning this off and then rolling back most of what it implemented because it was good decisions about what was actually going to make the project better overall. So basically, if it saw that a particular change would have caused one specific task to save a minute or two, then it would implement that change even if that change on net was going to reduce the overall throughput of tasks.
>
> So I turned it off and then decided that I would come back to this idea later, because just asking for this at a high level was clearly not good enough. However, since that happened, we have added quite a lot of tooling around measuring how long things take and measuring where the time goes and having a notion of a checklist-based process for determining what it is that we are supposed to do in various cases, and a lot of other things that I think will not inherently solve this problem, but make it much more achievable for us to have this kind of periodic automated process, which would certainly need to be carefully designed, but which overall might be able to do the kind of thing that I'm describing without needing me to be as actively involved. Because fundamentally, I don't even know Rust, and my involvement has mostly been to look at breakdowns of how much time we are spending on different things, and then ask reasonable questions like "should it be taking so long to compile our Rust code?" or "is there some kind of caching we could be doing?" or "are we recompiling more often than we need to be?"  Basic questions like that, which do not require me to have any actual knowledge of Rust whatsoever.
>
> So I think that if we were able to have not only the guiding principles that we are implementing towards with things like adversarial subagent checks and things of that nature, but also rigorous measurements and throughput calculations and retrospective analysis of how much we would expect something to help, and also these changes how they could be measured at a later date to be shown to have not paid off, such that they would need to be either tweaked in terms of their thresholds and specific numbers, or even maybe backed out entirely, then I think that this kind of automated process that keeps things under control would have the potential to keep our performance in check and maintain and even improve our task throughput rather than resulting in a degradation of our project standards. I would also want to have this process be able to look at things like existing thresholds and conventions that we have set if its analysis points it in that direction. For example, if our unit tests begin taking too long to run, then I think we already have something like a threshold where no unit test can take longer than 1/10 of a second to run, or something like that. But I have no idea if that's a good threshold. Does that actually make sense? Should it perhaps be 100th of a second or even 1,000th of a second? Or maybe something like 1,000th of a second could be the default, but then we might have individual tests that genuinely do take 50 times longer than that for a good reason, which would imply that we should set a much more rigorous threshold but then exempt individual tests. I mean, again, I have not looked at this in depth. And part of the reason is that today, the only mechanism by which this kind of analysis would ever be done is if I personally spent the time, focus, and attention to direct you to look at it. And that's fine for now, but I would love to figure out a generalized periodic automated review process for long-running sessions such as this one, where bottlenecks are identified and remediated in a rigorous and structured way that would have enough guardrails around it to ensure that if I left Claude running for a couple of days, I wouldn't come back to find everything degraded, things taking longer rather than shorter because we overfitted some tuning to a couple of tasks that just happened to be getting worked when this kind of automated review process ran.
>
> So that's the overall goal that I am trying to achieve. And I have some ideas for what that might look like, which are fundamentally not different in concept from the failed version that I tried in the past and then backed out, which I think is probably gone from the code base, though it might actually just still be present and turned off or something. And you should probably look to see if that is there, and then we will want to either just delete it completely if it's still there, or if there is anything worth salvaging, then we can decide whether it gets adapted into this new thing that we are describing. this new thing probably needs its own different type of adversarial subagent reviewers, or maybe it uses the normal ones, but the normal ones need to be updated to have a separate and more rigorous set of questions and checks and analysis which get performed on performance and throughput related tasking. I'm not sure.
>
> I suspect, though, that few things are almost certainly true, one of which is that our initial version of this will not be quite right and will need to be modified over time based on how well it seems to perform. Another thing is that there is a category of what is currently a SpecKit feature and might remain as such, but might also turn into a different type of backlog tasking which is basically that these kinds of performance changes once implemented should probably always come with a reanalysis that happens after some amount of work has been done under the new system. In some cases that might only be a matter of hours if we are doing quite a lot of work and end up landing many dozens of tasks in a relatively short period of time. In some cases it might be days, in others it might be weeks. Or maybe it should just always be all of the above. just on general principle, and that one of the things that we might build into our tooling such that this kind of performance reviewer would periodically invoke some make target in long-running sessions such as this one, which would tell it whether or not we owe a retrospective analysis of some particular tweak or tuning or procedural change or whatever to see how well it is holding up. And that this would include both whatever pre-registered standards were recorded when the feature was implemented in order to possibly falsify its usefulness, as well as any common sense things that the performance reviewer at that time thinks we should look at in addition to that.
>
> How does all of that strike you? I definitely want to begin work on this before we resume our port because this will be absolutely crucial as we proceed with that port. But I don't know whether right this moment is the correct time to actually try to implement this, since we are currently landing other more urgent performance tweaks. And it might make sense for us to capture my previous message and this one in a new SpecKit feature in order to circle back to it when we are ready. I'm not sure. What do you think?

<!-- END SOURCE -->

Reading note (the session's, not his): in the second paragraph "because it was good decisions" reads, from what follows, as
"because it was NOT making good decisions" - dictation.

## What the session found when it looked for the earlier version (2026-11-27)
<!-- item: RN-003 -->

It is still in the code, switched off: the HOURLY STEP-BACK of feature 383 (`specs/383-tooling-caches-and-hourly-step-back/`),
suspended by his words of 2026-10-21 - "let's suspend but not remove the hourly step-back arbitur for now" (405 amendment 4,
T43). `docs/settings/step-back.json` holds `"state": "off"`; `make step-back`, `make step-back-on` and `make step-back-off` are in the
Makefile; the code is `rust/gate/crates/measure/src/measure/stepback_bundle.rs` (660 lines, builds the hour's bundle for the
round arbiter) and `rust/gate/crates/reviews/src/reviews/checkpoint.rs` (554 lines, the hour coming due and the switch).
Whether any of it is kept or removed is his to decide; nothing was changed.

## His third message (2026-11-27, about 02:00 UTC), after the tree-idle measurement

The session had answered his alarm at the second tier's 123 blocking minutes with a measurement (the pool trees idle 23% of
the window, `docs/records/measurements/2026-11-27/tree-idle/results.md`), a fix (451 T394) and a re-measurement target of "under 10%
idle, a guess".

<!-- item: RN-004 -->
<!-- SOURCE: GM NOTES -->

> Yeah, I feel like we can probably capture a lot of the work that we've done over the last few days as examples of things that our goal is that it should be able to know to look for these things and notice these things and suggest these kind of changes. I mean, really, I think at this point we have many dozens of tasks, and broadly speaking, probably at least 10 different, like, categories of interrogating our processes that I have directed over the last few days that might be good reference examples to include when we file the feature, because I think we probably, for each category of thing, want to make sure that it is something that we know to look for and know how to check for, and have a checklist-based procedure for ensuring that we are asking the right questions, and so on and so forth. I don't know if that's something that you can just what, but that probably is something that we will want to do relatively soon.
>
> As an example of the kind of judgment that I am talking about, then I am personally skeptical about something like a target of 10%. In the manner that you described in your recent message. because in fact my mode of thinking is basically that that might be okay, but it also might just be that we actually are strategy for how to do the second tier of checks. Should that simply happen in its own subtree with its own agent? as in the one that I am conversing with right now, be kept as idle as possible all the time so that it is doing basically nothing but coordinating subagents and relaying that to me? This is basically describing the purpose of the primary session as an orchestrator rather than a worker, you know? which is not exactly a distinction that we've had in the past, but which is something that we have been naturally evolving towards, and so it might be that we should be looking at the best practices that others have worked out for orchestration of this type. Relatedly, I know that we are using workflows for some things, I think, but then also not other things. But as we have made more changes, I have no idea whether there are things that we are not currently using workflows for that we should be, or vice versa, based on the many, many process changes that we have made just this week. So that is an example of the kind of thing that I would want this type of performance reviewer, or maybe it's more of a process reviewer, to be able to look at.
>
> I do have a few more high-level thoughts, but this was something that I wanted to make sure was captured. Now, while I work on formulating my additional thoughts on this matter.

<!-- END SOURCE -->

## His fourth message (2026-11-27): THE FUNDAMENTAL FRAMING - no single metric is the target

He says of it: "What I am saying here needs to be the fundamental framing for this feature." It answers the session's proposal,
after his second message, of "one stated number that every proposal is judged against".

<!-- item: RN-005 -->
<!-- SOURCE: GM NOTES -->

> So you had mentioned that your thinking was that we needed to have a single metric that we were optimizing around. But I think that that is both dangerous and probably likely counterproductive. For example, most of what we have been doing over the last few days has been oriented around optimizing task throughput. And that's great because it is the thing that I have been most interested in for the last few days... and also because I trust myself to ask for and approve changes that I think are actually helping with the underlying productivity that I care about rather than with the metric. But consider that if we were literally focusing everything around optimizing task throughput, then we could literally double our task throughput by cutting the scope of each task in half. And we could do exactly the same amount of work with twice as many tasks. Which would not only fail to accomplish the kinds of real productivity that we actually care about in reality, it would actually decrease our productivity by literally doubling our tasking overhead by having us file and land twice as many tasks.
>
> Similarly, I sometimes have looked at the relationship between the number of lines of code in a task and how long the task took to implement. This is very useful because some tasks are very small and serve as a good baseline for things like a simple hook change or a small documentation tweak or a fix for a failing unit test, etc. And then similarly, when we have larger tasks that are a few hundred lines of code, then we can see what the difference is between something that takes a few dozen lines and a few hundred lines, which serves as a useful basis of comparison. However, the moment that we ever integrated lines of code into the metrics that we were optimizing against in any way whatsoever, then that would create a set of incentives that would be very likely if we were oriented around just one metric (even if that metric itself was a computation that took lines of code into account as one of many numbers being synthesized) to result in a negative or even potentially disastrous direction for our project and its standards.
>
> This is Goodhart's Law. Once a metric becomes a target, it ceases to be a good measurement. Goodhart's Law does not in any way imply that we should not have metrics or that we should not try to improve our metrics, but it argues against exactly the kind of one guiding metric that you had proposed previously, and requires us to take a more holistic approach. So I think that one of the fundamental and foundational questions that we have to ask about our process reviewer is which metrics it should consider, and then how it should synthesize those metrics into judgments about whether our processes are getting better or worse. I have no objection whatsoever to looking at the number of lines of code being implemented, because that's something that I do myself when evaluating these kinds of things, just as I have no objection to looking at overall test throughput, or the amount of time that we spend running unit tests, or our utilization of our builders compared to the amount of time we spend idle, etc. Those all seem like good things to look at, and it probably is useful to use some of that data in order to synthesize some high-level metrics about productivity. But I don't think that it is safe for us to then declare that optimizing those metrics is the goal. This would be true even if there were not non-numeric hard to quantify things involved, like whether the maps looked good, or whether we feel that the amount of time that it takes to make minor wording improvements to edit prose for clarity is worth the cascading time and tokens that are being eaten up, etc.
>
> What I am saying here needs to be the fundamental framing for this feature. And so I think that this message should be captured alongside the others in the feature so that when we proceed with it, we can keep all of this in mind as we figure out how to balance these different needs which exist in tension with one another. because optimizing ruthlessly just for the metrics leads to disasters of the sort that Goodhart's Law calls out, but just going by what feels right at the expense of metrics leads us to absolutely unacceptable places where 5 lines of code take 15 minutes to implement.

<!-- END SOURCE -->

## His fifth message (2026-11-27, the morning after): TOKEN COST is as important as throughput

He asks that it be added to these notes. It extends the fourth message's holistic assessment: token cost is one of the measures
that assessment must weigh, with a breakdown by task, and the tooling it needs belongs to the process reviewer feature.

<!-- item: RN-006 -->
<!-- SOURCE: GM NOTES -->

> Sure - something I didn't emphasize in my discussion of a process reviewer before but which is crucially important, is token cost.  That's just as important as task throughput, since over the course of a week, the real limit on throughput is often tokens.  So whatever metrics we gather must include token cost, such that our holistic assessment of whether things are getting better or worse includes the token costs of each task, ideally with some kind of breakdown.  that will probably require additional tooling improvements, which we can handle as part of that feature - please update our notes so far to include this message about it

<!-- END SOURCE -->

What the session knows today of where token cost is and is not recorded (2026-11-27; a starting point for the feature, not a
design): `make review-cost` and `docs/records/review-ledger.md` record each review pass's tokens in and out (cached and not); a builder's
own report carries `subagent_tokens` at its end, but nothing books it to a task; 451's request (item 4) notes an agent's token cost
is "Not logged today"; `make task-time` books minutes by category, never tokens. 451 T499 (in flight) measures one slice: how
many bytes of the plan builders read into context.

## His sixth message (2026-11-27, the afternoon after): the MACHINE's resources as metrics - CPU, memory, disk space, disk writes and the file-system journal

<!-- item: RN-007 -->
<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. And then I guess we should probably also add on to our process reviewer something about how the metrics that it is monitoring to see how the system is doing should include things like CPU usage, disk space usage, memory usage, and also probably something disk writes, we have had periods of time in which the thing that is the bottleneck that we're in contention for is the file system journal. That's actually not something that I have made any attempt to optimize just yet, but literally might be something that I could imagine speeding things up if we made some tweaks. So it feels like a thing that we want to make sure that we are able to keep an eye on. So please add this message to our running list of my messages about the design of the process reviewer. So that this is something that we will take into account when we design and implement that. Thank you.
<!-- END SOURCE -->

What the session knows today of where these are and are not recorded (2026-11-27; a starting point, not a design): the clone's
memory and load sampler (451 T274, `make sampler-start` / `make sampler-report`) writes a JSON line every `L7R_SAMPLE_S` seconds to
`l7r-events/samples/mem-samples.jsonl` in the git common directory - the cgroup's memory and the load average, nothing per process
and no disk; `make disk-audit` reports disk SPACE by area against its budgets when run, keeping no history (it found the build
cache at 246.8 GB against 100 GB that day, filed as 451 T515); nothing records disk WRITES, I/O wait or the journal's contention
(jbd2), though the journal was the contended resource on earlier days; CPU is seen only as the load average.

## His seventh message (2026-11-27, the afternoon after): every measurement says HOW MUCH WAS GOING ON - compare like with like

<!-- item: RN-008 -->
<!-- SOURCE: GM NOTES -->
> Okay, that sounds great. And yeah, good catch on the coverage in the builders, because that was not something that I realized had somehow slipped back in. I mean, I am obviously reading what you're sending to me, but there's a lot of stuff, and so I am liable to miss things. So I'm glad that that was caught rather than us redoing a costly mistake. I do look forward to seeing the final numbers after we are done putting everything together and I guess we should make sure when we're measuring performance that we are kind of like generally how much is going on at the time, you know, like we don't want to do anything silly like capture performance metrics when only one builder is running, and then capture performance metrics when four builders are running, and then compare them without noting how much was happening at the time, because that sort of thing could cause us to think that things are getting better or worse when actually all that's happening is that we are looking at the system when it is implementing different numbers of tasks. Of course, this is something that I would hope that a process reviewer would be smart enough to see, and indeed the entire purpose of having an intelligent process reviewer is to not fall into this kind of trap. But we still want to clear away as many pitfalls as we can think of in advance to minimize the chances of having the process reviewer step on those rakes, so to speak.
<!-- END SOURCE -->

What the session knows today of where concurrency is and is not recorded (2026-11-27; a starting point, not a design): the pool's
log (`builder-pool.log` in the git common directory) records every handout and release, so the trees held at any second can be
rebuilt; `make task-time` prints a "Working at once" line (how many actors worked together) for the window, not per task or per
figure; the memory sampler's report (451 T274) has a row for each count of pool trees held; the machine's load average is sampled
but not joined to any task's figures; no figure in `make task-time`, `make review-cost` or `make where-time` carries the
concurrency it was measured under, so two windows can be compared without it.

## His eighth message (2026-11-27, the afternoon after): METRICS THAT DO NOT MEASURE WHAT THEY SEEM TO - and checklists, proportionate, that are themselves measured

<!-- item: RN-009 -->
<!-- SOURCE: GM NOTES -->
> Okay, that all makes sense. And I guess thinking about our process reviewer, this is also a new category of thing that I want to make sure that our process reviewer is looking out for. Because even if we manage to avoid the Goodhart's Law trap of ruthlessly optimizing for some metrics which do not actually accomplish what we are trying to accomplish, Another pitfall with these kinds of metrics is that they may end up not actually measuring what it is that they intuitively seem like they would be reflecting. And when we are interrogating the results, then it will make sense from time to time to sanity check whether we are looking at what we think we are looking at.
>
> So that is definitely a category of thing that the process reviewer needs to be keeping in mind. You know, like whether the metrics reflect reality, whether the thing that someone believes them to represent is what they actually represent, and whether the conclusions that you would naturally reach after looking at them are accurate or instead the result of a metric being misleading or even in some cases bugged.
>
> This is all very difficult and obviously a trap that the process reviewer could potentially fall into is to have its own work require so many different layers of checks and reviews that it itself becomes the inefficiency that we are trying to avoid in the project. So mentioning all of these different categories and talking about the level of rigor that we aspire to should not be taken to mean that every single potential pitfall needs many different nested layers of measurement and review and adversarial checks before the process reviewer can do anything. But on the other hand, every potential pitfall that we are calling out here are things that we have run into, and so we do need to make sure that we have some kind of framework in place for detecting, evaluating, and spending an appropriate and proportional amount of time on all of the things that make a system like this function smoothly.
>
> So this message here is another one that I think should be added to the growing list of messages that I have sent about the process reviewer, so that when we start it, this is something that we are able to keep in mind. Because I think we probably will want things like adversarial reviewers that can be invoked when appropriate. Which is to say, not every time, but also not never. and I don't really know offhand what that looks like, but this is certainly a core part of what the process reviewer needs to be able to handle. Because otherwise, it can end up with a garbage in, garbage out set of optimizations.
>
> In fact, one way that this kind of thing might be detected that does not require cleverness or insight per se is that if we think about what might happen as a result of our metrics being bugs or misleading, then what we would often see, I think, is either making some optimization and then having it not result in the change in metrics that we would expect, and even potentially having it affect our metrics in a way that we would not expect. For example, let us consider this case of the way that our compilation was being tracked, which I would argue is misleading to the point of being bugged, hence why it is good that it is already being fixed in that task that you filed. I could imagine us making some compiler optimizations and then seeing them basically not move the compilation times at all, because many of the counts of when the compiler was invoked in those metrics, the way we were collecting them before, were counting times that the compiler did not in fact actually run, because we were using the already compiled stuff because there were no changes since we ran the linter or whatever. And then conversely, I could see us making a compiler optimization, and then for some reason, the linter stage got a lot faster because what was actually happening under the hood was that our compilation was happening in a step that did not advertise itself as such, and therefore the gains were real, they just showed up in a different place than what we would expect because of bugs in our metric classifications.
>
> So the process reviewer should probably have something that it is doing that is more or less standard when it notices this kind of outcome. And I suspect that this is something that should be checklist based. Like, I would expect that just about everything that the process reviewer is doing should probably be checklist based. And this kind of thing should be either integrated into the checklists that it is using, or perhaps be its own separate checklist, which becomes invoked when this kind of thing is noticed, or most likely both.
>
> I don't remember whether we have specified that the process reviewer should be checklist based, but I can't imagine that it could work any other way and then still actually do what we need. Though, of course, the meta-meta concern is how those checklists themselves get evaluated and updated, etc. Which probably needs its own checklist, haha. and also needs to be made part of the process, because this is a category of concern where if we find ourselves missing the same thing, then maybe one of the reviews that we do is to look for categories of problem and then see whether there are checklist updates that would catch these things, while also reviewing our checklists for their cost, because every step on a checklist has costs as well as benefits. And so we need to be able to measure how often a step is catching something, and also how much it costs to have that step on the checklist, etc., etc. And I suppose that all of our other checklists could probably be evaluated that way as well. Well, maybe not all of them per se, in the sense that, like, our use of SpecKit involves checklists, but that's a different type of checklist than what I'm talking about here. I'm talking about procedures that we execute repeatedly for which we use checklists and checklist-based tooling in order to ensure that we perform every step and don't leave things out, etc. So all of this should definitely go into the process reviewer notes for when we eventually begin on that. Thanks.
<!-- END SOURCE -->

What the session knows today that bears on it (2026-11-27; a starting point, not a design): the earlier messages here do not yet
say the reviewer is checklist based - this is the first that does. The case that prompted it is 451 T522: `make task-time`'s
"compiles" counted only the checks' build steps, not clippy's lint passes or the pool's prewarm builds, and T417's counts did not
match the runs in its own tree. Pieces that already measure a repeated procedure's steps for cost against yield: the audit register
(`docs/process/audits/`, 41 entries, `make audits` - each optimization or procedure with its measurement, its falsifier, a threshold, a
cadence and a last audit, 451 T259), `make tool-yield` (how often each tool runs, how often it changed something, its misfires;
feature 406) and `make fix-yield` (did each tooling fix save what it was meant to, its measure before and after; feature 385). The
GM's "an optimization that does not move the metric it was meant to, or moves another" is close to what `make fix-yield` asks of a
tooling fix, read the other way: a metric that does not move is evidence about the metric as well as the fix.

## His ninth message (2026-11-27, the afternoon after): the reviewer TUNES ITS OWN DEPTH AND FREQUENCY - and a long run of constant tweaks is a red flag to escalate

<!-- item: RN-010 -->
<!-- SOURCE: GM NOTES -->
> I haven't looked into what you're actually talking about when you mention the upfront bookkeeping problem again. But if you keep running into the same problem, then is that something where a process fix is reasonable? And also, it looks like this is an issue with the landing reviewer rather than the mechanical landing stuff. And I guess evaluating our subagent checks should also be a thing that our process reviewer is able to do. Again, not like every time or whatever. And I think that one of the toughest things is going to be to try to figure out how to get it to engage deeply enough to get real findings without having it scrutinize every little aspect of every task that we do in a way that would essentially double our work and token consumption and whatnot. which itself is something that the process reviewer should be able to self-evaluate about itself. You know, like, that is a tunable knob in terms of how often it fires and how often it goes deep on a task and how often it finds things that it should be able to adjust over time.
>
> As with all things, there are pitfalls there as well. So for instance, I could imagine a pitfall in which it decreases the rate at which it does these kinds of checks, the less often it is finding anything because it is less necessary, and then increases them the more often it is changing things. But then if that ends up resulting in it making changes which it then has to back out, then it will just be making changes constantly because it is tuning and tweaking minor things, none of which are really working. And that's the kind of failure case that might not be obvious if you're in the middle of it. Though I suppose a general principle is that having to be making a bunch of constant process tweaks over and over again for a protracted period is itself an enormous red flag. The mere fact that we have been doing that for most of the last week is itself a bad sign about how much technical debt and cruft and bad processes we allowed this code base to accumulate. Now that doesn't mean that the tweaks that we've been making over the last week are themselves bad. And certainly I would not want a process reviewer to have looked at what we were doing and then decided to stop because making many days of tweaks meant that we were on the wrong track, since it obviously does not inherently mean that, but it certainly is a red flag and something that even as it continued its work, I would hope would get escalated to me, even if that escalation did not stop it from proceeding, you know? and probably there is some separate evaluation that gets performed which is itself probably checklist based, just like everything else, that is itself triggered by being in a protracted period where we are making lots of constant tweaks like this, especially if those constant tweaks results in us continually lowering rather than increasing the frequency at which we have to do an in-depth review of our recent work. which again is not inherently wrong, but is always concerning.
>
> This all feels like another message that ought to be passed along and saved in our growing list of messages for the process reviewer feature when we eventually work it.
<!-- END SOURCE -->

What the session knows today that bears on it (2026-11-27; a starting point, not a design): the review agents' own yield is
partly measured - `make review-cost` and `docs/records/review-ledger.md` give each pass's cost, `make tool-yield` how often a check changed
something - but nothing tunes a check's frequency from its yield, and nothing counts how many process changes a window made or
reversed. The reversal tripwire (a block an earlier version had and a later dropped coming back, root CLAUDE.md) is the nearest
thing to "changes it then has to back out", per plan section, not across the process. The case that prompted the message: the
day's landing refusals for figures with no date-and-method label and knobs with no audit entry, which mechanical checks find only
at landing because nothing runs them where the work is written.

## His tenth message (2026-11-27, the afternoon after): the SIZE LIMITS as tunable knobs - files, functions, documents - reviewed eventually, without rethinking everything every time

<!-- item: RN-011 -->
<!-- SOURCE: GM NOTES -->
> Speaking of token efficiency, a good example of a tunable threshold, or actually I guess it's a set of tunable thresholds that I picked somewhat arbitrarily a long time ago and then have not really ever tried to measure or evaluate or compare to best practices: limits on file sizes, and I guess also function lengths, although I think the limits on function lengths have perhaps gone away after we ported from Python to Rust, and maybe should come back, or maybe has not been an issue in the new code. But we have a limit to how large our documentation files can be before they have to be split. And we also have a similar limit on how large source code files can be before they have to be split. And I definitely never tried to figure out what optimal sizes were there. I just saw that things being many thousands of lines of code was a problem, and that Claude.md files and other documentation files being very large was a problem, and so I did something about it by having our tooling enforce file size limits, but that's exactly the kind of thing that probably deserves some eventual review, some eventual informal research about best practices, and then if we make some tweaks, then the kinds of measurements that we are now capturing should be able to give us some insight into whether those tweaks appear to actually matter in a meaningful way or not. And of course, the way in which we are enforcing those limits might also be worth a look, because, for example, I think that for source code we check lines of code, and for documentation files like aclaude.md we enforce a file size limit, and for all I know file size is just the correct one to use everywhere rather than lines of code. But again, that wasn't something that I put a lot of thought into. I just addressed a problem, but now that we are trying to think these things through in a more rigorous way, these are the kinds of questions where I want to make sure our process reviewer does not end up rethinking our entire project structure from first principles every time it looks at anything... but I also don't want it to just miss these kinds of tunable knobs that have a real impact on the time and tokens that our tasks can take. So go ahead and record this message as well alongside the others for when we pick that up. And I will continue to leave these kinds of musings as we go for when we try to design this, which I must say seems very daunting, but I still ultimately look forward to giving it a try, you know?
<!-- END SOURCE -->

What the session found of today's limits (2026-11-27, a quick read, not a survey): a source file past 1,000 lines is refused
(`rust/gate/crates/checks/src/checks/file_scale.rs`, `MAX_LINES`, escape `FILE_SIZE_OK:` with a 40-character reason; a directory
past 5,000 files too), by LINES; the function cap did NOT go away in the port - clippy's `too_many_lines` at 100 lines
(`clippy.toml`, feature 444 T17), and builders met it twice that day (451 T512's and T521's test functions); a research question's
prose past 20,000 BYTES needs a ruled exception (`research/size-limits.json`, the `size-exception` agent). Where the CLAUDE.md and
other documentation caps are enforced was not found in this read. So the limits measure in different units (lines for code, bytes
for research prose), as the GM supposed.

## His eleventh message (2026-11-27, the afternoon after): INFORMAL RESEARCH on best practice before a tweak - structured, recorded where it is found again, never the formal record's rigor

<!-- item: RN-012 -->
<!-- SOURCE: GM NOTES -->
> Okay, so looking a little bit more at these numbers, I believe that we already might have some tooling in place that urges us to batch our commands in order to limit the number of turns that we do, which itself limits the amount of like thinking and stuff that we end up doing and whatnot. That is an example of the kind of thing that our process reviewer should be evaluating and measuring the effects of, and possibly even tweaking, or maybe not tweaking because it seems like it's fine. But I guess something that we would want the process reviewer to do as part of making these changes in a way that is probably integrated into its checklists is doing informal research on best practices. As we've discussed when planning the orchestrator system, we ourselves have been converging on a lot of best practices that already existed, and our implementation of the orchestrator pattern is mostly us combining our project's structure that we developed independently with the lessons learned from the rest of the internet, using the same tools and trying to accomplish the same kinds of tasks. which is great. And I think that it would be a mistake if our process reviewer were to do a whole bunch of exhaustive research every time it considered tweaking a setting. On the other hand, it would be just as bad if it tried to discover everything from first principles itself, rather than going out and looking up the current state of the art and the existing best practices and guidelines and recommendations made by others about this kind of thing.
>
> Now, like I said, I keep referring to this as informal research because I do not believe that it should have the same structure as our project's formal research into academic papers and pre-modern farming and the way that we handle quotations and citations and translations and all of that stuff. That is all totally overkill for this. However, I do think that we probably need to establish some kind of structure to this research, even if it is kept somewhat less formal. I don't think that we need the same level of subagent checks and all of that stuff, nor do I think we need to maintain a citation index or have rules about quoting sources exactly or anything like that. What I do think we would benefit from, though, is that when we perform research informally on these kinds of questions for things like the optimal file size of CLAUDE.md files and the limits of function lengths and how large Rust files should be allowed to grow to when AI tools are managing them, and whether those limits should be on lines of code or file size, etc., etc., etc., then it is probably useful to document which of these things were researched, when we did that research, kind of just like what the findings were and our level of confidence in them and whatever like nothing nearly to the degree of rigor that we put into our project research itself, because that is something that we are communicating to others and thus we need to be extremely scrupulous about it. Whereas here, what we're basically just trying to do is save ourselves time and tokens, and when we look at something in the future, if we see that we recently did a research pass, then we can kind of just know that, hey, it's unlikely to have changed in that amount of time, and so we can just look at what was found last time in terms of whatever it made sense to record when we did the previous research. which again does not need to be a formal write-up or summary or whatever. It's just whatever we captured in our decisions and reasoning that it made sense to document in a somewhat structured way. And all of this, in terms of what I'm talking about, in terms of how we do our research and what we end up recording and where it is so that it doesn't get consumed every time we read something, but then is available in a known location for whenever it is that those things are reevaluated, that all can be part of our checklist-based processes used by the process reviewer. So please go ahead and save off this message as well alongside the others, which on the one hand makes things continue to feel daunting, haha, because of everything that I keep adding as I muse about this, but also does make me feel like there is some framework that we will be capable of implementing that will at least be interesting to experiment with, and which has a real possibility of being able to accomplish what we are setting out to achieve with this process reviewer.
<!-- END SOURCE -->

What exists today that bears on it (2026-11-27; a starting point, not a design): the batching guard he means is
`rust/guard/src/guards/batching_hooks` (T020) - a run of single bare reads is refused, the turn told to send the calls it already
knows in parallel; its effect on turns or tokens has not been measured. Informal research of this kind has so far been kept ad hoc:
the orchestrator notes beside this file (`port-talk-orchestrator-research.md`, 2026-11-26, and `port-talk-orchestrator-update.md`,
2026-11-27, each dated, its sources and a confidence note) and feature 461's `research.md` R1 (the reuse decision); and
`docs/process/process-decisions.md` keeps each process decision with its numbers and what would reopen it - but there is no known index of
which process questions were researched when, which is what he asks for.

## His twelfth message (2026-11-27, the afternoon after): REVIEW ROUNDS AND THE ARBITER as tunable process; each review leaves a RECORD found again; attribution across many changes; checklists that prompt the step back

<!-- item: RN-013 -->
<!-- SOURCE: GM NOTES -->
> Other examples of things that I would want the process reviewer to be able to take a look at and to perhaps periodically inspect and be able to measure and evaluate when it made sense to do so, which I bring up because I just saw a reference to it in this very session in the message that you sent right before my previous message: our way of handling review rounds and an arbiter. we kind of arrived at that through trial and error based on when I noticed things going haywire. And that resulting in me doing things like adding an arbiter and limiting the number of rounds. But those kinds of decisions, which include things like what the number of rounds even is, are things that probably should be looked at, because I can imagine a different number of rounds being optimal, or the job of the arbiter needing to shift, or who performs the edits, where there's a lot of options where the original writer could be the one to perform the edits, or it could make sense for the reviewer to perform the edits, or it could make the most sense for the arbiter to perform the edits, or some combination. You know, I've been through this at work, and we actually bounced through multiple different implementations of the same thing for a different type of subagent review and editing process. And that has been very instructive. And so I have some expectations about which of these options is likely to be best, but it does occur to me that I have not really backported most of that into this project. And I expect that that is something that it will make sense for the process reviewer to look at.
>
> I believe that our process reviewer notes already include something about how the act of reviewing these things should create a record and that record should not always be read like every time in every session because that's a big waste, but it should be available for the next time that we do look at something where we can see what our reasoning was, what measurements we took, when the review happened, whether or not we performed any research into best practices related to it, how we would know later that something was effective at achieving its goals, like what we expect to happen that is good as a result, etc. If that's not already in our process reviewer notes, then as we add this message to the growing list of messages that are there, then I suppose this will cause it to be added. But one thing that it does occur to me that will make this kind of post hoc evaluation difficult is that even if we are doing the thing that I think we have already proposed, in which we look at something after the fact, like hours, days, and maybe even like a week later or whatever, or perhaps it's after some threshold of number of tasks executed or some threshold of whole new features or whatever it is that we decide to do, Then if we have made a bunch of different process related changes over that period of time, then it could potentially be difficult to attribute the differences to on specific change or to have our before and after not be conflating effects from many different process changes. This is of course unavoidable, and hopefully our checklist-based procedures will suggest some courses of action so that we are not helpless in the face of this challenge. Indeed, our checklist-based processes will hopefully exist not only so that we don't skip steps, but that we are encouraged to take this kind of bird's eye view. indeed, one of my concerns about using checklists as we do is that there is the potential for them to be limiting, where we only do the things which are on the checklist and then check things off as soon as we have technically completed the item, when in fact, to some extent, the purpose of these checklists is to remind us to do things like step back and think deeply about what we are doing and whether what we are seeing makes sense and whether there are obvious problems that should be addressed, etc.
>
> which itself, of course, must be balanced against the actual efficiency requirements of getting things done, because if we take the bird's eye view and rethink everything from first principles every time we look at anything, then that will eat all of our time and tokens, and then we won't actually get anything done with the project, haha. But I think I've already mentioned that concern, so I believe that will be taken into account on account of already having been mentioned, in addition to it being mentioned in this message, which will also go into the process reviewer notes.
<!-- END SOURCE -->

What the session found (2026-11-27): no earlier message in this file states the review RECORD as he describes it here - what was
reviewed, when, the reasoning and measurements, any best-practice research, and how a later look would know it worked - so this
message is where that requirement is first written down (his eleventh message's research index is the nearest). The audit
register (`docs/process/audits/`) already holds several of its fields for an adopted optimization: a measurement, a falsifier, a threshold,
a cadence and a last-audited date. The review rounds and arbiter he names today: a check's third round on one subject is a tripwire
owing the `round-arbiter`'s ruling (root CLAUDE.md, "Development workflow"; features 375 and 432); who edits is today the writer, the
reviewer only judging.

## His thirteenth message (2026-11-27, the afternoon after): a LABEL for each process decision, named where it applies, its record in one place

<!-- item: RN-014 -->
<!-- SOURCE: GM NOTES -->
> One thing that probably is worth adapting from our formal research is the convention of having our processes or decisions or names or, you know, just like anything that has an associated research record be labeled or ID'd or whatever, such that in the code itself, you know, we don't want to repeat all of the information, but, you know, If we have a name or ident or label for the review round limits, you know, like maybe it's literally just `REVIEW_ROUNDS_LIMIT` then that string could show up in the comments of the code or CLAUDE.md files or wherever it is that it gets mentioned, and then that is the way in which, when we are reviewing things, we find the previous decisions and measurements and informal research into best practices and what have you. I mean, otherwise we might end up just re-explaining everything in a bunch of places, which violates the dry principle and means that we don't have a single source of truth and all of that, whereas having this kind of label that has an implicit meaning that tells us where it is that we can look to find that information in its one canonical source of truth that is able to be kept up to date because it follows the dry principle, then that is probably a good thing to do. So please add this to the process reviewer notes. Thank you.
<!-- END SOURCE -->

What exists today that is close (2026-11-27; a starting point, not a design): the audit register names each knob it covers by its
constant (`covers: STALE_HOURS`), and the push refuses a new knob no entry covers, so a constant already leads to its record, one
way only - the code's comment does not name the entry; the round arbiter's rulings are cited in code and plans by key
(`ask:449-phase4-slices`); a measured figure in a spec cites `m:<key>` into `measurements.json`. Much of the code still re-explains
a decision in its doc comment (the measurement, the GM's words, the alternatives) in place of naming one record - the duplication
he describes.

## His fourteenth message (2026-11-27, the afternoon after): HOW OFTEN TO COMPILE AND TEST - turns cost time and tokens, but the naive cut makes things worse; a change judged on every metric, at once and days and weeks later, automatically

<!-- item: RN-015 -->
<!-- SOURCE: GM NOTES -->
> Now getting back to the actual numbers, We ran the unit tests 19 times and we ran the compiler 40 times. This is for a task which had 369 new lines of code and an associated 831 new lines of unit tests. So just doing some quick math on that, We're looking at about 1,200 lines of code. And so just doing a bit of rounding, that means that we were running the unit tests once for about every 60 lines of code that we wrote, and we were running the compiler about once per every 30 lines of code that we wrote.
>
> Now, I don't know what is optimal, and this is exactly the kind of ratio that I am nervous about trying to optimize for because Goodhart's Law being what it is, we could certainly "improve" those ratios in a way that does nothing to help our throughput or token efficiency, and which in fact ends up hurting it. But now that we are talking in a rigorous way about the kinds of things that I could imagine helping, even though I don't know for sure that they would help, which is why the metrics are important, even if they are not everything, then I wonder whether doing larger amounts of work between compiler runs and even between running unit tests would make things more efficient, both in terms of time and tokens. Again, I genuinely have no idea whether or not it would. It could be that what we are doing is already optimal. And it could be that what we actually should be doing is running the compiler and the unit tests even more rather than less. I am just throwing out ideas here, partially to make sure that this is something that our process reviewer eventually looks at, and partially just to make sure that this is the kind of thing that our process reviewer is able to evaluate within the framework that we establish for it, rather than being something that it never occurs to it that anyone would even look at. because optimizing the number of turns does really help in terms of token consumption and also in terms of time, because turns take both time and tokens. And when thinking about what it is that actually optimizes turns, then we need to be smart because, like I said, many of the things that I can think of that would naively reduce the number of turns probably actually make things worse. For example, write all 1,200 lines of code in one single pass with no iteration whatsoever would "accomplish" a lot more while "saving" many turns and much time... except that if I had to guess, then what would actually happen is that we would spend far more turns and far more time on the feature as a whole because the amount of sloppiness and bugginess and cleanup that would be required if we tried to do everything all at once would cost more than what we "saved" by doing things in one pass. This is why we are trying to collect a lot of metrics and not give any one of them supremacy, because I would hope that any attempts that we made to tune or tweak our procedures and do things like try running the tests less often or try running the tests more often or whatever would result in measurements that demonstrate not only whether we achieved the specific difference in metrics that we were aiming for, but whether as a whole all of our other metrics and our general holistic assessment of the code base and the project and how things are going would then indicate whether or not this was a success, or whether it was neutral, or whether it actually made things worse. And if that is something that we are doing in both the immediate aftermath of making the change and also like after a few days and then also after a few weeks or whatever, in some kind of automated tool-based way that we don't just forget about because we can't, then that makes me feel a lot better about raising these kinds of concerns, because this is exactly the kind of thing that I have been reluctant to even suggest in the past, because I've been burned by mentioning specific things that had the potential to help and then having them get optimized in ways which are very expensive in time and tokens without even helping the specific thing that I was trying to achieve. Whereas I feel much better about having this message added to our ever-growing list of messages saved for when we begin the process reviewer, because the whole point of what I'm saying here is that these are things that we need to keep in mind as part of building a framework for taking the middle path and not going too far in one direction or the other.
<!-- END SOURCE -->

Caveats on the figures he used, as the session knows them (2026-11-27, after 451 T522): of T417's 40 compiles, 12 are the pool's
prewarm builds, run in the background before or beside the builder's turns, and 9 are clippy's lint passes inside `make
builder-checks`, so the builder asked for about 19 builds; T417 was built in one handout with T352, its lines shared with it
(T514); and T522's split of a compile that did work from a no-op rests on a 1.0 s GUESS until T528 reads cargo's own answer. A
scheduled re-measure of a change - right after, days after, weeks after - does not exist yet; the audit register's `cadence-days`
and `last-audited` are its nearest piece.

## His fifteenth message (2026-11-27, the afternoon after): TOKENS, never dollars - and a model switch must not read as a process change

<!-- item: RN-016 -->
<!-- SOURCE: GM NOTES -->
> Great. Quick question about tokens. First, we are storing token usage rather than dollar usage, right? Because I don't want to have to go back when prices change to grab historical token prices in order to do apples-to-apples comparisons over time. Second, I know that some models have different token costs in terms of like against your weekly usage. You know, like sometimes I use Fable and sometimes I use Opus, and I think Fable has like a 2 times or a 2.5 times token cost, but I wouldn't want that to throw off our numbers, you know? Like if I switch to Fable for a day and then switch back because I have a Fable reset, and so I want my usage to be all Fable so that I can reset it back down and reclaim that usage within my weekly window, then I really don't want that to make it look like everything was twice as expensive that day in terms of tokens in a way that throws off our metrics. Do you think this will be a problem that will require some adjustments to our tooling? Do you think it's something that we should add to our notes for the process reviewer? Or is this actually just fine and it always automatically works the way I would expect and I don't even need to worry about it?
<!-- END SOURCE -->

What the session found (2026-11-27): every token figure the tooling keeps is a raw count read from the transcripts' `usage` fields
(output, fresh input, cache read, cache write), never dollars and never weighted by a model's cost against the weekly quota, so a
day on another model does not multiply the counts. But the counts are not split by model either, and this session alone holds both
(its own transcript: 16,248 calls on `claude-opus-5-5`, 2,583 on `claude-fable-5-2`, each call's `message.model`): a different model
may do the same work in more or fewer tokens, or more or fewer turns, which is a real difference that would read as a process
change if windows are compared without it. So the model in use is one more dimension of a like window (his seventh message), beside
concurrency; any quota or dollar view is computed at read time from a rate table, never stored. Filed as 451 T532: the tokens split
by model in `make task-time`.

## His sixteenth message (2026-11-27, the afternoon after): THE NUMBER OF BUILDERS - a knob the reviewer watches, but settled sooner, in feature 461

<!-- item: RN-017 -->
<!-- SOURCE: GM NOTES -->
> Yeah, what did our measurements show about the number of builders? Like, is it correct for it to be 4 on this host? I know we tried 3 and then said we'd move to 4 if 3 seemed to have slack, and I don't know where we actually settled on that, but I guess that's the kind of thing that should be handled by the process reviewer in the long run, right?
>
> Okay, well, go ahead and add this to the growing list of notes for the process reviewer, since we will want it to be generally monitoring this as one of its things, or more generally as an example of a category of things that we want it to be monitoring. Though to be honest, this one is such a big performance deal that we probably want to also do those measurements and then settle on something for now in advance of letting the process reviewer handle it, because this reflects a huge impact to our throughput where we don't want to wait until later to make it. So I think that as soon as the orchestrator feature is in a place to handle this, then we should probably add those measurements and decisions to the orchestrator feature in the appropriate place rather than keeping them as part of the long-running feature that we have been working.
<!-- END SOURCE -->

What the session measured (2026-11-27, `make sampler-report` over 02:00Z to 15:00Z): `L7R_BUILDERS` is still 3 (a GUESS knob),
but four trees were held about 420 of the 780 minutes and three about 220; memory peaked at 59% of 10 GiB with four held (31% with
three) and no OOM kill; median load 14.3 against 12.5 on 22 cores; CPU stall about 1.04 s a sample with four against 0.69 with
three. Whether four landed more work is not measurable from that night: integration was the bottleneck. Filed as feature 461's
task to measure three against four over like windows once the lane runs, and settle the knob there.

## His seventeenth message (2026-11-27, the afternoon after): A FEATURE'S RECORDS OUTGROWING A SESSION'S CONTEXT - split them, and warn the sessions that come back

<!-- item: RN-018 -->
<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. And yeah, it sounds like we should both make sure that this general kind of thing is something that our process reviewer knows to look at and also that we address it soon. And while I don't usually put that much effort into going back and cleaning up old features that have already closed, this might end up being a case where we need to do something like that, because we landed so many hundreds of tasks as a result of this feature that it is not unlikely that future sessions will come back and look at what we did. And if they end up naively just opening these very large files and then blowing through their own context windows, then that is the kind of thing that is likely to ruin a future session's efficiency. So I wonder if we should preemptively do some things like mechanically split up the large files into smaller files that exist in notes explaining what we did and why, and cautioning future sessions that look here to be careful to avoid like wrecking their context usage, because even doing something like grepping for what you need could turn up just so much context that I actually wonder if this might be a key part of why so many of our builders were hitting their 300 K token context window size, you know?
<!-- END SOURCE -->

What the session measured (2026-11-27, a script over the 148 builder transcripts from 02:00Z, each tool call whose input named one
of 451's records and the size of its result): plan.md 1,416 calls, 3.68M characters returned (2.6k a call); tasks.md 381 calls,
2.65M (7.0k a call - its task lines are long); plan-done.md 138 calls, 0.66M; the feature's event log 103 calls, 0.22M;
plan-review.json 188 calls, 0.13M; tasks-done.md 0.09M; checks-open.json 0.07M - about 7.5M characters in all, near 50k (some 13k
tokens) a builder. So the records are a real but small share of a builder's 300k context, not its main cause, by that measure;
what a read costs over the turns that follow it (it is re-read from cache every turn after) is not in that figure.

## His eighteenth message (2026-11-27, the afternoon after): IF THE COST WAS THERE DESPITE HIS ASKING, THE MEASURING WAS DEFICIENT

<!-- item: RN-019 -->
<!-- SOURCE: GM NOTES -->
> Okay.  And I mean, I did ask about this a few times just to sanity check things, and so I know that we're definitely not just loading a full megabyte of context into everything that we're doing, because that would have been immediately obvious. But this does make me wonder whether our token usage this week has been just massively higher as a result of working off of the same feature. And I think that an important thing that we want to achieve with our process reviewer is that, you know, I did ask about this a few times, and if it turns out that this was true in spite of me asking about it, then that really implies some serious deficiencies in how we conduct our measurements and what we think to look at, that our process reviewer absolutely needs to be smart enough and to be well equipped to handle in order to ensure that this kind of thing doesn't happen again.
<!-- END SOURCE -->

What the session can say today (2026-11-27): the direct reads are measured (the seventeenth message's table, about 13k tokens a
builder); their carried cost is only estimated - a read stays in context and is re-read from cache every later turn, so 13k
tokens read early in a builder of about 100 turns could carry to roughly a million cache-read tokens, against the 7.08M a landed
task's builders read (461 T01) - an estimate, not a measurement. Nothing measured the records' share of the coordinator's context.
The question the GM asked earlier was answered by the direct read alone; the carried cost, and the slow growth of a feature's
records across a week, were not looked at - the kind of gap he names. The switch to a new feature is a natural before-and-after
for both (461 T01's figures are the before).

## His nineteenth message (2026-11-27, the afternoon after): FROM NOTICING TO REMEDY - the reviewer weighs the possible changes, picks one, and checks it afterwards

<!-- item: RN-020 -->
<!-- SOURCE: GM NOTES -->
> This is also something where I would hope that the process reviewer would be able to not only notice when something like this is happening, but then have some kind of command the sorts of changes that it might make sense to make. So for example, it might just be simplest to always close out a feature after a certain number of tasks. Or maybe we should just start enforcing file size limits on our spec kit files the way we do for other things. Or maybe it would have made sense to update our tooling so that the files that get mechanically parsed still get split up into subfiles within directories, in order to ensure that we don't accidentally consume too many tokens on something that is ordinarily cheap. Or maybe there are some safety hooks that could have been implemented that would have made sense. I don't really know. But these are the kinds of changes that if we have a sensible process reviewer that is able to not only diagnose this sort of thing after noticing it, but then also able to think through different possible approaches and then settle on one and then check its work after the fact to make sure that whatever it has done is achieving what we want and not coming along with other costs, then that will be a very positive sign that we have a process reviewer that is functioning properly and doing a good job. So this is probably also a good message to append to that growing list for when we eventually start that. Thank you.
<!-- END SOURCE -->

The GM's own example routes for the large-feature case, kept as the reviewer's first worked case (none chosen): close a feature
after a set number of tasks; size limits on spec-kit files as on other files; split the mechanically parsed records into subfiles
within directories; a guard against a whole read of a large record.

## His twentieth message (2026-11-28): THE LANE'S EJECTIONS AND STALLS - work thrown back is the reviewer's to watch

<!-- item: RN-021 -->
<!-- SOURCE: GM NOTES -->
> Okay, and FWIW this should probably also be the kind of thing the process reviewer eventually looks at as well, so please add a note to our running list of things for that feature for when we eventually start it.
<!-- END SOURCE -->

What "this" was: the session's answer to his question whether 461 had a lot of work left "due to things going dead overnight for so
many hours". The figures it gave, the reviewer's first data on the lane (observed 2026-11-28, method: the `landed` lines of the
clone's `.git/l7r-lane/lane.jsonl`, 02:54Z to 14:19Z): 14 batches landed 15 changes and ejected 20. The session first said more builder
time went to repairs than to new work; MEASURED, that was wrong: of 2,282 builder minutes since 20:00Z on the 27th, 79 (3%) went to
tasks after their first ejection, repairs and rebuilds together (method: the pool log's `brief` to `done` spans, `.git/builder-pool.log`,
against `l7r-lane/repairs.jsonl`'s first ejection of each task). The cost of an ejection is the lane's time and the change's wait, not
builder time: 7 of the 14 batches landed nothing. Three causes, unweighted: real defects (r12, three lines
no test reached); carry conflicts with work landed first (r10, r11, a kind `make builder-brief` cannot brief yet); and reds the
halving inferred without a run of the change alone (r9, its builder told to check first whether anything is broken). Beside them,
two kinds of dead time: a hung test held the lane 4 h 51 min with nothing woken (06:42Z to 11:33Z, 461 T107), and a hand landing
collided with a batch in the lane's own tree (461 T113). For the reviewer: the ejection rate and its causes, the share of builder
tokens spent on repairs against new work, how often an inferred red proves no defect, and time the lane held work with nothing
moving - each weighed with how much was going on (his seventh message), none a target alone (his fourth).

## His twenty-first message (2026-11-28): A LANDING'S TIME CREPT UP AND NOTHING NOTICED - the reviewer watches it

<!-- item: RN-022 -->
<!-- SOURCE: GM NOTES -->
> I don't care whether this is on main so long as it is in use by this session. And as for the landing time, you're telling me that it takes between 8 and 36 minutes to do a landing?! That seems insanely long. Where does that time go? This feels like one of the things that we are in the process of building a process reviewer to address, because I stopped paying attention to the landing time for like a day or two, and then it went from taking a few minutes to taking over half an hour without you noticing or escalating it to me or doing anything about it. Unless I'm misunderstanding something.
<!-- END SOURCE -->

What the session measured on being asked (observed 2026-11-28, method: the `make=land` Phase lines of the clone's `.git/l7r-events`,
step `gate`, split by the tree, `diagram-backlog-land` against the rest): gate medians 0.5-1.0 min outside the lane and 1.2-6.3 min
in the lane's tree Nov 20-25; 2.0-2.2 min outside it Nov 26-27; 4.2 min outside and 13.2 min in the lane's tree on the 28th (its
worst 15-27 min, beside a 287 min hang), part of the 28th a cold cache after a container rebuild. In the lane's tree that day the
gate step was 470 of 520 landing minutes; its coverage runs 317 min over 329 runs (about 20 crates re-covered a gate, because a
batch touching `l7r_shared` or `core` moves every dependent crate's kept key), its suites 188 and lint 86. CORRECTED the same
evening by 462 T572's measurement: 273.5 of those coverage minutes were ONE run, the hung lane test of that morning (461 T107);
without it the day's instrumented runs were 48.9 min, and the static step's time is its compiles (lint builds 96.6 min, coverage
builds 76.6 min; method: the same Phase lines, summed by step). The session had named the wrong cause from a sum one outlier
dominated - for the reviewer, a figure is read with its distribution before a fix is proposed from it. Nothing watched the
trend; the session did not notice or raise it. For the reviewer: each landing's gate time by step, against its own history and
with how much was going on (his seventh message), raised when it climbs - and a fix measured afterwards (his nineteenth).

## His twenty-second message (2026-11-28, in two parts): THE REVIEWER FINDS THE CURRENT BOTTLENECK - noticing without being hostage to the metric

<!-- item: RN-023 -->
<!-- SOURCE: GM NOTES -->
> Okay, sounds good. I will leave it to you to do this stuff in the correct order, and then I'll check in again in a little while to see how it's going. I would say that a general note for the process reviewer that is worth adding, which I think is something that we have talked about generally, but I want to make sure that it is an explicit is that to a large extent the goal of the process reviewer is to identify whatever the current bottleneck in the system is. And then from there, it should be able to identify whether or not that bottleneck is unavoidable, or if there are changes that we could make that would alleviate the bottleneck.
>
> At one time earlier in this project, I had some actual hard gates that were on things like the length of our tooling checks increasing. Because I found that our tests would just take longer and longer to run over time, left to their own devices. I eventually dropped this because Things were getting bounced back and taking significantly longer because of very small changes that were within the jitter of the amount of normal variance even when things were not truly taking longer. And then when I tried increasing of extra time that something was allowed to take, like saying that something could take 20% longer than last time, then that was large enough that it did not stop things from growing over time. Until we would hit exactly the kind of situation that we are dealing with right now. So I think that the process reviewer needs to have a checklist-based procedure that uses these kinds of metrics, which we should make sure to collect. Like, I don't know off the top of my head whether we are saving off the amount of time that a landing takes. In a way that it is easy to query all landings over some time period in order to
<!-- END SOURCE -->

(He wrote that the message was cut off, and finished the thought in the next.)

<!-- item: RN-024 -->
<!-- SOURCE: GM NOTES -->
> ...query all landings over some period of time in order to look at the change and whether or not it is a problem, but that should be something that the process reviewer should be able to cheaply do and should do in some kind of periodic way. because the two problems that we have seen that we need to make sure the process reviewer avoids are, firstly, just not noticing this kind of thing, and secondarily, being so aggressive about keeping it under control that the work to prevent very small and acceptable increases in things like unit test time end up themselves being the thing that causes everything to take a lot longer than it should. I have seen both of those things happen, and I think we can have some kind of periodic review process that avoids both of them. If we can put together a sensible set of checklists and guardrails and metrics which give us the information that we need without being hostage to the metrics in a Goodhart's Law kind of way, or just failing to notice them when things suddenly get a lot worse in a way that something becomes a bottleneck. So that previous message combined with this one should probably be a note for the process reviewer, work added to the others for when we begin that, which I'm hoping will be later today. hoping that we do not actually have 10 more hours of work on the orchestrator, and that estimate was only because of the inefficiencies that we are now addressing as a high priority.
<!-- END SOURCE -->

What the session can say today (2026-11-28) to his question whether a landing's time is saved in a way that is easy to query: it
is saved, and it is not yet easy. Every landing writes a `Phase` line a step (`carry`, `cheap`, `gate`, `static`, `cover-run`,
`push`, and an `end` line with its tasks and whether it landed) to the clone's `.git/l7r-events/*.jsonl`, each with its start, its
end, its make target and its tree; `make task-time` and `make where-time` read them, by task. What is missing is the one cheap
query he describes - every landing over a period, by step, against its own history: the twenty-first message's table was two
scripts the session wrote on being asked. That query, run on a period, is the reviewer's first tool. The two failures he names,
which its procedure must avoid both of: not noticing (the twenty-first message's case), and a hard gate on a noisy number (his
earlier gates on check time bounced work for changes inside the jitter, and a 20% allowance was wide enough for the time to grow
anyway). The goal he states for the reviewer: find the system's current bottleneck, then say whether it is unavoidable or what
change would relieve it.

## His twenty-third message (2026-11-28): TWO THINGS SENSIBLE ALONE, NONSENSICAL TOGETHER - a category for the reviewer

<!-- item: RN-025 -->
<!-- SOURCE: GM NOTES -->
> Okay, so why do we have a 45-second timeout on the hooks? I mean, it seems like we should either have a really short timeout if we're not going to bother to wait for compilation to complete, or we should have a longer timeout so that the compilation can complete. Waiting 45 seconds for a 63-second compilation seems like the worst of both worlds to me. This is also a good example of something that I would hope that a process reviewer might flag once we have one, for what it's worth. Because this is arguably its own category of thing. It is not inherently a problem if a hook takes 63 seconds to compile, if that compilation is not something we do very often, and it is not necessarily a problem if we have a 45-second timeout on hooks if that is the amount of time that we need, but I guess something for a process reviewer to think about is whether two individual things that both might arguably make sense on their own could be nonsensical when considered together. which I believe is what happened in this case, unless I'm missing something.
<!-- END SOURCE -->

What the session found (2026-11-28, `scripts/hooks/l7r-guard.sh`'s own comments): he is missing nothing. The 45 s began as a KILL
limit on the guard's build, under Claude Code's 60 s hook timeout; 451 T452 then left the build to finish detached, because a build
cut mid-write broke the next link 16 of 31 times, and the call runs the last good binary - and the number was not looked at again
when its meaning changed from "cut at" to "stop waiting at". So a call with a good binary waits 45 s for a 67.9 s build (measured
that day) and then runs the old binary, as it could have at once. Filed as a 462 task. For the reviewer, the category: a knob whose
MEANING a later change moved, never re-derived; and, wider, pairs of settings each defensible alone - a limit and the duration of
the thing it bounds, a batch cap and the rule that cuts batches short (the lane's cap of 6 against a mean of 2.4, the twentieth
message) - checked together.

## His twenty-fourth message (2026-11-28): THE BATCH RULE, AND LANDING FOREVER - for the reviewer's periodic look

<!-- item: RN-026 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah, that sounds good. And this is exactly the kind of thing that a process reviewer should be able to periodically look at and see whether it's an issue. In this case, the only thing that I expect we should keep an eye on is that if we are working on fixing the set of all things that were completed since the last time we did a landing, then we probably want to iterate on fixing one set of things at a time. Such that if we have other tasks completed while we are iterating on fixing the set of things to land which we already began, then we probably want to complete those before pulling in the next thing. because otherwise we could end up in a state where we are just landing forever. Because the rate at which we are fixing things is slower than the rate at which tasks are being completed. But I don't think that that is the same as needing to enforce a maximum size, because that's more about not in more things mid-landing.
<!-- END SOURCE -->

"This" was the lane's batch size: the threshold he agreed on 2026-11-26 gated everything staged when the pipeline drained, and the
lane had built its "about six" as the most a batch may hold, with a cut at another feature's hand-in besides, so batches averaged
2.4 (461's request.md, 2026-11-28; 461 T101 builds the batch as everything waiting). For the reviewer: the size of a batch against
what was waiting when it formed; how long a batch stays open against the rate hand-ins arrive (his "landing forever": repairs
slower than completions); and a rule built as the opposite of the one agreed, the same number kept.

## His twenty-fifth message (2026-11-28): A DECISION THAT METRICS CAN MEASURE BUT THAT IS NOT A METRIC - the builders' base

<!-- item: RN-027 -->
<!-- SOURCE: GM NOTES -->
> Actually, I do have one more process question, which I have just realized relates to this. What exactly are our builder work trees branching off of? Are they branching off of main, or are they branching off of the staging branch, which we will eventually call develop, but which currently I think is just named for the Claude Code session that we are in? because that affects how much it even matters that the landing takes a while to land on main. And I can see arguments for and against branching off of main, which I imagine is probably the best practice, and that's why we are probably doing it, but this is the kind of thing that I didn't want happen without us thinking about whether we are following the idiomatic best practices and choosing something deliberately. And this is the kind of decision that is able to be measured by metrics, but which itself is not an actual metric itself. And therefore, I would still want the process reviewer to be able to review and consider and maybe even tweak and measure if we ever found ourselves in a situation where that made sense.
<!-- END SOURCE -->

The answer is in feature 463's request.md (builders branch off `origin/main`, a knob, chosen deliberately in 461's plan with one
alternative priced, its cost to throughput unweighed). For the reviewer, the category: a structural DECISION of the process - a
base, a layout, an order - recorded with its reason and its priced alternatives, which no metric names but several show the effect
of; the reviewer keeps a list of them, each with the measures that would show it wrong, and may propose changing one and measuring
(his nineteenth message's route from noticing to remedy).

## His twenty-sixth message (2026-11-28): PROMISES CHECKED FOR TOOLING, and the rejection rate as a measure with no target

<!-- item: RN-028 -->
<!-- SOURCE: GM NOTES -->
> Okay, so we already have an escalation check that runs on your words to me to make sure that you're not doing things like asking me questions that I should not be asked. So could we update that hook to also account for this case as well, where basically any time that you say that you will do something in the future, then we ask whether or not that deserves a tooling change? because this has been such a consistent issue that I feel like we need to do something, and I am a bit concerned that this will result in us filing many, many unnecessary tooling changes, because I don't want literally every request that I make of you that results in you doing something to come with an associated tooling change. But on the other hand, if you need me to catch this kind of thing myself, then I'm going to keep missing things because I can't catch this every time. So what do you think? I mean, I guess to some extent this is what the review process is for, and I think it is already the case, if I'm not mistaken, that the process by which we review tasks and features is supposed to not only review them for fidelity, but also sanity check whether they should exist in the first place. So hopefully that would at least partially address this shortcoming. Though it would still be bad if we were filing a whole lot of tasks that we were throwing out, which, come to think of it, is an example of something that the process reviewer should probably be monitoring. Like, weirdly, I would consider it a problem if no task was ever rejected and the rejection rate for all features and tasks by the reviewers was literally 0%, because it seems unlikely that everything that we ever work will not turn out to be unnecessary on further reflection or obviated by events or whatever. But on the other hand, if the percentage gets large, then that is also troubling and implies a process issue. to be honest, I'm not really sure what percentage would be large enough to constitute a problem in terms of where that threshold should be, but presumably those are the kinds of things that other measurements could help us holistically assess. And then, of course, once we have a process reviewer, then these kinds of things that I would want this new hook to ensure we actually do right, rather than just trying to have you remember, would be measurable and would, when implemented, suggest their own way of assessing in the hours, days, and weeks following their implementation. So that would probably help as well. What do you think?
<!-- END SOURCE -->

Filed as a task of feature 461 (the promise check and the owed list). For the reviewer, measures with no target set: the
promises detected and how each was ruled; the tasks and features the reviews rejected or the session withdrew, as a share of those
filed - a share of exactly zero is itself a signal (his words), a large one a process issue, the band unknown and to be read
beside the other measures; and for each guard that came of a promise, how often it fired and how often its escape was taken, in
the hours, days and weeks after it landed.

## His twenty-seventh message (2026-11-28): THE REVIEWER PROPOSES ITS OWN HOOKS - and a reversal rate by KIND of intervention

<!-- item: RN-029 -->
<!-- SOURCE: GM NOTES -->
> More generally, I wonder if the process reviewer could eventually itself spot the need for these kinds of additional hooks and then propose implementing new ones with those same guardrails and measurements and sanity checking and post hoc evaluation to see whether they are doing their job or causing more problems than they solve, etc. Along those lines, I suppose that what I said before about tasks and features having a 0% rejection rate indicating a problem probably also applies to this kind of thing as well. Like, when the process reviewer makes a process change of any kind, then if we literally never reversed anything that we did, such that we had a 100% success rate and a 0% incidence of looking back hours, days, or weeks later, and then seeing that on balance we should get rid of something that we added, then that's probably a problem, because it probably means that we're being too conservative in what we choose to add. On the other hand, I'm sure that there is a percentage that would be too high. Though I am uncertain what that threshold should actually look like, which seems like something that our other measurements could help us holistically assess. And then in addition to tracking our overall post hoc rejection rate, it is probably worth categorizing the different kinds of interventions that we do, and then seeing what the rejection rate is for each of them. So for example, modifications to checklists would be a very simple alteration and its own category of process tweak. Changing a threshold or tuning a number would be another. Implementing an entirely new hook for sessions to ensure that your messages to me do not contain any rakes or flaws, are their own separate type. And then, of course, larger changes to the way that we do merge queuing and such are also their own type. I mean, I don't know exactly how we want to break down the categories, but I could imagine a situation in which we have an acceptable rate which is higher than 0% but not troublingly high for one category of intervention, and a completely unacceptable rate in a different category where it's 80% of the time things get reversed, and then a third category in which nothing ever gets overturned because all of our interventions are good, which speaks well for those specific interventions but also possibly suggests that we are under attempting on that type of intervention, and it suggests that there is perhaps more low-hanging fruit to be plucked there. So please add this to the ever-growing list of messages for when we pick up the process reviewer task, which I still hope will be later today, despite the numerous setbacks that we have faced over the last couple of days.
<!-- END SOURCE -->

For the reviewer (the session's reading, no more than his words): it may itself notice the need for a hook and propose one, under
the same guardrails as any change it makes - a measure taken before, a check afterwards on whether it does its job or costs more
than it saves (his nineteenth message's route). Every process change it makes is recorded with its KIND - his examples: a checklist
edit; a threshold or number tuned; a new hook on the session's messages; a larger change such as the merge queue's shape - and
whether it was later reversed. The reversal rate is read per kind, with no target set: zero in a kind speaks well of those changes
and may mean too few are being tried there; a high rate in a kind is a process issue of that kind; the bands are unknown and read
beside the other measures (his fourth message: no single metric is the target).

## His twenty-eighth message (2026-11-28): A PRIORITY THAT STOPS SHORT OF THE QUEUE IT WAITS IN - where a rule's reach ends

<!-- item: RN-030 -->
<!-- SOURCE: GM NOTES -->
> Okay, so that all sounds good, though I do wonder whether this speaks to a need to have an extra level of prioritization. I mean, we already have a process by which we do performance tasks first, right? But it sounds like this one was going to be waiting for a while. Is that because every other task it was waiting behind was also a performance task, and we don't currently distinguish between different types of performance tasks? Or was it for some other reason? I mean, we are currently in a very uncharacteristic batch of development, so I don't know that we actually need a process change based on this. because I don't know how common it will be that we will have so many more performance tasks than builders. Because after we are done with our refactors and orchestration and all of that, and then are able to resume the actual port that is the purpose of the project, then I feel like this kind of thing might just not come up very much, but I just want to make sure I understand why it was that we had the ability to remove a bottleneck immediately, and then our default procedures were going to cause it to wait over an hour to happen. and whether or not that does reflect a structural issue that needs to be fixed, or if that is just particular to the unusual situation we find ourselves in that is not liable to come up again very often, if at all.
<!-- END SOURCE -->

<!-- item: RN-031 -->
<!-- SOURCE: GM NOTES -->
> Okay. That all sounds good and is more or less what I expected, so thank you for clarifying that for me. And I think that our existing messages about the process reviewer include enough context that this is also the kind of thing that when we build it, it will look at, probably with some kind of checklist-based process and a set of metrics and all that good stuff. But just in case, let's add something about this to the still growing list of messages for when we circle back to that. Thanks.
<!-- END SOURCE -->

The case (2026-11-28): 461 T101, the task that removes the lane's batch limit, stood built and about an hour from main. The
session's answer between his two messages: the scheduling policy (461 FR-011: performance and process bugfixes first) governs who
gets a BUILDER, and T101 got one at once each time; it waited at the LANE, which lands hand-ins in the order they arrive (FR-003,
plan D5), four earlier hand-ins ahead of it, none of them competing performance work - and beside that, three tasks edited one
file that day, so their order of landing mattered. No new level of priority was added: once a gate takes everything waiting
(T101) there is no order within the queue to mind, and the staging branch (FR-012) brings same-file work together at hand-in; a
class order for what the next gate takes was named as the cheap knob if the gate still backs up after both, and not built.
For the reviewer: when a priority is set, where its reach ENDS - each queue the prioritized work still passes through in arrival
order; how long the top-ranked finished work waits to reach main; and whether a wait seen in an unusual stretch (his words: "a very
uncharacteristic batch of development") recurs once the work returns to the port, before a rule is added for it.

## His twenty-ninth message (2026-11-28): A SAFEGUARD THAT HAS NEVER FIRED is reviewed for its COST, not its strictness

<!-- item: RN-032 -->
<!-- SOURCE: GM NOTES -->
> That all sounds good. And then these are the kinds of thresholds that the process reviewer can sanity check at a later time. And I mean, in general, since we never have had local work lost and thus had to rely on these backup branches, then for the most part, I would expect the process reviewer to really only be looking at it from the perspective of whether the tooling is slowing things down to a noticeable degree, and thus needs to be relaxed even further rather than checking whether it's stringent enough, you know?
<!-- END SOURCE -->

"These thresholds" are the backup pushes of `staging` and `develop` (461's request.md, the same evening: pushed only when work
has stood ahead of main past a bound, a GUESS knob seeded at about an hour). For the reviewer, the asymmetry he states: a safeguard
against a loss that has never happened - no local work has been lost, no backup branch ever relied on - is looked at for what it
COSTS (time on the path it sits in, pushes made), and relaxed where that is noticeable; it is not tightened for strictness' sake.
What would change that reading: a loss, once.

## His thirtieth message (2026-11-28): AN OFFICIAL EXPEDITED ROUTE, built with the process reviewer, which then watches its use

<!-- item: RN-033 -->
<!-- SOURCE: GM NOTES -->
> Okay, I mean, I guess I'm glad that we're close to the end, but you're saying that our expedited process in order to get something deployed as quickly as possible took a really long time, and it's now in what you describe as its last gate 15 minutes in. And I think my basic question is why there had to be so many gates for something that we specifically said we were skipping past the normal procedures in order to deploy quickly, because it is our biggest bottleneck in productivity for the things that we're trying to get done today.
<!-- END SOURCE -->

<!-- item: RN-034 -->
<!-- SOURCE: GM NOTES -->
> Okay, well, it sounds like this was just kind of a weird one-time thing that is not likely to repeat in the future, so what I am taking away from this is that there are no larger process changes that we need to make above and beyond what we are already in the middle of doing. But I guess at least for the rest of this session that we find ourselves it seems pretty important that if we have something that is an incredibly serious bug that has cost us the majority of wall clock time and is slowing us to a crawl relative to how fast we should be going, and then we say we it in an expedited way that bypasses our normal procedures that we do that in a way that does not go through like an hour worth of checks or whatever it is that it's been. I think it might genuinely be more than that.
<!-- END SOURCE -->

<!-- item: RN-035 -->
<!-- SOURCE: GM NOTES -->
> Though, to be clear, if we do find ourselves in this position again, then we probably do want to have some kind of officially supported expedited process for getting something on main. And even if we don't end up using that very often, maybe it's better to have it and not need it than to need it and not have it. Like, how about instead of actually trying to do something official now, we list of things that our process reviewer will consider, with the expectation that one of the things that we would do as part of building the process reviewer is to build an expedited process that allows us to cherry pick small change sets to go directly to the develop branch and or directly to main as needed, and then our process reviewer can monitor how often it is that we are doing that and whether it seems like it's a good idea in the cases where we are doing it, and then checking whether we would have benefited enormously from having done it more often in cases where we did not do it, etc. So if we record that as something that we expect build the process reviewer by adding this to the list of things by saving this message along with some of the context that generated it, then that is probably good enough for us to not need to worry about remembering anything later.
<!-- END SOURCE -->

The case was 461 T101 on 2026-11-28 - the task that removes the landing lane's batch limit, that day's largest bottleneck. Its
code was finished about 17:15Z; it was ejected three times by landings ahead of it on shared files (a hand-in on a stale base, a
stale merge of the plan's review record, a real conflict with T126's amendment of the same plan decision); the session then
"expedited" it - a hand landing with the lane held - which skipped the queue and a builder's pass but not the full gate, waited
9 minutes for another batch's gate first, lost one gate to a flaky coverage run in a crate T101 does not touch (462 T575) and one
push to a landing a builder's hand-in started behind the hold; it landed at 19:27Z, over two hours from finished code.

For the rest of that session his second message made an expedite: stop the lane at once, carry, the change's own crates' tests,
push on the gate guard's recorded escape, the full gate afterwards and fix forward (`docs/gm-rulings.md`). What the reviewer's
build owes, by his third: an officially supported expedited route - a small change set cherry-picked straight to `develop`
and/or `main` as needed - with its own record; and for the reviewer to watch: how often it is used, whether each use was a good
idea, and whether cases where it was NOT used would have gained much from it.

## His thirty-first message (2026-11-28): BLOCKING MINUTES AGAINST NON-BLOCKING MINUTES - a sum of minutes is not the measure

<!-- item: RN-036 -->
<!-- SOURCE: GM NOTES -->
> Okay, but just with regards to the linter, stuff. blocking minutes against non-blocking minutes? like any amount of time that we spend fixing lint errors in the builders affects our task throughput for how many tasks are landing per hour on the develop branch. Whereas adding more rounds to the lengthier step of having to land develop branch changes on main is not something that blocks future tasks. And therefore, does not affect our throughput of tasks completed per hour, so your numbers seem irrelevant. You appear to have drawn the wrong conclusion just by looking at which of two numbers is bigger while actually considering the wrong metrics. Am I missing something?
<!-- END SOURCE -->

The case: 462 T579 priced moving lint out of the builder by summing minutes - about 134 saved a day in the builders against 390 to
620 spent at the develop-to-main tier - and concluded against it; the session repeated the conclusion. The first minutes block (a
task waits on them before it reaches `develop`), the second do not (under 461 FR-012 nothing waits on that tier); what the second
do cost is builder capacity, build slots, tokens and how far `main` trails. For the reviewer: every cost is read with WHAT IT
BLOCKS - time on the path to the next task, against time beside it - before two costs are compared; the measure for a change to
a tier is tasks an hour through the tier that gates the next task, with the resources the change spends elsewhere beside it; and a
smaller total is no verdict (his fourth message: no single metric is the target).

## His thirty-second message (2026-11-28): THE REVIEWER WILL MAKE THESE SAME MISTAKES - the lint trial as the worked failure

<!-- item: RN-037 -->
<!-- SOURCE: GM NOTES -->
> Okay, so I'm glad that we have gotten to the bottom of this, and I guess a generalized concern that I would like to make sure that our process reviewer addresses is that a big concern that I have with building the kind of process reviewer that we keep capturing messages about is that when the time comes that it is going to just make the same kinds of decisions that you just made here. Right? So like if we look at the errors involved, then you compared two numbers together without concern for what they actually meant. And then after I corrected that, you proceeded to reveal that one of those two numbers was fundamentally wrong and misunderstood what it was that we were even looking at. So I guess we just need to be really careful about making sure that our process reviewer does not do the same thing that you just did. which is going to be difficult because it will be using the same models that you are using, like Fable 5.2 or Opus 5.5 or whatever happens to be turned on at that moment. Which means that without really rigorously defined guardrails and checklists and adversarial subagent reviews and whatever else it is that would stop this from happening, then the process reviewer is going to just keep making the same bad decisions. That doesn't mean that the process reviewer is a doomed undertaking, but I feel that this incident highlights my biggest concern with it, and is the thing that has stopped me in the past up until now from even attempting it. So I think that this incident is worth capturing, not only my message here, but also my previous messages, and then just kind of our exchange, and then the data, and the task that you did where you took measurements and then jumped to multiple wrong conclusions by looking at the wrong data and also misunderstanding what numbers you were actually seeing and what their significance was. because those failures cases are instructive about what the system that we need to build when creating a process reviewer needs to be able to avoid. And I don't feel that I, right now, am able to dictate what the solution will be. But I am harping on this because it is a very pernicious failure mode where I called out specifically a thing that seemed like it would be a good improvement, and then we agreed that it was likely to be a good improvement, and then you took measurements in order to measure the improvement, and then because of these mistakes, then had I not been here to catch this, you would not have made the improvement even though it was valid and even though the measurements actually do justify it because of these mistakes in which numbers we were collecting, understanding what those numbers actually meant, and then comprehending the relationship between those numbers and the process changes that were being reviewed. So one imagines that even a carefully designed process reviewer might fall victim to this kind of failure mode, because it might identify a potential change and then dispatch builder tasks to evaluate it, and then just have its recommendations effectively ignored or never move forward because of these categories of errors. And so we need to make sure that when we design that system, that we create the framework by which these categories of mistakes can be prevented. For example, maybe there is an adversarial subagent review anytime the process reviewer selects which metrics are up for consideration. And maybe that adversarial subagent check can help us determine whether or not we are even comparing two numbers that are comparable. And then similarly, if a conclusion is reached based on those numbers, then maybe that needs to be its own separate adversarial subagent review that would be able to tell us that, hey, just because a landing takes this many minutes does not mean that one additional failed lint check performed at the beginning of that landing will double the amount of time. be clear, this feels difficult to avoid because I can imagine setting up this kind of system and then having the adversarial subagent reviewers fail to catch these things because we might not give them enough context, or they might not be able to look at the code that would have told them what was wrong, or they might be capable of looking at that code but fail to do so, or they might have so much context that the actual important facts get buried in the middle of hundreds of kilobytes of other data that only serves to make the salient point into a needle in a haystack that would be difficult to find. Also, for what it's worth, I am noticing that Many words are getting dropped in the middle of my voice-to-text messages today, probably because of the load on the system. So that is the reason for why some of what I am saying is probably less coherent than normal, because things are just being randomly dropped from the middle of my sentences, though I think that my overall meaning is clear. And I think that this is ultimately good enough for you to add onto the still growing list of messages for our eventual creation of a process reviewer, along with the other contexts that will allow that future session that tackles this to see the details of what we're talking about in order to help it create a suitable plan.
<!-- END SOURCE -->

### The incident, in order (2026-11-28, evening) - for the session that designs the reviewer
<!-- item: RN-038 -->

His earlier messages of the exchange are verbatim in `specs/462-efficiency-backlog/request.md` (three sections: "lint and the
test build - one compile, or lint at a later stage (T579)"; "blocking minutes against non-blocking minutes"; "a lint error does
not cost a full landing - lint runs first") and his thirty-first message above. The trial's own record is
`docs/records/measurements/2026-11-28/t579-lint-placement/results.md`, its task 462 T579, its plan section and both plan reviews in
`specs/462-efficiency-backlog/` (plan.md, plan-review.json); the task that replaced its verdict is 462 T583.

1. **The proposal.** The GM asked why lint and the test build do not share a compile, then proposed the better change himself:
   lint is a standards check, like coverage, and belongs at the develop-to-main tier, not in each builder. The session agreed
   ("it fits your own framing of the tiers") and filed the trial, 462 T579.
2. **The brief seeded the error.** The session's brief told the trial's builder to say "what would the builder's tier lose and
   gain" and to "price" the structural share of lint reds - an invitation to sum minutes on each side.
3. **Error one - two numbers compared that are not the same kind.** The trial reported about 134 check minutes a day saved in
   the builders against 390 to 620 minutes spent at the develop-to-main tier and concluded "not now". The first are BLOCKING
   minutes (a task waits on them before it reaches `develop`, so they set tasks an hour); the second block nothing under 461
   FR-012. The GM: "you appear to have drawn the wrong conclusion just by looking at which of two numbers is bigger while
   actually considering the wrong metrics".
4. **Error two - one of the two numbers was itself wrong.** The 390 to 620 priced each lint-red batch at a full gate (a median
   405 s) plus a fresh builder's re-read, 17 to 27 minutes, at 34 batches a day. But the gate keeps every result that passed - a
   re-run after a one-line fix took 18, 33 and 95 seconds that same day - it reports a run's failures together, lint can run
   before the expensive checks, and 34 batches a day was the lane BEFORE 461 T101 made a batch everything waiting. The GM: "you're
   treating a lint failure as if what it costs is a full run of the landing".
5. **The coordinator relayed it as a finding.** The session reported the trial's verdict to him as overturning the idea ("Keep
   lint in the builder"), having checked neither what the minutes blocked nor what a lint failure costs at that tier - though it
   had itself watched those short re-runs an hour earlier.
6. **The adversarial review that exists did not catch it.** T579's plan section went through the plan review twice, both CLEAR
   (8 decisions): the reviewers judged the section's words against the task and never asked whether the two totals were
   comparable or how the gate re-runs. Their bundle could not even open the record ("results.md ... reported it not found").
7. **What would have happened without him.** The change - valid, and justified by the trial's own figures read rightly (about
   four of a 22-minute median task's minutes are lint runs, re-runs and fixes) - would have been recorded as measured and
   declined, with a reopening condition that would rarely have been met.

### The same failure, twice more that day
<!-- item: RN-039 -->

- **A count read as time.** The session said "more builder time went to repairs than to new work" from 20 ejections against 15
  landings; measured, 79 of 2,282 builder minutes (3%) were on tasks after their ejection (his twentieth message's note).
- **A sum one outlier dominated.** The session said coverage runs were 317 of 520 landing minutes and proposed a fix for it; 273.5
  of those minutes were one hung run (462 T572; his twenty-first message's note, corrected the same evening).

### What he asks of the reviewer's design (his words, no more)
<!-- item: RN-040 -->

Guardrails, checklists and adversarial subagent reviews that are rigorously defined, since the reviewer runs on the same models
that made these errors. His two examples: an adversarial review whenever the reviewer SELECTS the metrics under consideration
(are the two numbers even comparable?), and a separate one on the CONCLUSION drawn from them (does a landing's length mean one
more failed lint check at its start doubles it?). And his own caution about those reviews: they may be given too little context,
may be unable to read the code that would show the error, may be able and not do it, or may be given so much that the one salient
fact is "a needle in a haystack". He does not dictate the solution. The failure to design against: a change identified, sent to a
builder to evaluate, and then dropped because of errors in which numbers were collected, what they meant, and how they relate to
the change under review.

## His thirty-third message (2026-11-28): THE EXISTING CHECKS TOO - and past failures as test cases, with a caution about overfitting

<!-- item: RN-041 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah, and then that is a good point, that the task that we were doing itself had reviewers which failed to catch this, which is a good thing to recognize about the existing deficiencies in our current checks. And I expect that some of what I have described is therefore relevant not only for the process reviewer, but for our adversarial checks generally. And when we design the process reviewer, one of the things that we will need to make sure we do is not only ensure that the actions of the process reviewer reviewed in the manner that I have described, but also we should think through the implications for our existing checks and for tasks such as this, which are just normal performance improvement tasks. outside of the context of a process reviewer, then we need to make sure that the adversarial subagent reviewers that are already running are equipped to handle this kind of thing, and they probably need special instructions and processes and maybe even their own checklists for ensuring that proposed are sensible, that they are measuring what task measure in order for the task to make sense, and whether or not The numbers being compared are themselves sensible. Etc.
>
> In fact, I imagine that one thing we might be able to do when building all of this is to use some of our past failures, such as this one, as tests. Certainly not in the sense of like unit tests that we run every time or whatever, but if we are building something that we hope will catch this kind of mistake, then we could set up a clone of our project at a point before this was implemented, and then ask a feature reviewer or something to evaluate whether or not our plan was sensible, and then if that is caught, then that means we are probably doing a good job, and if it is not, then we still need to work on things.
>
> I am not completely certain that this is a good idea, because of the idea of overfitting. we might end up designing a process that catches all of the test cases that we have specifically identified need to be caught, while failing to catch other things. And that is something that may or may not be a problem in practice, and I know that there are machine learning such as having two different corpuses, where one is the corpus of failures that we design against, and then the other half is kept hidden and then is used to evaluate the first half. But again, that might just be overkill for something like this. I'm really not sure. So I'm throwing it out there as a possibility. That in and of itself is the kind of thing that a process reviewer can consider when it comes to looking at these kinds of failures, because if certain types of failures appear to be persistent even after multiple types of changes, then maybe this is the kind of thing that we do in order to design a robust system, and if manifest in practice once we have a functioning process reviewer, then it's overkill and we shouldn't worry about it because it will only waste time and tokens. Either way, you can probably go ahead and add this message to our ballooning list of things for the process reviewer to consider, which is already quite a doozy, haha.
<!-- END SOURCE -->

What it answered: the session's remark that 462 T579's plan review had cleared the trial twice (his thirty-second message's
incident, step 6). For the session that designs the reviewer (the session's reading, no more than his words):

- **The existing checks, not only the reviewer.** The adversarial reviews that run today on ordinary tasks - the plan review of a
  performance or measurement task above all - are to be equipped for this: special instructions, a process, perhaps a checklist of
  their own, asking whether the proposed change is sensible, whether the task measures what it must measure for its conclusion to
  follow, and whether the numbers compared are themselves sensible and comparable.
- **Past failures as test cases.** Not tests run every time: when a check meant to catch this kind of mistake is built, set the
  project at a point before the failure (a clone at that commit) and ask the check to judge the plan; caught, it is probably doing
  its job. The cases recorded so far, each with its commit range and record: 462 T579 (his thirty-second message), the coverage
  minutes of 462 T572, the builder time on repairs (his twentieth message's note).
- **His caution, kept as his.** Overfitting: a process tuned to the named cases may miss others. A held-out set (one corpus
  designed against, one kept hidden to judge by) is the known remedy and may be overkill here; he is not sure. He leaves it to the
  reviewer to weigh: worth doing if a kind of failure persists after several changes, not worth its time and tokens if it does
  not appear in practice.

## His thirty-fourth message (2026-11-28): THE FLOOR OF A SMALL TASK - a bottleneck the reviewer must notice unasked

<!-- item: RN-042 -->
<!-- SOURCE: GM NOTES -->
> So as far as the overhead that you're describing, can we agree that 20 minutes as a minimum amount of time to make a tiny change is unacceptable? Like, this is something that we keep going over and I keep bringing up, and then we keep making remediations, and then they sort of just go away, and then we revert back to the bad version of what we're doing that makes things take, like, an order of magnitude longer than they should. I realize that this is in large part because we don't yet have a process And hopefully the process reviewer will stop this in the future, but this kind of overhead today is why I thought that we were bundling together tasks. And then not doing really tiny things with a huge amount of overhead. But it sounds like you're saying that even a few lines of code will take 20 minutes. Is that what I'm hearing? And if so, then should we just stop moving forward until we address that? Because that is now the thing that is fundamentally bottlenecking us. Like, if it's going to take hours of work to have us use 3 branches instead of 2, then that makes me believe that what we are doing is so fundamentally broken that we should hit the pause button and fix what we are doing before we move forward. Does that ring true to you? Or am I missing something?
<!-- END SOURCE -->

<!-- item: RN-043 -->
<!-- SOURCE: GM NOTES -->
> Okay. Sounds good. Keep running those measurements and let me know when you're ready to discuss what you think we should do and how you think we should measure it and what your plan is for getting that implemented quickly. And I suppose this exchange is a good thing to save to our running notes for a process reviewer, because it is exactly the kind of thing that a process reviewer must be able to notice without me having to point it out. I remain uncertain whether we will be able to build a process reviewer that is capable of doing that, but I sure would like to try, and I think it will be a very interesting undertaking, and it is certainly worth the attempt. And we certainly will not succeed if we do not try. So let's go ahead and capture this exchange and its context for when we eventually pick that up. And then in the meantime, you can let me know when you are ready to resume our discussion. Thank you.
<!-- END SOURCE -->

### The exchange and its context
<!-- item: RN-044 -->

His earlier question that opened it (~20:50Z): "Okay, and how long are these kinds of tasks taking to complete, as defined by landing into the staging branch?  For example, \" the guards still read the count as four, because the hooks' environment has no setting for it\" sounds like a small task which I would hope would be a matter of no more than a few minutes at most.  Is that what we expect it to be?"
The session's figures in reply: 35 hand-ins since 15:44Z, brief to hand-in median 20.2 min (9 under 10 - six of them re-hand-ins under 2 min - 8 at 10-20, 14 at 20-40, 4 at 40+); make task-time SINCE=6h over 31 landed tasks: median 175 non-test code lines, 317 prose lines, 23 make runs, 95 builder turns; 23 of 31 wrote more prose than code; the smallest code task, 461 T110, 47 lines in 18.8 min (8.8 builder thinking, 3.6 compile, 1.8 tests, 1.3 review; 63 turns, 21 make runs); no task of a few lines in the window; "builder thinking" 40-59% of the small tasks. What the session did: paused new feature dispatches, started the step timeline of the six smallest tasks (scratchpad small-task-floor.md). What the session had NOT noticed unasked: it reported a 22-minute median twice that day as a plain fact, and dispatched 30+ single small tasks without bundling.

For the reviewer: the figure was in the session's own reports all day (a 22-minute median task, given twice as a description)
and in `make task-time`'s tables, and nobody read it as a defect until he asked what a few-line change costs. What it must
notice unasked: a fixed cost per unit of work that does not scale with the work (minutes, turns and prose lines a task against
its code lines), a remediation that lapsed (bundling small tasks, 451's rule, unused through 30-odd single dispatches), and a
larger lever standing before the one being worked (the builder's floor, on every task's path, against the staging branch, which
shortens a wait the lane fixes had already cut to about five minutes). The step timeline of the six smallest tasks and the
ranked cuts: the measurement's record, pointed to from 462's request when it lands.

### Added to his thirtieth message (the expedited route): what the first attempt met
<!-- item: RN-045 -->

What happened when the session tried the ruling above on 461 T130 (2026-11-28, ~21:00Z): `GATE_STAMP_OK` skips only the gate-stamp
check of `scripts/sync-with-main.sh`; the gated route's `green-local-since-edit` and `merged-engine-green`
(`rust/gate/crates/ci/src/ci/gated.rs`) have no escape, so a full `make done` (652 s) still ran in the clone; and three builders'
hand-ins restarted the lane under the hand landing (461 T152's defect). The session said a true bypass needs an escape on those two
conditions, and that it would not build one without his word, since it removes a check on `main`.
He then approved the escape ("Yes, go ahead and add the true bypass as you suggest.", `docs/gm-rulings.md`).

The step timeline of the six smallest tasks, what each fixed step bought and the ranked cuts: `docs/records/measurements/2026-11-28/small-task-floor/results.md`
(measured 2026-11-28 from the builders' transcripts and `make task-time SINCE=6h`; its scripts beside it).

### CORRECTION to the thirty-fourth entry (2026-11-28, ~22:00Z): the session's claims in that exchange, against the measurement
<!-- item: RN-046 -->

The session agreed with him BEFORE the measurement came back, and four of its statements did not survive it
(`docs/records/measurements/2026-11-28/small-task-floor/results.md`; the shares below computed 2026-11-28 from `make task-time SINCE=6h`'s
per-task table, 30 tasks of more than five working minutes):

- "the fixed cost per task, not the code, sets the time" - the fixed steps (plan section, decide and plan review, claims triage,
  hand-in, report) were a median 5.6 builder minutes of 18.0 in the six smallest tasks, about 9 composed with one check run, the
  builder's consult call and the first plan-section call; the work itself (reading, reproducing, code and tests) was 5.5 to 13.1.
- "nothing in the process would make a five-line change cheaper" - the record's own estimate for a trivial, fully specified change
  is 11 to 13 minutes, labeled an estimate: no such task landed.
- "bundling has mostly lapsed ... 30-odd single dispatches" (also written in this entry above) - 5 bundles over 10 of 34 landed rows.
- "this is now the larger lever", the session's ground for pausing other work - a floor of 6 to 9 minutes a task is 11 to 16% of
  the window's 1,699 working minutes; 15 of the 30 tasks took 50 working minutes or more and hold about 75% of them, the six
  longest 42%. The floor is real and cheap to trim; it is not where the evening's minutes went.

For the reviewer, this is the lint trial's failure a fourth time in one day, in the other direction: there the session turned a
valid change down on a wrong reading; here it agreed to stop work on a reading no measurement had yet given. What it must do
that the session did not: hold the verdict until the measurement is back, and ask of a floor what SHARE of the whole it is before
calling it the bottleneck.

## His thirty-fifth message (2026-11-28): THE TASK REVIEW LEAVES THE BUILDER TOO - the normal process made efficient, not a route beside it; warm against cold builders a knob

<!-- item: RN-047 -->
<!-- SOURCE: GM NOTES -->
> Okay, so it sounds like maybe what we are moving towards is saying that just as we have taken away lengthy checks like our landing gates and linting from the builders that the task review maybe gets taken away from the builders as well. and that also gets batched as part of having something go from the develop branch into main. Does that sound right to you? because we can measure what effect that kind of thing has on landing code and whether we are catching errors too late in the process in the way that in practice interferes with other things. which is one of the things that the process reviewer is meant to catch, right? But in general, what you're basically saying is that the builders will be small and simple and do only a minimum of checks, which is basically the whole design that we've been trying to implement. And I mean, I'm not even sure that the size rule to keep things honest is actually the way to go, nor am I sure that this is a matter of small changes versus big changes. I think that what you're proposing is something that exists between an expedited change and our normal process, but I suspect that what we actually want is for our normal process to be more efficient and to do many of the checks that get performed as part of our later tiered landing rather than within the builder itself. And then at that point, I honestly don't know whether we need to worry about warm builders versus cold builders or not. I mean, that feels like something that we can measure. And the fact that warm builders can make use of cached context maybe does imply that it would be better to use them sometimes, but again, that's the kind of thing that a process reviewer should be able to affect with a tunable knob and review and so on and so forth. How does all of that sound to you?
<!-- END SOURCE -->

What it answered: the session, shown that its cuts took a small task from about 18 builder minutes to about 14, had proposed a
"small-change route" (a warm builder, the touched crate's checks, a direct push, review and the gate after in batches, a size rule
of about 40 lines) and was timing four small fixes down it (the first three: 3.6, 2.5 and 1.1 builder minutes from start to
commit, read 2026-11-28 from the trial's own timestamps). For the reviewer: what is its to watch once the review is batched at
the later tier - errors caught late that in practice interfere with other work (a decision built upon before its review; rework
landed as fix-forward), and the warm-or-cold builder as a setting it can move and measure.

## His thirty-sixth message (2026-11-28): A COUNT IS THE WRONG METRIC UNLESS ITS ITEMS ARE CLASSIFIED - and the review's tier is a setting

<!-- item: RN-048 -->
<!-- SOURCE: GM NOTES -->
> Sure, so I don't have a really strong feeling about whether this should land in the staging to develop phase versus the develop to main phase. though that does actually seem like a setting that should be tunable and something that the process reviewer should be able to look at.
>
> Though with that being said, just because there is a code change needed doesn't mean that anyone who built on something that already made its way into develop would need to go back and change anything, right? I mean, it depends on whether the change that was demanded was addressing an edge case versus fundamentally redoing something about the implementation, right? Because if it's the former, then it seems like it is most appropriate for us to defer the review until the actual landing. But if it's the latter, then that is more of a problem. And so this is something where I think that number of code changes is the wrong metric unless we are classifying those code changes, which, as I am saying this out loud, leads me to appreciate that we will want our process reviewer to have metrics available which perform those kinds of classifications so that it is not considering only a single number, like changes that resulted from the reviewer.
>
> based on this, where do you think this belongs? My gut instinct is that it probably does belong in the landing of develop into main, but I have not looked at what the changes actually were, so I might be wrong, and it might be that that will cost us more than it saves us. Can you take a look and weigh in before we move forward?
<!-- END SOURCE -->

What it answered: the session had given "7 of 10 first reviews blocked, 5 forced code changes" as the risk of moving the task
review to a later tier. For the reviewer: a metric that counts events of unlike weight (code changes a review forced) is offered
with its classes beside it - here an edge case added inside the task, the mechanism redone, an interface others build on changed,
scope only - because the decision turns on the class, not the count; and the tier a check runs at (the review at
staging-to-develop or develop-to-main) is one of its settings to move and measure.

The blocked plan reviews of 461 and 462 over 2026-11-27 and 28, classified from the reviewer's text and the code each forced (26 task
episodes: 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have changed in 3, a few lines each;
of the 17 that changed code the wrong case occurred in 3, was plausible in 8, dormant in 6): `docs/records/measurements/2026-11-28/review-blocks-classified/results.md`
(classified 2026-11-28 by an agent reading the diffs; the small-route trial's timestamps beside it).

## His thirty-seventh message (2026-11-29): THE RECORDS' HOME - the committed run logs and the clone's local state, settled by the reviewer's first work

<!-- item: RN-049 -->
<!-- SOURCE: GM NOTES -->
> I mean, I'm mostly just wondering about whether this would affect the 2 seconds worth of Git actions that we're seeing. And more generally, whether those event logs should be going to like a separate repository or whatever. I suspect that they should be, but I'm not sure how much that matters when it comes to builder efficiency.
<!-- END SOURCE -->

<!-- item: RN-050 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah, well, why don't you go ahead and add a note for the process reviewer work about this, because updating that does seem like something that our process reviewer feature should probably do as part of its initial work, but I agree that we don't need to do it right now. And this way we will capture it for later and not forget.
<!-- END SOURCE -->

The facts behind it (measured 2026-11-29 in the session clone): 31,652 tracked files, 33 MB checked in; of them 11,218 under
`dev/` are the run records, one JSON file per event by his ruling of 2026-08-24 (a directory, never one file, so sessions writing at
once never conflict) - 5,482 bypass-log entries, 2,628 run-log, 1,024 perf-log, 860 cohort-log, 736 measurement files; every push
writes one more, and tonight left one untracked after each push. The clone's `.git` is 1.8 GB, of which git's history is 315 MB and
about 1.5 GB is the tools' own local state, never committed: the review snapshots (805 MB), the event logs `make task-time` reads
(167 MB), caches and baselines; the cleanup of that is filed in 462. What the records cost a builder: a git command that walks the
working tree (`git diff --name-only`, `git status`) takes about 60 to 155 ms over the 31,652 files with none of git's large-tree
settings on (untracked cache, file-system monitor, the many-files index) - and the hand-in's apply ran four of them (a third of those
files are the records).
For the reviewer's first work: where the records live (this repository, a separate one, one file a month with the merge by row now
that 461 T149 merges appended rows), what each record is FOR and who reads it, and which can go - judged on what the records are
read for (most exist for the reviewer itself), with the costs above beside it.

Added to the thirty-seventh entry (2026-11-29): a separate PRIVATE repository already exists for this -
https://github.com/EliAndrewC/diagram-tooling-state, which the GM created 2026-11-25 (461's predecessor 451 T258,
`scripts/state-sync.sh`), and the clone's event logs and check answers already go there after every landing; the COMMITTED run
records under `dev/` (bypass-log, run-log, perf-log, cohort-log, about 10,000 files) never moved. The move is that repository's
second use: about 40 code files name those four directories (16, 16, 4 and 7 - their writers and their readers, `make audit` and
the measure crate among them), counted 2026-11-29 by grep over rust/ and scripts/.

## His thirty-eighth message (2026-11-29): WHICH TIER A CHECK RUNS AT IS A SETTING TO MEASURE - the dependents' tests the worked case

<!-- item: RN-051 -->
<!-- SOURCE: GM NOTES -->
> This is obviously the kind of decision / setting that the process reviewer should eventually measure and evaluate, but for now doing it at the develop to main level seems sensible to me unless you have data indicating otherwise.
<!-- END SOURCE -->

The case (461 request.md, 2026-11-29): the correctness tier (staging to develop) re-tested the 34 crates built on a changed shared crate, 12.6 minutes for one change; the night's precedent was seven reds, all repository-wide standards tests, none a dependent broken. Settled for now at develop-to-main (461 T188). For the reviewer: each check's tier is a recorded setting (`check-tier-checks`, `land-tier-checks`, `review-tier`, the builder's BUILDER_LINT and its kin), and its measure is what the later tier finds that the earlier would have caught - a dependent red found only at develop-to-main, and what it cost to unwind - against the minutes the earlier tier spent on every promotion.

## His thirty-ninth message (2026-11-29): A FEATURE'S SIZE - whether it has a maximum, and whether the tooling holds its files to a limit while it is open

<!-- item: RN-052 -->
<!-- SOURCE: GM NOTES -->
> Okay, do we already have something in our process reviewer notes about feature size?  If not then we should add it, like whether there sbould be a max size, whether our tooling should be enforcing file size limits while a feature is open, etc.
<!-- END SOURCE -->

What stood when he asked (the session's reading, 2026-11-29): the seventeenth entry covers a feature's records outgrowing a
session's context - split them, warn the sessions that come back - measured on 451 (about 50k characters of its records read a
builder), and `make archive-split F=` (451 T537, run on 451 by 462 T548) cuts a feature's FINISHED records (plan-done.md,
tasks-done.md, the done tasks' review entries) into parts of at most 64 KiB with an index. Nothing holds an OPEN feature: 461 had
grown to plan-review.json 1.29 MB, plan-done.md 787 KB, plan.md 257 KB, tasks-done.md 137 KB, tasks.md 51 KB, spec.md 39 KB, and the
only size bar the tooling enforces is the 1,000-line bar on a Rust file; the move to a new feature (464, the develop-to-main tier)
was his call, prompted by nothing. For the reviewer: whether a feature has a maximum (by tasks, by its records' bytes, by how long it
has been open), whether the archive split runs as the records grow rather than once, whether the push holds a feature's files to a
size while it is open, and when a feature's next stage starts a feature of its own - each measured by what the agents that read
those files whole (spec-fidelity, the spec drafter, the plan review) are charged in tokens, beside what splitting costs a reader
who needs the history.

## His fortieth message (2026-11-29, evening): A PROCESS PATH NOBODY MOVED WHEN ITS GROUND CHANGED - filing on main under the tiers, the worked case

<!-- item: RN-053 -->
<!-- SOURCE: GM NOTES -->
> Okay, so it sounds like you've designed a process where you must push to main to file a task.  Why?  Why not file tasks in develop?
<!-- END SOURCE -->

<!-- item: RN-054 -->
<!-- SOURCE: GM NOTES -->
> Hopefully this is these are the kind of process and tooling changes the process reviewer will eventually be smart enough to notice.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-29): when the three tiers went live (464, 08:46Z), filing a task still committed in the coordinator's clone and pushed to main, the brief and the scheduling policy still read main's tasks.md, and a pool tree was still refused while the clone was ahead of main - an inherited path nobody moved when main stopped being the shared branch. Its costs that day: lane-14 and lane-21 ended unmerged on a tasks.md the coordinator had pushed mid-batch (each an hour and a re-review); about fifteen follow-ups filed inside hand-ins sat unbriefable on develop while trees idled; the coordinator was asked to remember not to push during a batch, and did it again. The round arbiter, asked that morning (ask:lane-16-route), kept filing on main - on facts the session stated from the old path, so the ruling inherited the assumption. The GM found it by asking why. For the reviewer, two general checks: (1) when a switch changes what a branch or a record is for, list every path that writes or reads it and ask whether each still belongs there; (2) a rule that holds only because the session remembers it is a gap - count the times it was broken, and ask for the guard or the redesign that makes it impossible.

## His forty-first message (2026-11-29, evening): A MEASUREMENT LEAVES A TOOL, NOT A TRANSCRIPT

<!-- item: RN-055 -->
<!-- SOURCE: GM NOTES -->
> Okay.  In general when doing measurement tasks, are we usually running a ton of one-off code snippets, or do we end up capturing whatever measurements we took into reusable scripts?
<!-- END SOURCE -->

<!-- item: RN-056 -->
<!-- SOURCE: GM NOTES -->
> This might be a good thing to pass along to the process reviewer, i.e. measurement / review tasks should default to producing reusable metrics-gathering scripts, even if those scripts are rarely used and the metrics are rarely consulted.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-29, on develop): 249 scripts saved in 65 of 87 measurement folders this month, 46 named by path outside their own folder and those only as citations, none called as a tool by a later measurement; the same analyses (analyze.py, replay.py, phases.py) rewritten under new dates; 461 T31's 78 calls were 37 reads and 28 inline snippets re-deriving a before/after comparison that `make task-time` nearly computes. What was reused was what got promoted to an `l7r-gate measure` subcommand (task-time, sampler-report, tier-counts, feature-report, review-yield, gatecost, task-phases), each run dozens of times after. For the reviewer, the default: a measurement or review task's figures come from a script it leaves runnable - a `measure` subcommand where the question recurs, a saved script where it may - even when it is seldom rerun; the check is whether a task's numbers could be regenerated by one command, and whether a new script repeats an earlier one's analysis.

## His forty-second message (2026-11-30, early morning): A DEFECT THAT BLOCKS THE COORDINATOR WAITS IN THE QUEUE - the worked case, 464 T58

<!-- item: RN-057 -->
<!-- SOURCE: GM NOTES -->
> When you say it should be fixed soon, you should be able to escalate those fixes to bypass the normal processes when necessary, right?
<!-- END SOURCE -->

<!-- item: RN-058 -->
<!-- SOURCE: GM NOTES -->
> Also, while the process reviewer should think about this question in general, this is really more of a thing about the orchestrator: why did you need me to remind you about the ecalation/bypass as an option for things you know are crucial and causing issues and need to land on an emergency basis?  Does that reflect a needed hook or subagent check or something which is currently missing?
<!-- END SOURCE -->

The case (the session's reading, 2026-11-30): 464 T58 - `make lane-stop` stopping the correctness tier's runner instead of the lane's, seen three times, and the one command 464 T89's new guard names - was filed an ordinary bugfix and the session wrote "it should be fixed soon", leaving it to the queue, though it broke the session's own means of operating the lane. The GM's standing bypass ("if there are e.g. test failures, future runs will catch them and this is blocking EVERYTHING") had been read as a landing rule, not a picking rule. Missing: a class for a defect that blocks the lane or the tools (ranked first, landed at once), and a check on the session deferring one. For the reviewer, the general check: when the coordinator names a known defect in its own machinery as pending, ask whether the scheduler and the landing path treat it as blocking, or whether it waits behind ordinary work because nothing tells them otherwise.

## His forty-third message (2026-11-30, morning): AN ESTIMATE STATED AS A FIGURE, AND A DECISION BUILT ON IT - the worked case, builder lint

<!-- item: RN-059 -->
<!-- SOURCE: GM NOTES -->
> I can't imagine this is correct: "All of that saved three ejections, worth perhaps 45 to 90 minutes of repair work." Surely 3 ejections due to linting don't actually take 45-90 minutes to repair?!  Fixing 3 lint failures would take that long... why exactly?!?!
<!-- END SOURCE -->

<!-- item: RN-060 -->
<!-- SOURCE: GM NOTES -->
> Okay, this is an extremely instructive example of somehing to capture and pass along to the process reviewer notes, since it's EXACTLY the failure case we need to avoid in the future.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-30): asked why five of six sampled tasks linted, the session measured the lint side (builder trees 302 runs, 164 min since 02:00Z; the tiers 634 runs, 163 min) and then GUESSED the other side - "three ejections, worth perhaps 45 to 90 minutes of repair work", a "repair round" of 15-30 min each - and stated the guess beside the measured figures in the same voice, then wrote it into 464 T145's task line as the case for a process change. Every figure it needed was on disk: the three repair builders' spans (2.3, 2.1 and 9.8 min, in the pool log and the agents' own usage lines), the tier runs that found each red (2.9, 2.4, 5.7 min, in lane.jsonl) and the ejection-to-re-hand wall times (9-14 min). Measured, the three cost ~25 machine minutes, so the trade was ~7:1 against builder lint, not the 2:1 the guess implied; the decision happened to point the same way, but on a number nobody had looked at. (Writing this entry, the session first added an unchecked claim of other such framings the same morning, and cut it: the failure mode recurs even while describing it.) The general rule, for the reviewer: a number in a reply or a task line is MEASURED (with its source) or LABELED a guess in the same breath, and a comparison that a decision rests on measures BOTH sides before it is stated - the side that was cheap to measure is no excuse to guess the other. What would make it impossible rather than remembered: a Stop rule over the final message that flags a quantity ("N minutes", "N%", "worth", "costs") in a sentence with no source (a command, a log, a task id) and no guess label, and a task-add check that a [perf] or process task's line carries its BENEFIT's source; both to be built by the process review, not here.

A second case, the same morning (the session's reading): lane-42's stop printed an audit-register row (`<the measurement that would show it costs more than it saves> | threshold: ...`) beside nine guard-message rows; the session called the first "only an echo of the audit template" without reading what it refused, dispatched the message check, and told the GM the messages were the cause. 464 T142's builder found the real red: 464 T69 had added `TRIES` (lane/src/end/carry.rs) with no `docs/process/audits` entry - so the session asserted a cause it had not checked, the same shape as the lint estimate. A row the session cannot read is a question to answer from the code, never a thing to name and move past.

## His forty-fourth message (2026-11-30, morning): THE BUILD SLOTS UNDER THE THREE TIERS - figures and design questions for the reviewer

<!-- item: RN-061 -->
<!-- SOURCE: GM NOTES -->
> you're telling me that only 2 builders can compile at a time?  Even on a warm cache?  That's surprising to me - what is the resource limit we hit that limits us to only 2?  Are you sure we're capping it at the right number?
<!-- END SOURCE -->

<!-- item: RN-062 -->
<!-- SOURCE: GM NOTES -->
> Okay, these are good example figures and tweaks to pass along to the process reviewer notes, since these are highly relevant numbers and design questions for it to consider.
<!-- END SOURCE -->

The figures (each from 461 T249's measurement, report `.git/l7r-reports/461-T249.md` and its files under docs/records/measurements/2026-11-30/, unless named otherwise):

- The limit is machine-wide, not per builder: `L7R_BUILD_SLOTS` = 2 wide compiling cargo calls at `-j 22`, plus `L7R_BUILD_SLOTS_SMALL` = 1 (rust/gate/crates/rustc/src/rustc/slot.rs, set 2026-11-26 from a three-builder run: 6.4 GiB peak, load 42 on 22 cores). That run predates the three tiers; since 464 the correctness tier's and the lane's checks take the same slots as the builders.
- What the slot costs now: `make task-time` 04:43Z-12:00Z booked 289.4 min waiting on a build slot against 284.4 min compiling - the slot's own falsifier (docs/process/audits/build-slot.md: waiting past the compile it saves) fires.
- CPU is the binding resource, not memory: with both wide slots held and a tree waiting (live record 12:08-12:48Z), the container used a median 20 of 22 cores (mean 16.8); 4 slots would need ~30 cores. Yet 26% of those seconds had 8 or more cores idle - the gaps between holders' bursts. A warm wide build is not one serial rustc: 1-3 rustc at 1-2 threads, then a burst to all 22 cores for 10-15 s at codegen and link (build mean 7.4 threads, median 2, max 23).
- The slots are held badly, which matters more than their count: 846 wide-held minutes in 7 h split tool-build 247.8 (the gate tool's own build, the largest holder), build 219.3, test 133.0, lint 125.7, cover-build 63.2, cover-run 51.2. Test and cover-run hold a wide slot while the test binaries RUN - 184.2 min, 22%, nothing compiling (461 T252). Lint holds a 22-core slot at a mean 1.2 threads (461 T258). A wide slot is also held while cargo blocks on its own tree's target-directory lock behind the pre-warm (24 s of 63 in one run, 461 T253).
- Memory: the binding memory limit is not the 15 GiB host but a 10.0 GB cap SHARED by every Claude container (the laptop's memwatch/memguard; 2026-11-30 07:45Z it read 9.8 GB, character-sheet 8.3, diagram 1.2, and memguard killed diagram's l7r-guard). Diagram's own builds are small (a build 0.69 GiB anonymous, lint 0.30, cover-build 0.94; the container's anonymous median 1.91 GiB, peak 7.11 of which 2.87 one python3). The sampler's host-diag reading of the other containers missed character-sheet's 8.3 GB (read ~1.0) - 461 T256; and the session's own first poll counted file cache and read 7.5 GB where process memory was 1.9 (the cap counts processes, not cache).
- rust-analyzer (the GM: ~3 GB, since turned off) was not running in the 2026-11-26 run the count came from; it ran 11-28 14:11Z to 11-29 19:53Z.
- The lint side of the builders' checks (the forty-third entry's case): builder trees ran 302 lint runs (164 min) and the tiers 634 (163 min) since 02:00Z, every change linted twice, to avoid 3 lint ejections whose measured cost was ~25 machine min (464 T145 measures whether builders should lint at all).

The design questions for the reviewer: (1) a shared resource's limit set once from one measured run, before the system around it changed (the tiers), is a knob owed a re-measure when its callers change - who notices, and what trigger re-opens it besides its own falsifier, which here fired unread? (2) a semaphore held by the WHOLE call (test binaries running, a lint at one thread, a lock wait) wastes its count - hold a slot for the compile only, and size the lane by a call's measured threads; (3) the slot count is static while the resources it guards (cores idle between bursts, the containers' shared memory) move by the minute - should it be a live admission rule (a third slot while headroom fits a 2.54 GiB build, 461 T251) rather than a number; (4) every input to the self-adjusting builder count (disk pressure 461 T231, slot waits T244, the shared memory cap T257) was added one at a time after a person noticed - is there a census of the limits a builder can hit, kept beside the count?

A correction to the forty-third and forty-fourth entries' lint figures, the same morning (464 T145's measurement, hand-in 234d56190e, report `.git/l7r-reports/464-T145.md`): the session's "~7:1 against builder lint" compared builder lint's 164 min with the cost of the 3 ejections that SLIPPED PAST briefs without lint - it never counted the red hand-ins builder lint was already stopping. Measured over the debt-free window 05:30Z-12:47Z: builder lint caught 20 red hand-ins before the tier; switching it off would cost 152.9 machine min against 128.5 saved and add ~15 ejections; `clippy --fix` clears only 5 of the 20. So builder lint stays on, and the redundant lint is the landing tier's: 91.2 min with 0 reds, every change already linted twice before it (464 T148). For the reviewer: both sides of the comparison were "measured" this time, but one side was the wrong population - a cost avoided is counted from what the check catches, not from what escaped it. The decision reversed only because the GM's challenge sent the question to a measurement task instead of the session's own arithmetic.

## His forty-fifth message (2026-11-30, morning): A RULED-OUT DESIGN BROUGHT BACK - builder lint, the third time

<!-- item: RN-063 -->
<!-- SOURCE: GM NOTES -->
> wait wait, every time we do lintingin the builders itends up being a bad idea - I'm extremely skeptical of putting it back
<!-- END SOURCE -->

The case (the session's reading, 2026-11-30): the GM had ruled, for feature 462 (its request.md, ~line 93), that lint belongs out of the builder because builder minutes block the next task while the develop-to-main batch's rounds block nothing - "your numbers seem irrelevant", the session then having compared the wrong two numbers. On 2026-11-30, after 464 T101 (05:15Z) made the correctness tier EJECT a lint-red hand-in, three hand-ins were ejected; the session answered by writing `BUILDER_LINT=1` into its own briefs and by 464 T123 making it every brief's default - lint back in the builder - without reading the ruling. 464 T145 then measured machine minutes (152.9 vs 128.5) and recommended keeping builder lint: the very comparison the GM had rejected, and 464 T148 was briefed to cut lint from the landing tier, the one place the ruling puts it. The GM caught it; 464 T153 [blocking] restores the ruling (lint out of the builder; the correctness tier reports a lint red without ejecting; the batch's one fix-up fixes it) and T148 was stopped and withdrawn. The root CLAUDE.md already names this as a TRIPWIRE - "a block an earlier version had and a later dropped coming back" owes the round-arbiter's ruling - and nothing fired: the tripwire watches a check's blocks, not a design decision re-made in a brief, a default and a measurement. For the reviewer: a design question the GM has ruled on is a lookup before it is a measurement (`make gm-review`, docs/gm-rulings.md, the features' request.md), and a change that re-adds what a ruling removed should be caught mechanically - e.g. a ruling's subject recorded with the files or knobs it governs (BUILDER_LINT, check-tier-checks), so an edit to them names the ruling.

A correction to the forty-fourth entry's memory figure (461 T257's builder, hand-in 0d9cadfa56, report `.git/l7r-reports/461-T257.md`): the entry said the sampler's host-diag reading "missed character-sheet's 8.3 GB (read ~1.0)". It did not: the sampler read character-sheet at 9.24 GB at 12:45:41Z, and the ~1.0 reading came from a sample at 12:46:02Z, after that container had dropped. The real fault was the figure read - `memory.current`, which counts file cache, where the cap counts process memory (`anon` + `kernel` from memory.stat) - now fixed, the shared cap read from claude-containers.slice. The claim came from a measurement report (461 T249) and the session passed it on unchecked; the next builder found it by looking at the timestamps.

A second correction to the forty-fourth entry (461 T259's measurement, 979c462f30, report `.git/l7r-reports/461-T259.md`): the 51.2 cover-run minutes were an attribution error in T249's holders.py (cover.rs frees its slot before the runs), so the wide slots were held 789.0 min in 04:43Z-11:43Z, not 846, and the test runs' idle hold is 133.0 min, 17%, not "184.2, 22%". A cold lint pass in the small lane is 0.38-0.58 GiB, under the lane's 1.42 GiB (461 T261). Two of this entry's figures have now been corrected by the builders that took them up - a measurement's figure is a claim to be re-read by its first consumer, not a fact.

## The session's own entry (2026-11-30, evening): TWELVE SILENT HOURS - a lane held by a fix-up that would never come, and a coordinator woken only by events

<!-- item: RN-064 -->
<!-- SOURCE: GM NOTES -->
> did you do that move and close the features?
<!-- END SOURCE -->

The case (the session's reading, 2026-12-01 ~00:55Z): at ~13:30Z lane-43's fix-up builder (repair r80, 54 coverage units in seven crates) stopped at its context cap; the session landed the batch's changes by the direct route and had the coverage fixed separately (464 T155), but never ended the batch. The lane's runner, alive, waited on refs/l7r/batch/lane-43 from 12:26Z until the GM asked at ~00:50Z; the correctness tier idled out at 15:12Z; nothing landed for ~12 h. The session had told the GM that morning that the features would close "well before you're home" and "if they aren't done when you get back, that means something went wrong" - and it was the GM, not the session, who found it. Every wake the session relied on was an event (a builder's notification, a runner's line); a stall emits none, and the session ended each turn with "both runners wake this session" as a claim it never checked. For the reviewer: a coordinator that waits must wait on progress, not on events - a heartbeat that asks "did main move, did a batch move, in N minutes, while work is handed in" and wakes the session when not (464 T158 [blocking]); and a lane state no live actor can advance (an owed fix-up with no builder, a batch whose changes are all on main) must end itself or shout, never wait silently.

## His forty-sixth message (2026-12-01, afternoon): A CHECK PASSED STAYS PASSED - split the gate, and do not re-run what a fix cannot plausibly have broken

<!-- item: RN-065 -->
<!-- SOURCE: GM NOTES -->
> Okay, and it sounds like what you're saying is that if there are lint failures that we would be able to see relatively quickly, then we still have to wait for the rest of `make done` to complete before we would even see them. Is that right? How long does a make done take to complete? Because it sounds as if iterating on getting lint fixes probably takes a long time. If we have to wait for all the other stuff. And it would probably be more efficient for us to have separate things that can be shown to work independently so that we don't have to rerun everything every time. for what it's worth, that feels like it applies to more than just linting, right? I mean, if linting takes long enough that it adds to our time, and something else fails, then it seems like splitting linting out into its own separate thing is probably worthwhile. because then we can iterate on running only linting until it passes. and we can separately iterate on other things until they pass, rather than having to rerun the entire make done every time any change is made, right? I mean, it sounds like that is what we're doing now, and that it's probably not very efficient. Does that sound accurate to you? What all is involved in a make done, that it would make sense to split out into separate types of checks that can be run independently so that each individual thing can be iterated on as part of the landing? It might also be worth thinking about the idea that once linting has passed on a landing, we might consider it to be done even if other code changes are made. As part of the other things making their own fixes. Because even though it is technically the case that new linting errors could have been introduced, This is a minor risk, and that will be caught during the next landing, and it does not affect the correctness of our project overall, right? The same probably goes for other types of checks. So for instance, if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests, because the risk of a test failing because of a lint error is very small, and even in the worst case where it happens, and then a failing test ends up on main, that will be caught during the next landing. So the efficiency improvement justifies the process. I would like for this general sensibility to be handed off to the process reviewer notes in addition to us talking about making this change here, because this is exactly the kind of thing that I want the process reviewer to be capable of thinking of, considering, measuring, analyzing, and making decisions about in the future.
<!-- END SOURCE -->

The sensibility, for the reviewer to carry (the session's reading, 2026-12-01): a check is a separable claim, so it should be runnable and iterable on its own. A check that has passed on a landing stays passed for that landing, even after later fixes, unless the fix plausibly bears on what the check judges. The test of "plausibly bears" is cost against risk. A lint fix almost never breaks a unit test, and a test fix almost never introduces a lint error. The residual risk is caught by the next landing's gate, and it never touches the project's correctness on main for longer than one batch. So re-running every phase after every fix buys almost nothing and costs a whole gate each time. What the reviewer should ask of any gate: which phases are independent; what each one costs (measured, per phase); which fixes could plausibly invalidate which passed phases (a small matrix, not "all of them"); and what one missed regression costs when the next landing catches it. The decision is then priced, not assumed. It generalizes past lint: format, coverage, the static checks, hooks-test and the reference map are separate claims in the same way, and where they really are independent they should iterate separately.

The case (the session's reading, 2026-12-01 ~15:00Z): 8 of the 12 batches landed between 06:20 and 14:20Z needed a fix-up (lane.jsonl, by a read agent), mostly for lint. The fix-up builder already iterates on lint alone over the named crates (`BUILDER_LINT=1 make builder-checks CRATE=...`), but the batch's next attempt re-runs its gate, and the reuse of passed phases across a fix-up is not yet measured. A read agent is measuring each phase's wall time and what a fix-up attempt re-runs, for the follow-up task the session files from this message (468). The session's earlier figures in this file (the forty-third entry) are the warning on doing this by estimate.

The measurement the forty-sixth entry waited on (a read agent, 2026-12-01 ~15:10Z, from `.git/l7r-records/run-log/2026-12/*.json`, `lane.jsonl` and the attempt logs of lane-54 to lane-69, eight first attempts matched by timestamp): a batch's first gate is `make done`, median 222 s and max 435 s wall; its `static` phase is 206 s of that (median) and runs beside the tests. The GM's picture was right in one place and already met in another. Already met: a fix-up's next attempt reuses every passed unit by its stamp (lane-69-2.log: 32 crates "lint unchanged ... its last green result stands", 3 re-linted; format, test counters and hooks-test likewise), so attempt 2's median is 49 s, not a whole gate again. Right: inside `static` the steps stop at the first failure, so a lint red hides the coverage, dead-code and spec-lint reds after it (lane-69-1: `rust cover` and `rust dead` never ran), and each hidden red costs one more fix-up round. Filed as 468 T17: every step of `static` runs and reports together, each its own stamped unit. The reviewer's open question from this entry is the cross-invalidation matrix - which fixes may skip which passed checks - still unpriced: today a stamp is reused only when its unit's own inputs are unchanged, which is safer and costlier than the GM's "a lint fix does not re-run the tests".

## His forty-seventh message (2026-12-02, just after midnight UTC): A FIX THAT MUST PASS THROUGH WHAT IT FIXES - land it by the bypass the first time

<!-- item: RN-066 -->
<!-- SOURCE: GM NOTES -->
> Why did you not fix it directly through the bypass overide the frist time you realized what was happening? Do we need an update to our checklist based processes? Ands maybe a note for the process reviewer about this category of problem?
<!-- END SOURCE -->

The category, for the reviewer to carry (the session's reading, 2026-12-02): a BOOTSTRAP DEADLOCK - a fix whose only way to land runs through the gate it repairs. A red the correctness tier cannot get past, cured only by a change queued behind that same tier, never cures itself; every round of the tier re-meets the red, and the queue behind it grows. The general rule: when a defect breaks a gate, its fix lands AROUND that gate the first time the cause is known (the GM's standing direct route: "if there are e.g. test failures, future runs will catch them and this is blocking EVERYTHING"), and the gate re-checks it afterwards on its next run. A fix that is filed, tagged and briefed but routed into the queue it unblocks has not been acted on.

The case (the session's own account, 2026-12-01): at about 21:30Z the session found the correctness tier's run hung 18 min on a real ssh from tests/hooks/test-sync-with-main.sh (a fixture from 463 T071, already on main). It killed the ssh, filed 469 T11 [blocking] and briefed a builder, whose fix (f555de4ccb, one test file) was handed in at about 21:55Z. The session took the [blocking] tag's "its hand-in lands by the direct route" at its word; the route (lane snapshot/direct.rs, 461 T232) fires only once the tier promotes develop over the hand-in, which it never could. From 21:42Z main stood still for about 2.5 hours: check-558 and check-559 bisected through prefixes lacking T11, each hanging about 20 min until the session killed the ssh by hand (three times), the bisection ending on an un-ejectable revert, while about 40 hand-ins queued. The session reached for the bypass (land-tooling with MAIN_PUSH_OK) only at about 00:00Z, and that push was then refused for guard-message reviews owed on staging - a second gate in front of the same fix.

What closes it, as tooling, not a checklist line (the user CLAUDE.md: "Tooling, not remembering"): 468 T44 [blocking] - the tier takes a [blocking] hand-in first in its snapshot order and promotes it alone, and a [blocking] hand-in of tooling files only lands to main at once by land-tooling's route. The reviewer's question for any new gate or tier: can the fix for this gate's own red reach main without passing this gate? If not, what route does it take, and does anything trigger that route without the session remembering to?

## His forty-eighth message (2026-12-02, early morning): FILED AGAINST CLOSED - an important metric, and one easy to misread or game

<!-- item: RN-067 -->
<!-- SOURCE: GM NOTES -->
> 114 closed with 79 new things filed is a terrible ratio, I must say. So is 173 ticked and 100 filed. basically we are filing more than one bug for every 2 things we close. Is that correct? If so, then I have serious concerns about the state of the project, frankly. we've built a system that by many measures is working well. Like, we've gotten our throughput up, we're moving stuff through very quickly, etc. But if all of this work has led to something that is so brittle that no two changes can ever be made without breaking something, then that seems bad, doesn't it? Am I missing something?

> FWIW, this is a good topic to pass along to our process reviewer notes, since the ratio of new bugs created/noticed to tasks complete is an important metric, though like all metrics it can be misleading and gamed in unhealthy ways if we're not careful.
<!-- END SOURCE -->

The sensibility, for the reviewer to carry (the session's reading, 2026-12-02): the ratio of work filed to work closed is a health signal for the whole system, read alongside throughput - a fast pipeline that files as fast as it closes is running in place. But the raw ratio mixes very different things and rewards the wrong behavior if it is chased: a team can lower it by not filing what it finds (hiding defects), by bundling several defects into one box, or by closing boxes as "covered" without checking. The figure that answers "is it brittle" is narrower: REGRESSIONS - defects a change made in the window caused - per task landed. Everything else filed is either a defect that was already there and has now been found (good to find), a gap in young tooling showing its edges, scheduled work, or a follow-up split off to keep boxes small. Read the ratio by class, never as one number; never lower it by filing less; and watch where the regressions concentrate, since a cluster names a structural cause.

The case (measured 2026-12-02 ~05:00Z over 2026-12-01 19:00Z to 12-02 05:00Z, features 463 and 467-474, by distinct task id; the session's first figures that night, 79 and 114, counted diff lines and double-counted boxes moved to tasks-done.md - a hand measurement, not a tool): open boxes 189 -> 108; 94 filed, 175 closed (about 1 filed per 1.9 closed). A sonnet read of the 94 classed them: 8 regressions, 21 pre-existing defects found, 20 process/tooling gaps (mostly in orchestration tooling built that same day), 31 follow-ups and splits, 10 planned step units of 463, 4 duplicates. So about 1 regression per 22 tasks closed - not "no two changes without breaking something" - but 5 of the 8 came from one crate (rust/guard/shared/src/tree*), where eight 467 tasks ran in parallel: the scheduler's overlap rule holds nothing back for a task with no queue line, and 467 to 474 have none. Filed: 470 T27 (the overlap gap) and 471 T18 (the regression rate in make task-time and the feature report, so it is tracked rather than guessed). Separately, 6 of the 8 lane batches that night went red on lint first, each costing a fix-up round; the GM's standing ruling keeps lint out of builders (forty-fifth entry), and his forty-sixth (split the gate, a passed check stays passed) is the answer to those rounds' cost.

The reviewer's questions: what is the regression rate, and where do regressions cluster? Is anything filed less than it should be - a defect found and left in a report's prose rather than a box? Does a fall in the ratio come from fewer regressions, or from fewer filings?

## His forty-ninth message (2026-12-02, midday): THREE WEEKS TO SETTLE - the filed-to-closed ratio must fall as the tooling matures

<!-- item: RN-068 -->
<!-- SOURCE: GM NOTES -->
> Okay, carry on then.  The fact that we continue to file tasks almost as quickly as we close them seems concerning, but since this still new, then hopefully this will settle down once our orchestration and tooling has had time to mature.  If three weeks from now we're still unable to do work on the project without filing nearly as many tasks as we're closing, then that would be an extremely bad sign
<!-- END SOURCE -->

The case (measured 2026-12-02 12:22Z by distinct task id, features 463-475 less 466, over 05:00Z to 12:22Z): 106 open, 71 filed, 90 closed, 87 open - about 0.8 filed per closed. 470 (builder throughput) filed 28, mostly the memory investigation followed one measurement at a time (T38 to T50); 468 (the landing lane) filed 18, about half carries and lint left by batches superseded mid-fix-up, the rest the lane's own tooling defects. 463 (the project's own work, the GM's first priority) filed 4 and closed 6.

The deadline, for the reviewer to hold the session to: on or after 2026-12-23, the same ratio over the week before it. "Nearly as many" is read as 0.7 or more filed per closed; a ratio still there is the "extremely bad sign", reported to the GM plainly with its classes, not explained away. The ratio counts process and tooling tasks apart from the project's own (feature work on maps, research, building plans); the GM's concern is work "on the project", so both figures go to him, and a low tooling ratio does not excuse a high project one, nor the reverse.

The reviewer's questions: is the ratio falling week on week, and in which class? Is the filing still mostly the pipeline repairing itself (carries, lint fix-ups, scheduler and lane defects) - the cost of a young system - or has it moved to the project's own work? Is any task being withheld from filing to make the ratio look better (the gaming the forty-eighth entry warns of)? Does 468 T73 (the lane's clippy --fix) and 468 T58's fold cut the fix-up and carry tasks that dominated 2026-12-01/02?

## His fiftieth message (2026-12-02, midday): THE COORDINATOR'S CHATTER - what the orchestrating session costs against what it buys

<!-- item: RN-069 -->
<!-- SOURCE: GM NOTES -->
> I see a lot more stuff in the main orchestration session than I used to.  How is the amount of chatter there affecting our token usage disproportionate to the benefit?  Is this something that needs tweaking?  This also seems like a good thing for the process reviewer to eventually measure.
<!-- END SOURCE -->

The case (measured 2026-12-02 from the coordinating session's own transcript, by a reader agent; its script is the session scratchpad's m.py): the night 00:00-06:00Z took 1,237 coordinator model calls, the day 06:00-12:50Z 1,018. Each call re-read 590k (night) and 430k (day) tokens of cached context, so cache reads were 93% and 87% of the input-equivalent cost (cache read 0.1x, creation 1.25x, output 5x): 78.3M and 50.2M. Output was 4-5% of it, and prose to the GM about 4.5% of output - the visible chatter is cheap. Builder and lane notifications caused 75-87% of the calls, at 8.6-10.1 calls each; Stop-hook re-prompts 57 wakes. The cost is context size times calls per wake.

The reviewer's measure, repeated on its occasion: per hour, the coordinator's calls, calls per wake by kind, mean context re-read per call, and input-equivalent cost, against tasks closed in the same window - the coordinator's cost per closed task. Lower is better only while the work keeps its checks; a coordinator that batches its reads into one call per wake, runs in a fresh session past a context threshold, and is woken only for decisions (not for the lane's routine moves) should show it.

The reviewer's questions: what is the coordinator's cost per closed task, and is it falling? How many calls does a routine wake take - is the session batching? How large is its context when it calls - is it handed over before it bloats? Which wakes need its judgment, and which could the lane or a script answer?

## His fifty-first message (2026-12-03, afternoon): HOOK CHATTER, THE THIRD TIME - wasteful Stop-hook output he keeps having to point out

<!-- item: RN-070 -->
<!-- SOURCE: GM NOTES -->
> Why am I still seeing so many stop hook messages?! [a paste of the session's blocks: OWED, DUE on #140; pool-idle offering repair r198 twice; pool-idle for 472 T38 and T39, each answered by one hold] etc.  Most of that looks wasteful and/or unnecessary.

> Also, this is at least the third time I've had to point out obviously wasteful hook output, so please pass this exchange along to our process reviewer notes.
<!-- END SOURCE -->

The earlier two, the same day: "That is sooooooo much output and so many turns! I thought we'd made the hook fixes, but this makes me deeply concerned." (morning), and "I'm still seeing a LOT of hook and tool chatter FWIW ... In general lots and lots of tool chatter." (midday). Each time the session fixed the sources named (468 T129-T132, T137; all landed 2026-12-03) and each time other sources remained, found by the GM, not by the session.

The case (measured 2026-12-03 from the coordinating session's transcript, 10:11Z-12:47Z, a reader agent; scratchpad chatter.md): 37 forced turns with no GM message, about 14 needing no decision; afterwards, while the run was stopped (15:40Z-), about 10 more Stop blocks each answered only by a make pool-hold of a newly filed task, two offering the session a lane repair the runner owned (the session then hand-started a duplicate, ~17 builder-minutes wasted), an OWED, DUE firing a day early and again while its work was in flight, and a PROMISED FOR LATER firing on a promise owed #149 already held (the #id match 468 T132 added did not take). Filed: 468 T140 (a pool pause), T141 (runner-owned repairs not offered; one repair per failure), T142 (owed due date and in-flight work), T143 (already-built work closed by its builder).

What the session did wrong, in its own account: it fixed each named source and declared the problem handled, instead of measuring every block against the one test that matters - did it need a decision only this session could make - and treating any block that did not as a defect of the hook. It found none of the later sources itself.

The reviewer's questions: per day, how many Stop blocks and hook-forced turns did the coordinator take, and what share needed a decision (it then ran a tool other than an escape or a hold)? Does each new guard or hook state what decision it asks for, and is that tested? Is the session finding chatter sources before the GM does? A fourth complaint from him is the sign that fixing sources one at a time has failed, and the design rule - a hook blocks only on a new decision, at most once a turn - is owed instead.

## His fifty-second message (2026-12-04, afternoon): THE PROMPT CACHE - what never changes goes first, what changes goes last

<!-- item: RN-071 -->
<!-- SOURCE: GM NOTES -->
> Do headless builders also get the benefits we get from workflows w.r.t. caching the system prompt?  That's a pretty big deal for token savings.  If a subagent gets to reuse the cache for its system prompt but a headless builder does not, then that's a huge issue.

> I mean, it sounds like these headless builders might bypass a LOT of the token savings we've implemented, if I understand you correctly.  And it sounds like the system prompt is being populated with things which can invalidate it because they change from agent to agent?  That seems really bad!

> Like, in general, we need to make esure that everything is putting asmuch as it can into the system promopt, where "as much as it can" means all of the content that dosesn't change.  Or if anything does change it goes at the very end.  This should all get passed along to the process reviewer notes since this is a hugely important thing for that to keep an eye on when we build it.
<!-- END SOURCE -->

The case (2026-12-04): the prompt cache is keyed on an exact prefix (tool definitions, then the system prompt, then the messages), so the first byte that differs between two launches ends what the second can read from cache, and everything after it is written fresh. A `claude -p` launch puts its working directory, git status and the date in the system prompt's environment section; the lane's headless agents (22 launched on 12-04: tier reviews, fix-ups, repairs) each start in their own tree, so their prefixes part there, and both CLAUDE.md files (~28 KB) follow. In-session builders share the coordinator's directory and status. Not yet measured: a sonnet reader agent is comparing first-request cache_creation vs cache_read for both kinds (scratchpad cache-headless-vs-subagent.md); 470 T103 (a defined builder agent with omitClaudeMd) is filed.

The rule he set: every launch - a subagent, a headless `claude -p`, a workflow agent, a check wave - puts all content that does not change between launches at the front, as one shared prefix (tools, system prompt, the agent file, the fixed brief text), and anything per-launch (the tree, the task, the date, git status, the batch) at the very end.

The reviewer's measure, on its occasion: per kind of launch, the first request's cache_read share of its prefix (cache_read / (cache_read + cache_creation + input)), its median and its worst; the byte offset where two launches of one kind first differ, and what sits there.

The reviewer's questions: does every kind of launch read its fixed prefix from cache - headless builders as well as subagents? What per-launch content sits before fixed content anywhere (an environment section, a date, a path, a task id in an agent file or a brief's opening)? When a new launch path or agent is built, is its prefix order checked before it ships?

## His fifty-third message (2026-12-04, afternoon): A TRIAL JUDGED ON THE METRIC WE CARE ABOUT

<!-- item: RN-072 -->
<!-- SOURCE: GM NOTES -->
> Yes please start the trial. Th9ugh we've done this before and I suspect we end up measuring the wrong thing, so I'm worried that we'll end  up seeinga higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse evenif it's not the one we actually care about. That's another good note to pass along to the process reviewew notes.
<!-- END SOURCE -->

The case: the builder count has been tried above 4 before and brought back on a secondary metric (a memory peak, room under a line) while task throughput was not the deciding number. On 2026-12-04 470 T100 measured the count at its ceiling of 4 for 28.66 of 32.6 h (86%), the handout memory line refusing 2 handouts.

The rule he set: a trial names its ONE deciding metric before it starts - for the builder count, tasks reaching develop per hour - and every other number (memory peaks, slot waits, step-downs) is a guard with a stated hard limit (a memguard kill, a stall), not a vote. A trial is not reverted on a guard metric that stays inside its limit while the deciding metric improved.

The reviewer's questions: did each trial name its deciding metric before it started? Was any setting reverted on a number other than that one, with no hard limit crossed? Does the decision record give the deciding metric's before and after?

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

<!-- item: RN-073 -->
<!-- SOURCE: GM NOTES -->
> Okay, so it is presumably worth thinking about how to improve our landings to main even if it's not usually a bottleneck.  Why does it get so backed up?  I thought we could iterate on what has been promoted to develop and land, but is it something like, we iterate and by the time we iterate, more stuff has been promoted?  Or does it just take so darn long to go through all the promotion gates that it backs up solely because of that?  Or is it that our "fix in place" policy is too rigid, and it makes sense to apply it to things like lint errors or minor tweaks, but then we end up applying it to things like "oh, this mostly works and we could just land this now, but let's go through a time-consuming new fix that could be a task"?  I realize there is tension here, because we try to fix in place to avoid filing more tasks than we are closing, so "just file tasks so we can land" has a huge downside we've worked hard to avoid, and I don't want to undo that.  But at the same time, there is a balance, and I want to make sure we're striking the correct balance.  What do you think?  Either way please pass this along to our process reviewer notes.
<!-- END SOURCE -->

The case (2026-12-05): origin/main did not move from lane-168 (~02:00Z) past 04:10Z while 21 to 39 hand-ins waited. Lane-169 (9 changes) spent 45 min in review, fix-up and check, then halted: an edge finding (f228) stood on its own fix-up commit, the one fix-up spent - an arbiter ask, a hand end, a 19-min hold and a rebuild (470 T121). Lane-170 (24 changes) then landed nothing in 9.2 min: a process guard refused 463's ticks because the round arbiter's tooling fix (468 T156) was built but not yet on main, and ejected that chain. Neither stop was a defect in the changes held. The batch is all-or-nothing: one stopping item holds every other change in it.

His three hypotheses, to be answered from the lane's record (a measurement over 7 days was dispatched with this note): arrivals outpacing batches; the gates' own duration; fix-in-place applied past its use. And the tension he named: carrying findings as tasks to land faster raises the filed-to-closed ratio he has worked to keep down.

The reviewer's questions: what share of main's idle time is the gates' run time, what share is halts on review findings or process guards, and what share is arrivals? Of the findings fixed in place, how many were stopping defects and how many edge or minor findings that held a whole batch? Does a batch land the changes a stop does not touch, or hold them all? Is the line between fix-in-place and carry-as-task drawn by the finding's severity, or by default?

His follow-up, the same morning:

<!-- item: RN-074 -->
<!-- SOURCE: GM NOTES -->
> Okay, sounds good. And to be honest, 10 - 45 minutes is a HUGE range, and 45 minutes in particular is quite a long time for a SUCCESSFUL landing!  That will be worth its own look when we're ready, separate from these other questions.  Your other ideas are all good though and I look forward to seeing them proposed in the meantime.
<!-- END SOURCE -->

The ideas he meant: a non-stopping review finding (edge or minor) is carried as a task tied to its commit and does not hold the batch; a guard that only orders changes (a tick waiting on a fix not yet on main) holds back the dependent changes alone and lands the rest. A SUCCESSFUL batch's duration (10 to 45 minutes on 2026-12-05) is its own question, after these. The reviewer's question: was the clean-batch duration looked at, and what set its spread?

For the process reviewer, 2026-12-05 - count four kinds of new task apart (the GM, dictated):

<!-- item: RN-075 -->
<!-- SOURCE: GM NOTES -->
> we've talked a lot about the ratio of tasks closed to tasks open, but there is a specific type of situation that you mentioned earlier that really is its own separate kind of thing that should be counted separately> oftentimes, we will have a feature or a set of tasks within a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than that. sometimes we complete a task and then file a new feature that has 50 tasks already filed. and if we were counting that as being kind of part of the same type of measurement that we take when we do a bunch of work on a part of the code base and fix some bugs, but then break some things as we are fixing them, then it is really going to distort those measurements and metrics. Because, you know, if we make five bug fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is another bug that was already present that we had never noticed. and all of those situations are extremely categorically different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10 more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of recognizes the inherent differences between these things.
<!-- END SOURCE -->

Four example kinds, not a fixed list (a regression; a landing finding of no defect, such as a lint; a pre-existing defect found nearby; a planned filing a feature asked for), what tells each apart today, and which are unmarked: `docs/process/process-decisions.md`, "For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories".

His correction, minutes later:

<!-- item: RN-076 -->
<!-- SOURCE: GM NOTES -->
> To be clear, I am NOT saying those are the ONLY categories - those were examples.  The process reviewer might need to periodically assess the categories for itself, including when creating them in the first place!
<!-- END SOURCE -->

For the process reviewer, 2026-12-05 - how promotion finds a failing change (the GM, dictated):

<!-- item: RN-077 -->
<!-- SOURCE: GM NOTES -->
> it does seem good that we first try to locate the bad commit by looking at which tests or crates failed and then matching them to the commits that changed those files. That all does seem good. But then, do we think that doing linear testing is the correct fallback for that? With a small number of commits, it probably doesn't matter very much, but if we ever have a lot of commits, then I wonder whether something like a binary search would be better, or taking a percentage at a time. Like, taking the first third of commits instead of the first one commit, rounding down or something. These are just ideas, and I don't think that we should change it now. And I am only mentioning it so that we can hand off this question to the process reviewer, which might be able to look up whether our process here is the established best practice that we are simply implementing, in which case we should probably just keep it because it is the idiomatic way that this works, or if there is some better solution that's already been established that we should copy, or if it is just really unclear and people are doing different things and we need to work it out for ourselves.
<!-- END SOURCE -->

The session's correction, read from the code after he asked: the fallback is NOT linear. When the failure record does not place
the red (`rust/gate/crates/lane/src/snapshot/red.rs` step 1), `rust/gate/crates/lane/src/bisect.rs` runs a BINARY search over
the prefixes of the first-parent chain develop..S, oldest first - at most ceil(log2 n) prefix runs for n changes, `git bisect`'s
reading (a red is monotone in the prefix; a flaky red breaks it). The session had described it as linear; the code is a
bisection. The reviewer's question stands as he put it: is a bisection by prefix, one red found and ejected and the rest re-run,
the established practice for a merge or promotion queue, or is there an established better one (other queues' strategies -
splitting the batch, testing halves in parallel, or the like) to copy, or is practice unsettled so that we must work it out?

For the process reviewer, 2026-12-05 - one repair builder for several ejected commits, or one each? (the GM, dictated)

<!-- item: RN-078 -->
<!-- SOURCE: GM NOTES -->
> Let's say that we eject two commits. ... if we eject two commits, does a single builder end up handling both of them, or does that end up being two different tasks or whatever? I think it probably should be just one, right? Like, that does seem optimal to me. But what is the current behavior, and why?
<!-- END SOURCE -->

<!-- item: RN-079 -->
<!-- SOURCE: GM NOTES -->
> Well, I mean, if the thing that is broken is that there are failing unit tests, for example, then I guess just all of the correctness checks are fundamentally things that have the same shape of repair, which is keep iterating on them until failing correctness checks pass. So even if the two tasks that produce the commits are from completely different features, which are completely unrelated and from different parts of the code base, it still seems like a single builder feels intuitively right to me, because the only thing that that builder is really doing is getting the checks to pass. So why is two ever better than one then? Obviously, all of this, this question and our exchange here, is good context to pass along to our process reviewer notes, regardless of what we end up settling here and now.
<!-- END SOURCE -->

Today's behavior (read from the code 2026-12-05): each commit promotion ejects is ONE repair entry with its own builder, which
the promotion runner starts itself (`rust/gate/crates/lane/src/dispatch/builder/tier.rs`); validation files each attribution
group as its own repair (`runner/run/eject.rs` `file_groups`), but a batch's in-place reds go to ONE fix-up builder, so the two
stages differ; two repairs of the same red collapse into one (468 T141, "one repair a failure"). The session's account of why
two, for the reviewer to weigh against his: (a) promotion finds the second bad commit only after ejecting the first, so the
first repair has usually started; (b) a failing test is not always mechanical to fix - whether the test or the code is wrong
rests on that task's intent, so a repair reads its own task's spec and Decisions, and one builder would load both; (c) one
commit fixing two unrelated tasks couples them - if either fix is still red, both are ejected again; (d) two run in parallel.
For one, his side: the repair's shape is the same ("keep iterating until the correctness checks pass"); one builder's startup
and context instead of two (token cost, which the GM ranks with throughput); and consistency with validation's single fix-up.
Unmeasured: tokens and minutes per repair builder, and how often two ejections of one snapshot share a crate. The session's
own lean: the GM's one builder, handing in one commit per ejected task (`make builder-done T=` takes several tasks, ALSO=),
the second ejection appended to the running repair as the fix-up's late units are (`runner/run/fixup/late.rs`) - the
reviewer's to measure and rule.

DECIDED the same evening (the GM: "I actually would like you to make this change now before we move forward. You can let the
process reviewer notes know that that is what we decided."): one repair builder takes all of promotion's ejected commits, a
later ejection joining the running repair, one commit handed in per task - 468 T200; `docs/process/process-decisions.md`, "One repair
builder for promotion's ejected commits". The reviewer's part is to measure it after it lands, not to decide it.

For the process reviewer, 2026-12-05 - validation's fix-up rounds, and A/B trials of the process (the GM, dictated):

<!-- item: RN-080 -->
<!-- SOURCE: GM NOTES -->
> Okay. Well, I feel like the rerun gate should be partial, right? I mean, even if they rerun fast, that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able to skip them probably massively speeds up the process, right? And then as for one fix-up per batch, that seems fine for now, and I don't want to change that part now, even though I do want to change the rerun gate to be partial now. But I think that the question of whether one fix-up per batch or multiple fix-ups per batch are better is something that I would like the process reviewer to look at. I would similarly like the process reviewer to look at whether or not the fix-up starting immediately and doing things iteratively seems to be better or worse in practice. Like, we could try it both ways and then check, which again, I don't want to do now, but that's the kind of thing that the process reviewer should be able to, to check. And in fact, to be honest, um, here's an idea that I think the process reviewer should generally be able to do for this kind of thing, which is tunable or configurable, which is that we could A/B test this in the sense of having some random percentage of executions do things one way, and then other times it is done a different way, and then our measurements can tell us over a large sample size which one seems to work better. And even ideally, we would look at not only the overall numbers on what seemed to work better, but perhaps what degenerative cases we had, where when it worked a lot better in one case than another, then was that for a specific class of types of changes? Because that is the kind of thing that we could perhaps detect and optimize around if it turned out to be the case that some categories of changes had very different behaviors in terms of how their problems are most efficiently fixed. Like, if some of our static checks benefit from one type of approach, but then lint errors or unit test failures benefit from a different type of approach than the checks which read the code and enforce research citations being a certain way, then that would be a good thing to know. So please pass all of that along to the process reviewer for when we start it so that the notes reflect this, and then go ahead and make that change to make reruns partial, unless there's some reason why we aren't doing that that I'm unaware of.
<!-- END SOURCE -->

What the reviewer owes from it:
- **One fix-up per batch, or several** (`runner/run/fixup.rs`, `Fix::spent`): which is better in practice. Kept at one for now.
- **The fix-up's start**: today it starts at the gate's first one-pass red, and a review reply arriving later joins it (468
  T30); against waiting for both the gate and the review. Kept as is for now.
- **A/B trials as a general tool**: a tunable or configurable choice run one way in a random share of executions and the other
  way in the rest, the measurements telling over a large sample which works better - and not only overall: the degenerate
  cases, where one way was far better, read for the CLASS of change or red behind them (static checks, lint, unit tests, the
  research-citation checks), so the process can route by class where classes behave differently.
- Decided the same message and built now, not the reviewer's: validation's re-run after a fix-up is partial - 468 T203;
  `docs/process/process-decisions.md`, "Validation re-runs only what the fix-up touched".

For the process reviewer, 2026-12-05 - how long the GM's messages wait, queued, before the coordinator sees them (the GM, dictated):

<!-- item: RN-081 -->
<!-- SOURCE: GM NOTES -->
> Oh, incidentally, one other thing I want the process reviewer to be able to look at, which I actually am not 100% sure is something that can be measured, but I hope it is, and it's how long my human messages to our Claude Code sessions stay queued and not delivered. Because I think that a big part of the design of our orchestrator process is that the orchestrator thread is for coordinating other things, and it does do some actions itself because it is more efficient for it to do certain things, especially things that involve updating some of our specs and docs and things, you know? Like what you've been doing here in this session, it makes sense for you to do, as far as I have seen, without passing it off to sub-agents, which would be less efficient, both in terms of time and tokens and everything. However, if we find that my messages to you are often queued for long periods of time, like not just a handful of seconds, like a single-digit number of seconds, especially if it's under five seconds, but for much longer periods of time than that, then that feels like it is likely to be a process issue, because it probably means that our main Claude Code session is just doing more stuff than it should be doing. If there are blocking calls that are happening that are making the session unavailable for me, the human, to be able to ask questions or things like that. So let's make sure that that is one of the many and ever-growing things that the process reviewer knows to look at and monitor, if it is even possible for it to track that.
<!-- END SOURCE -->

It is measurable. A session's transcript (`~/.claude/projects/<project>/<session id>.jsonl`) writes a `queue-operation` line
for each queued input: `enqueue`, with the message's text and a timestamp, and later `remove` or `dequeue` when it is delivered.
A human message is an enqueue whose text is not a `<task-notification>` or another tagged event. A first reading, by the
coordinating session over its own transcript for 2026-12-05 (method: each human enqueue paired with the next remove or dequeue -
a rough pairing, to be checked by the reviewer): 18 human messages queued, waits median 20.0 s, p90 58.3 s, max 71.1 s; 13 of
18 over his 5 s, 1 over 60 s. By his own bar that is already the process issue he describes: the coordinator was busy with
calls of its own (builder briefs at up to 100 s, `make` runs, waits) when he wrote. The reviewer owes: the metric measured
properly per session and per day, which calls held the session while a message waited, and what to move off the coordinator's
thread (into the background or to an agent) to keep his waits under 5 s.

His follow-up the same evening, on that metric and on every trade-off the reviewer weighs:

<!-- item: RN-082 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah. And I mean, one thing you should add to the process reviewer notes is that as with all things, while I do consider this to be suboptimal, like the current state of affairs is suboptimal from a user experience perspective, if it turns out that the costs of doing things differently are significant, then everything is about trade-offs, and it might be that what we are doing now is actually the best combination for my needs. So as an example, if we made this specific problem better by massively increasing the number of sub-agents that we use, but those sub-agents consume a lot more tokens and also do a worse job because they lack the context that the main session has, then I would not want that. Now, on the other hand, if the sub-agents take longer in wall clock time and use a very small marginal increase in the number of tokens that is below the threshold of something that I would notice or care about, and in exchange for that, the main session is available to me considerably more, then that is a good trade-off, even though neither one is strictly better than the other. So, this kind of thing is inherent to everything that the process reviewer needs to care about, but I felt that I should mention these specific sensibilities here to make sure that they are part of the notes in particular.
<!-- END SOURCE -->

So the queued-wait metric is weighed, not maximized: a fix that frees the coordinator by sending its work to many more agents
fails where those agents cost many more tokens or do worse work for lacking the coordinator's context; a fix that costs agent
wall-clock time and a token increase below what he would notice, for a coordinator considerably more available to him, passes.
The reviewer prices each candidate on all three - his wait, tokens, and the quality lost to missing context - and weighs them
as he does, never one alone.

For the process reviewer, 2026-12-05 - how often does main conflicting with develop block the handout, and what does it cost? (the GM)

<!-- item: RN-083 -->
<!-- SOURCE: GM NOTES -->
> How often does this happen and how much does it delay us in general? ... This seems like a good question to put to the process reviewer in the long run, regardless of what we are able to answer now. But I am also curious.
<!-- END SOURCE -->

What he asked it of: the session's note that "the same main-vs-develop conflict in segment.rs is blocking every new builder tree" until promotion takes main into develop. The mechanism, as the session read it: a validation batch's fix-up commit lands on main; later hand-ins already on develop edited the same file; at start-base develop every new tree merges origin/main onto develop, so the handout refuses until promotion (often through an integrate repair) takes main in. Two episodes on 2026-12-05 (stamp.rs ~20:00Z, segment.rs ~21:00Z). The reviewer owes: their frequency and cost over a longer window; whether the cause is structural (fix-ups landing on main beside a develop that moved on) and what would remove it (a fix-up landed onto develop too, the handout starting from develop alone when main does not merge, or the like).

For the process reviewer, 2026-12-05 - builders that hold a slot for hours, and measurements sized past their worth (the GM, dictated):

<!-- item: RN-084 -->
<!-- SOURCE: GM NOTES -->
> Well, it's the first case that we've noticed. We don't know whether it is the first case. I suspect this has happened a number of times before. And, yeah, I mean, it does seem like a good idea to maybe have some kind of hook or something that if a builder exceeds a certain amount of time active, or if its task looks like it's going to take more than a certain amount of time, or both, then I guess it can escalate that to you, and then you can make a determination about whether that is called for in this case or if that was something that just seems excessive given what we are trying to accomplish. Because it sounds like in this case, we probably don't need quite so many measurements, and when the task was created, then probably the plan reviewer just didn't think very hard about whether the juice was worth the squeeze, so to speak. And I mean, obviously, taking more measurements is good because having a larger sample size is always good, but that has to be weighed against other factors, like whether or not we are going to tie up an entire builder for hours. And in this case, it was probably exacerbated by the fact that it's not just taking up a builder, it's doing so many compiles that it's taking up a compiler slot. So, it probably made every other builder slower as well, if I had to guess, which seems like a different problem. And I don't think that we need a rule that, like, measurement tasks that involve running the compiler a lot need to be deprioritized or whatever, but those kinds of tasks probably do need to be given some extra scrutiny in a way that is both built into our tooling and part of the process reviewer. So, why don't we pass this along to the process reviewer? And other than that, I think you're right that this can just be in the shakedown's watch list rather than filed as a set of tooling improvements at this exact moment, even though I believe that we will want tooling improvements for this. But I'm happy to wait and let the process reviewer do that and make recommendations rather than treating that as something that we feel like we have to fix now or even file now.
<!-- END SOURCE -->

The case: 468 T213 (measure one compile for lint and coverage), dispatched ~19:52Z, still compiling ~21:35Z - whole-workspace coverage builds three times each, cold and warm, as its task line (the session's own wording) asked, on a machine shared with the lane and three builders. Its builds were its own, not a wait on anything else; the session told it to finish with one warm run each. The reviewer owes, by his words: how often builders have held a slot for hours before (not only this one noticed); an escalation when a builder runs past a time, or its task looks likely to - the session then judging whether the cost is called for; extra scrutiny of compile-heavy measurement tasks at filing and plan review ("whether the juice was worth the squeeze"), built into the tooling and into the reviewer's own checks, without a rule that deprioritizes them; and the second cost he named - a compile-heavy builder holding build slots slows every other builder. Until then: on the shakedown's watch list, not filed.

For the process reviewer, 2026-12-05 - a hook made to close a gap that then costs turns (the GM, dictated, again):

<!-- item: RN-085 -->
<!-- SOURCE: GM NOTES -->
> And it makes me nervous that we are once again falling into the trap of making a hook to address a problem that we saw, but then having that hook create a whole bunch of extra turns that eat up a lot of time and tokens. Is that what's happening here? If so, then in addition to trying to address it in some way, we should also pass this along to the process reviewer notes as yet another example of something that we keep falling victim to.
<!-- END SOURCE -->

The case: 470 T133 (landed ~21:30Z) made the pool-idle Stop guard compute the pick itself instead of trusting the coordinator's POOL_IDLE_OK, after tasks filed by builders sat unbriefed for hours. It did not read the builder count or the memory line, so with the pool full it refused the coordinator's Stop for each remaining pick in turn (468 T205, T224, T221 ...), every refusal a whole extra turn, each answered only by a brief the pool then refused or a SCHED_OK for that one pick; and T133 also made each Stop with a free tree cost 3.8 to 14.5 s (470 T135). Fixed by 470 T140 (count and memory read as builder-tree reads them) and T135 (its speed). The pattern, which the reviewer owes a rule for: a guard born of one failure is checked only against that failure; nobody measures the turns, seconds and tokens it adds on the ordinary path before it lands. A guard's cost on the ordinary path - extra turns per hour, added Stop latency, tokens - wants measuring in its own landing, and a guard that refuses wants a test of the case where the refusal cannot be acted on.

His addition, the same evening, on that pattern:

<!-- item: RN-086 -->
<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. And one thing that we can pass along as part of this set of notes, to the process reviewer notes, is that this is exactly the kind of thing that I would hope a checklist-based approach to creating new hooks would help with. Because what we're describing as having missed is the kind of thing that if there was an actual checkbox that had to be checked that always got created anytime we made a hook, then that means that whether or not we did a good job, we would not just forget to check that kind of thing, you know?
<!-- END SOURCE -->

So the reviewer owes a CHECKLIST for every new or changed guard, its boxes required at filing or plan review (the way 385's approach checklist is for engine work): at least the guard's cost on the ordinary path (extra turns per hour, Stop or tool latency, tokens), measured in its own landing; the case where its refusal cannot be acted on (a full pool, a memory line, a held lane) tested; what its escape is and that one escape clears what it refuses; and what it refuses repeatedly in one session. The aim is his: not that the check is done well every time, but that it is never forgotten.

For the process reviewer, 2026-12-05 - fix-up builders re-running coverage before every gap is attempted (the GM, dictated):

<!-- item: RN-087 -->
<!-- SOURCE: GM NOTES -->
> I agree that the fix would be mostly a brief change in that case, but I do think that this is something that our tooling could probably help and even enforce. Like, if we found that this was enough of a problem to be worth it, and this is the kind of thing I would hope that a process reviewer would be able to measure and compare costs and benefits on, but, like, if we run coverage and then there are let's say 20 uncovered lines, and then we try to begin another coverage run, but we find that there were files with uncovered lines that have not changed since the last run, we could just immediately fail. We don't have to actually do the coverage run. We could just immediately exit and say, "No, the coverage is still bad because you have not even attempted to fix all of the missing coverage. So please try to fix all of the missing coverage, and then we will actually do this." And that seems like the kind of thing that could be executed relatively quickly, such that if the brief fails to direct the fix-up agent to do things correctly, then the tooling can further enforce it. I don't know that we need to make that change now. Like, we could start by just changing the brief and then pass this idea along to the process reviewer. But then if we do change the brief and find that this is an ongoing issue, even in advance of us making the process reviewer, then maybe that means that we will do it.
<!-- END SOURCE -->

Done now: the fix-up brief (scripts/container/builder/fixup.md, "COVERAGE GAPS: ALL OF THEM, THEN ONE RUN"). Measured that evening (468 T220): 27 fix-ups spent 47% of their time in their own `make crate-checks`, 90 of 350 minutes in coverage builds and runs; how many runs each made is being counted. The reviewer owes: whether the brief alone stops the repeat runs (count runs per fix-up after it); if not, the GM's guard - a coverage run refused at once, before any build, while a file the last run named uncovered is unchanged since that run, with the message naming those files - weighed for its cost and benefit; it may be built before the reviewer exists if the count shows the issue goes on.

For the process reviewer, 2026-12-05 - the builder count's step-down: its times and thresholds (the GM)

<!-- item: RN-088 -->
<!-- SOURCE: GM NOTES -->
> Okay. Well, for what it's worth, none of the other containers are active. So, we could probably just begin raising back up now instead of waiting. And I agree that the process reviewer should take a look at these times and thresholds, so we can pass that along. I mean, to be honest, it's probably already in the, like, 60-something notes that we've already left for it, but we might as well pass this along here, because even just having duplicates can be useful data to let it know what we were thinking about when designing it.
<!-- END SOURCE -->

The case: at 22:04:36Z the sampler (rust/gate/crates/measure/src/measure/sampler/adjust.rs, 461 T231) had stepped the builder count from 5 to 2: "another container (dc6e13224c48) busy: io full avg60 7.0% (over 3), 0.11 cores (over 2)" - a container the GM says was not active, its CPU near zero. The step comes back one at a time after HOST_UP_S (1200 s) with no down reason, so a reading that keeps tripping holds the count down. The session cleared the stepped count at his word (/diagram/.git/l7r-builders-auto.json removed; the count back to 5). The reviewer owes: the step-down's reasons and thresholds (OTHER_IO_FULL60_PCT 3.0, OTHER_CPU_CORES 2.0, HOST_UP_S 1200, the memory and slot lines) measured against throughput, as 470 T118 did for the host's own io line, which it found predicted no slower builder and made report-only; whether an idle container's io wait should count at all; and how fast the count should come back.


For the process reviewer, 2026-12-06 - the early fix-up builder: start it at once, or wait for the head start (the GM)

<!-- item: RN-089 -->
<!-- SOURCE: GM NOTES -->
> Your decision in that case is reasonable, but please pass this question off to the process reviewer notes, because it's the kind of thing that I would probably want a more thorough assessment of at a later date. Because there might be things that you and I are not considering right now about the early builder and what it saves versus what it gives up that a thorough process reviewer might think of. And even if our decision turns out to be correct after a thorough review, it's still a good exercise for the process reviewer once it exists.
<!-- END SOURCE -->

The case: 468 T243 (the sweep keeps land-head's build) left a wait it did not build: a red batch's early owed line, and with it the fix-up builder, waits on the beside head start's lint (rust/gate/crates/lane/src/runner/run/fixup.rs early, fixup/head.rs beside) - lane-220's r264 linted 62 s after its tool came. Filed as 468 T250. Its builder (report /diagram/.git/l7r-reports/468-T250.md) stopped before building: no single-pass design both starts the builder at once and keeps the head start taken whole at the early line, which spares a builder when the head start alone turns the batch green.

The coordinator's ruling (2026-12-06, ~03:40Z): withdraw T250, the wait stays. Its arithmetic: starting at once saves about 62 s in up to 34 of the last 40 early repairs (about 34 min); giving up the whole head start costs a builder in up to 6 of the 40 (6 x the 11-minute median builder, about 66 min). The 6 is the report's upper bound, not a count.

What the review should weigh, and what this ruling did not: whether the 6 is nearer 0 (then starting at once wins); a builder's cost beyond its minutes (memory against the shared cap, a slot the sampler may have stepped down, its context and tokens); whether a started builder could be stopped when the head start turns green (a cancel, not a choice made up front); the 62 s as a wait on the critical path to main against builder minutes off it; and whether the head start's lint could run before the tool build ends.

For the process reviewer, 2026-12-06 - a batch with a fix-up still takes 40+ minutes to validate (the GM)

<!-- item: RN-090 -->
<!-- SOURCE: GM NOTES -->
> Okay, that's fine. And I'm not gonna worry too much about these times, but... I had actually kind of expected that the fixes that we've already made were going to speed up this kind of thing. I'm not that worried because this is not impeding builders, and therefore it is not having a large effect on our throughput. So, this is the kind of thing that the process reviewer can take a look at once we build it.
<!-- END SOURCE -->

The case: batch lane-223 (4 changes) began at 03:01Z 2026-12-06 and was still on its re-run past 03:45Z: gate run 1 red; fix-up r270's builder 03:16-03:34Z; its fix-up check green at 03:39Z; then the partial re-run. Most of the time was the fix-up builder (~18 min). The speedups already landed or handed in by then (468 T203 partial re-run, T222, T229 pre-warm, T243 land-head build kept, T253 review-red keeps, T256 wide lint off) target the re-run and the tool builds, not the fix-up builder's own minutes; 468 T235 measured the coverage pre-warm warming nothing (468 T254 building). Questions: where a fix-up builder's 11-18 minutes go; whether the re-run's speedups show yet (468 T252 measures them); whether more of a red batch's fixes can be done without a builder at all.

For the process reviewer, 2026-12-06 - a hook that blocks constantly is a failed hook: the pool-idle Stop (the GM)

<!-- item: RN-091 -->
<!-- SOURCE: GM NOTES -->
> And then as for the hook, I think the current behavior is just not acceptable, and you should implement the real fix overnight. Because just constantly seeing that stop hook reporting a problem and forcing you to structure your output to end with a message formatted a certain way with the sched okay format is just not a good way to do this. It really has not been doing what we want it to in terms of implementing its functionality within an acceptable price. Now, I don't have any strong opinions about the particular way it should be implemented. Like, whether what you are saying the real fix is, is the actual best behavior or not, I don't know. But quite frankly, no hook should be erroring this much. And that, in and of itself, is a good note for the process reviewer, which is that, like, a hook that just errors constantly, even if it is correct to block whatever is happening, means that we are using a failed hook as a normal way of ensuring correctness, when in fact the failed hook should be the safety net that fires only occasionally. And that just doesn't seem to be what's happening here. So, I don't know. Maybe we do need to leave it for the process reviewer rather than fixing it overnight, just because I don't have a lot of confidence that whatever you do overnight would actually work. So yeah, I guess unless you feel supremely confident that you understand what the fix is and that it'll be totally great and you don't have any qualms about your ability to knock out something perfect overnight, then if, if that's the case, then great, do it. But otherwise, yeah, I guess we should probably just leave this one for the process reviewer now that I talk it out.
<!-- END SOURCE -->

The coordinator was not supremely confident, so it is left here. The record: the pool-idle Stop (rust/guard/src/guards/pool_idle_hooks/) blocks the coordinator's turn end whenever a pool tree is free and the scheduling policy has a pick, to be answered by briefing it, a queue line, or a `SCHED_OK:` line. On 2026-12-05 and 2026-12-06 it fired on most of the coordinator's turn ends; its fixes that day narrowed WHAT it names (470 T140 the builder count, T151/T158 how long a SCHED_OK stands, T157 asking the handout's own refusal, T164 the wake offer checking the pick) but not HOW OFTEN it must block: every free slot between the coordinator's turns costs a blocked Stop and a turn. The GM's principle, for every guard: a block is the safety net, not the normal way the work gets done; a guard that blocks on most turns is a failed design whatever its correctness. The candidate the coordinator named, not chosen: the runner hands out ordinary picks itself, as it already does repairs and fix-ups (lane-dispatch=runner), so a free slot fills without a session turn and the Stop fires only when a pick needs a decision. Open questions for the review: whether a headless builder serves an ordinary task as well as the session's dispatched one (its brief's "From the coordinator" notes, the session's view of the work); the memory and count gates; how a builder's report and filings reach the session; and, across every guard, a block-rate budget each guard is held to (make guard-log GUARD= gives the firings).

For the process reviewer, 2026-12-06 - is a large, long-running feature a problem at all? An open question, not a known defect (the GM)

<!-- item: RN-092 -->
<!-- SOURCE: GM NOTES -->
> I think that rather than just presuming that we should do this in a tooling task in 477, uh, let's actually just pass that question off to the process reviewer, because I genuinely do not know whether it is a problem for things to grow this large. And that's something that, rather than us trying to guess that it's a problem, I would like the process reviewer to formally investigate it as an open question. But in the meantime, I don't want to spend time implementing a fix for something that might not be a problem. So my preference this morning was to clean up those old s- old tasks for tidiness just out of an abundance of caution, but I don't know that I will care in the future if we take measurements and find that it's not an issue. And that's why I would prefer to not have an open task for it now. Thank you.
<!-- END SOURCE -->

The record at the time (2026-12-06): 468 reached 281 tasks and 470 reached 167 because review findings and follow-ups kept being filed into them (468 T165 carries each tier-review finding into its change's feature), so neither drained to its last tick. Their size was almost all in the done archives (468: tasks-done.md 588K, plan-done.md 643K; live tasks.md 4.6K, plan.md 15.5K), which builders are refused (they read one section by make plan-section). The live files that plan reviews and spec-fidelity read whole were largest in 463 (tasks.md 39K, plan.md 105K) and 449 (31K, 113K). The GM closed 463, 468, 470 and 449 for tidiness (features 476-478 took their open work), not on a measured cost. Questions to measure: what a live plan.md's size costs per plan review and spec-fidelity pass (tokens, by feature, over time); whether any agent or hook reads an archive whole; whether a long-running feature's open count or age predicts cost per landing (feature 456's trial asked a near question and is still filed). The session had proposed a tooling flag for large or growing features; the GM withdrew it pending this review, so no task holds it.

For the process reviewer, 2026-12-06 - does filing a feature justify its time and tokens? (the GM)

<!-- item: RN-093 -->
<!-- SOURCE: GM NOTES -->
> Out of curiosity, is it normal for spec reviews and these kinds of agents to take between 10 and 15 minutes to file a feature? We've done a whole lot of work, and so, uh, because of the size of what we're doing, it wouldn't surprise me if the answer is yes, and that that's a good thing. But this is probably yet another question for our process reviewer notes, where uh, filing new features is a thing that we do a lot. We've done it several hundred times already, and making sure that the process overall gets reviewed so that each piece justifies its time and tokens seems like a good idea. Uh I don't think we need to do anything now, because I don't see any obvious issues since these features that we have closed out were very large, and that probably affects the time that it's taking for these new features to be open. I would certainly consider it to be a problem if this amount of time was being spent on much simpler features than these. But in this case, I don't know that it's necessarily a problem. But that's something that the process reviewer can look at when the time comes.
<!-- END SOURCE -->

The case that prompted it: features 476-478 (2026-12-06), each a first spec plus the move of a closing feature's open tasks (463, 449, 468/470) with their plan sections and pointers. Measured from the agents' own durations: 478's spec-cycle ran 9.5 min and 476's 11.0 min to the end of round 1, and each STOPPED there on its drafter's NOT SETTLED list (6 items each) before any spec-fidelity round ran, so a session ruling and a second dispatch followed; 477's was still running. So the first-round time was drafting and moving, not review. Questions to measure: the time and tokens per feature filing across the several hundred filed (the spec-cycle and spec-fidelity ledger rows, make feature-report), split by kind (a container of moved tasks vs. a new design) and by the source feature's size; how often a cycle stops at round 1 on items the session then rules on in one line (476 and 478: 12 items, all ruled in one message each), and whether those could be the drafter's to settle; what each round of spec-fidelity finds that changes the spec. The GM's own bar: a problem if simpler features take this long.

For the process reviewer, 2026-12-06 - small cleanups: one task each, or folded together? (the GM)

<!-- item: RN-094 -->
<!-- SOURCE: GM NOTES -->
> I am also a little curious about the small cleanups that you were talking about, which you say are either wording tweaks or test tweaks. This might itself be a question for the process reviewer, but do you think it's better for those to be separate tasks as opposed to just all one single task? Or do you think it might not even matter that much because our overhead on doing a single task is relatively low? What do you think?
<!-- END SOURCE -->

The case: 476's step 11 shakedown (2026-12-06, 16:17Z-23:58Z) filed 33 tasks beside its 71, mostly old-layout leftovers. The smallest units took about 3 minutes of building each and still cost a builder 80-120k tokens (476 T90 80k, T91 103k, T77 118k: the docs every builder reads, the brief, the checks), plus a coordinator turn to brief it. Tasks in one crate gain no parallelism by being separate - the overlap rule runs them one at a time. The session's view: fold small fixes sharing a crate or file group into one task, up to a brief's three-job limit, and keep separate those in different crates (parallel) or needing a decision; `make task-add` could name an open task in the same files to fold a small filing into. Also for the reviewer from the same run: the migration's inventory caught about two thirds of the work - its census scanned code paths, not test worlds and comments.

Follow-up, the same evening (the GM): `make task-add` now TELLS a filer which open task of the same files a small filing could fold into (477 T25, never refused). For the process reviewer: when should folding be done, and when should the tool require it, default to it, or enforce it - the GM finds that worthwhile, not something to build now. The case to measure it on: the 476 shakedown's saved wave (2026-12-06) holds small same-crate filings - T78, T83, T84, T93 in `rust/guard/shared` before R0; T100, T101, T102, T104 in `rust/guard`, and T76, T80 in `rust/guard/shared`, after R0 - left as filed so the reviewer sees them unfolded.

For the process reviewer, 2026-12-07 - the first step: tooling decisions cited by stable process idents, the way the engine cites research (the GM)

<!-- item: RN-095 -->
<!-- SOURCE: GM NOTES -->
> I think that we're probably going to need some convention in our code that is similar to something that we already have with the implementation of our map, which is that our maps and the map generation code already has this notion that implementation details must be tied to research, and that is annotated in the code in ways that is checked and checkable. [...] the tooling all has documentation around how we made the decision and why and when and what measurements we took and such [...] and then the implementation cites those sections in a way that uses some kind of ident or ID or whatever, which allows the tooling itself to do static checks of the code to make sure that things are doing that or that things are up to date, or we could even have this be one of the ways in which we see whether or not something has gone an amount of time that needs it to be measured again [...] in some cases it might be time, and in other cases it might be number of tasks landed or whatever [...] I think that this might be one of the first things that we need to add to the project guidelines, maybe, so that as we implement the process reviewer itself, we are also implementing the means by which the process reviewer will do its job from the very beginning. [...] as we do things like write checklists, then we want each checklist that we write to itself be tagged in a certain way. Like, the checklist has an ident, and the checklist also Uses that ident to refer to the documentation for the process which that checklist encapsulates, and then other things which were implemented using that checklist reference that ident as the thing that implemented them, as well as having other idents that are relevant to their particular process or procedure or implementation, just as many of our map implementation features refer to multiple bits of research and so forth.
>
> I do like your idea for reusing the existing machinery. [...] the thing being cited is not the specific result of the decision, but rather what the decision even is. [...] it would not be good for us to have a process item like `The max number of builders is 5.` Because that is a specific outcome. Which will likely change over time based on measurements, and thus would not be stably citable. However, what is certainly stably citable is something like `Max builder count is set based on measured capacity and throughput.` [...] we would probably create some kind of ident for this process decision, like `MEASURED_MAX_BUILDERS` [...] even when the actual outcome of that decision changes, like if the numbers change or the ways that we measure it change or whatever, then that ident is stable [...] we may even have a specific directory that is named for that ident, whose files are themselves standard and have predictable file names based on the kinds of things that always exist for a process decision, which includes things like measurements and history and motivation and so on and so forth.
<!-- END SOURCE -->

The session's proposal beside it (2026-12-07): reuse the research-claims machinery (grammar, units, triage, impl-drift) for process claims; labels MEASURED / RULED / CONVENTION / GUESS / UNMEASURED; each ident carries its re-measure trigger (a date, landings, a figure crossing a line); new code cites, old code sits in a shrinking baseline (docs/settings/gm-attribution-baseline.jsonl's pattern); only choices with a number, a ruling or a real alternative behind them cite. Precedents already in the code: 163 distinct `ask:` ruling ids cited in rust/, `GUARD_EDIT_OK: feature N TN` comments, `GUESS knob` labels, docs/process/process-decisions.md's 34 sections.

Follow-ups, the same night (the GM), two requirements for the process-ident work:

<!-- item: RN-096 -->
<!-- SOURCE: GM NOTES -->
> one of the things that the process reviewer will itself need to figure out is when a decision itself is found to be so involved and involve so many settings or options or aspects of the system that it itself needs to be split up, and then what that involves. So, I guess we can add that to the list of requirements, even if the answer for starters is that we just don't have a process for that yet [...] deciding when something falls under an existing process decision, when it needs its own, and when an existing process decision must be split up is, I guess, a set of considerations around this whole thing.
>
> One of the things that I want to make sure of is that there is some review process that we end up doing, even if it is not formal per se, in which we go through all of our process reviewer notes over time, and then make sure that literally everything that is captured in them has been translated into one of these process decisions or something equivalent [...] And then we could even have some informal adversarial sub-agent review process that goes back later and then looks at the original process reviewer notes, and then for each annotation, checks and sees whether or not it seems like we actually have captured and fully spoken to the concerns that were raised. [...] one of my big concerns is that having spent literal weeks of time capturing many dozens of messages with detailed findings [...] much of it will simply be forgotten. And so I want some kind of rigorous procedure by which we are able to later audit this and make sure that that didn't happen
<!-- END SOURCE -->

The direct route and base reds (the GM, 2026-12-07), a first case for the process reviewer: 477 T22 reached main by the blocking direct route with an uncovered line; 477 T30 makes the next batch name such a red as main's own and hold the lane on one repair (lane-253: 3 changes held 24.4 min, once in about 8 hours); 477 T31 (land a batch past a red main already carries) is held for this; a full-lane coverage run took 373.6 s in lane-253.

<!-- item: RN-097 -->
<!-- SOURCE: GM NOTES -->
> this is a good thing to hand off to the process reviewer, to be honest, because my intuition is that either approach is fine but that the current behavior of fixing everything before changes can land is probably the better one. Though it is a trade-off, as you say. But fixing any issues that are already in main and requiring those issues to be fixed so that things which are red Go green before changes land is a nice policy to have, because it kind of makes it so that anything that slips through to main gets fixed on the next landing where it gets noticed. But then, as you say, that does hold up some landings for longer.
>
> Now, overall, where I think I probably disagree with you in my intuition, though the process reviewer might be able to measure how much this is actually a problem in practice, is that I don't actually think it's that big of a problem if the bypassing of our normal procedures to get something on main quickly ends up causing something to be red, because we know that it will be fixed on the next landing. So, that's why my intuition is that making sure that everything is green every time we validate is good, because it actually allows us to more cheaply land things on main when we need to bypass, because we know that it will soon be fixed on the next validation if anything like that slips through. And frankly, when we need to do a bypass, it's usually because that is the thing that needs to be happening quickly. So, I don't think I agree with you that the real failure is that the direct route lets changes onto main without the coverage check. I think it's perfectly okay for that to happen, because our bypasses are meant to be quick, and slowing them down adds time to the thing we most want to be quick in order to speed up a thing that is not generally a bottleneck for us, which is validations.
<!-- END SOURCE -->

Checklists and adversarial briefs, per process decision? (the GM, 2026-12-07):

<!-- item: RN-098 -->
<!-- SOURCE: GM NOTES -->
> So the other thing that I expect to come out of the process reviewer, which I guess is linked to this idea of labeled process decisions which get an ident, is the idea of checklists being used in just, like, so many places. I don't know offhand whether it makes sense to say that every process decision has a checklist associated with it, but I wonder if that is a good rule of thumb?  Or maybe even a hard requirement, because every single pitfall that we've encountered and documented could potentially translate into a checklist step... or perhaps not because maybe some of that is instead in an adversarial subagent brief?  Or both?  I have the same question about whether each standard gets its own distinct adversarial subagent brief, or whether it's more that the shared standard subagent(s) get a detailed structural brief and then are fed additional context per process decision?  I'm not sure - what do you think?
<!-- END SOURCE -->

The session's answer, 2026-12-07: not a checklist per decision, but a declared ENFORCEMENT per decision, required by the checker - which of a tool (guard or gate: the mechanically detectable), a checklist step (a judgment at a known moment the doer can make), and an adversarial reviewer's criterion (a judgment the author cannot make of their own work) carry it, several allowed, or `none: <why>`; every pitfall a ledger item routed to the strongest form that can catch it, a tool first; a checklist step that a tool now enforces pruned. Few shared reviewer agents with a structural brief, each decision's own criteria fed in its bundle (impl-drift's pattern: one agent, the cited research bundled), a new agent only where the verdicts, reading or tools differ.

Checklists for self-assessment, and the reviewer working through one (the GM, 2026-12-07):

<!-- item: RN-099 -->
<!-- SOURCE: GM NOTES -->
> Okay. And then... I think that when it comes to the checklists in particular, then I don't want to bias us toward using checklists for enforcement. But I think I do have an intuition that checklists are... a good tool for self-assessment. Though I suppose I'm not completely certain that checklists are better than adversarial sub-agent reviews. Though I actually wonder, now that I'm saying that out loud, whether the adversarial sub-agent review should itself use a checklist, so that the checklist for self-assessment of a process decision has the sub-agent actually considering each of the things and then checking them off, rather than just being told to consider each of the things and then possibly not making a real determination on them, you know? What do you think about that? I would like to figure out how we are going to structure this before I have you move forward with actually doing it.
<!-- END SOURCE -->

Rubber stamping, over-harshness, and measuring apart from judging (the GM, 2026-12-07):

<!-- item: RN-100 -->
<!-- SOURCE: GM NOTES -->
> Rubber stamping is indeed a real concern, even with adversarial subagent reviews.  As is the opposite, i.e. adversarial subagents always saying that something falls short or is problematic, etc.  Which means we probably need an arbiter to resolve the back and forth, and we should be tuning the degree of "adversarialness" if you understand what I mean.
>
> But yeah, the checklists could require actual measurements rather than just asserting "yeah that's fine", etc.  And one way to avoid both extremes might be to have two DIFFERENT subagents: one which gathers the metrics and then a different one that makes the assessment. I think we do similar things in our research, don't we?
<!-- END SOURCE -->

Which branch the guards and hooks run (the GM, 2026-12-07), a candidate ident `HOOK_AND_GUARD_BRANCH`:

<!-- item: RN-101 -->
<!-- SOURCE: GM NOTES -->
> Also, do we think guards and hooks should use main?  Or develop?  Most of the project uses develop, so my intuition is we should use develop as well for guards and hooks. Obviously the process reviewer can eventually judge this as a process decision called something like `HOOK_AND_GUARD_BRANCH` but does it make sense to switch it over for now until it gets reviewed later?
<!-- END SOURCE -->

Context: scripts/hooks/l7r-hook runs the /diagram mirror's copy first (main's, feature 449 R6), so every session - the coordinator's and every builder's - runs main's guards; tonight main stood still from 23:43Z to about 02:20Z while the guard fixes T33, T37, T38 waited in the lane. Develop has passed the correctness tier (tests) but not the full gate (coverage, lint, review).
