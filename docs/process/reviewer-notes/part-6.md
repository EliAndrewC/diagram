# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 6 of 15

Part 6 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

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
