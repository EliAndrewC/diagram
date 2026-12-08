# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 2 of 15

Part 2 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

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
design): `make review-cost` and `docs/records/review-ledger/` record each review pass's tokens in and out (cached and not); a builder's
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
