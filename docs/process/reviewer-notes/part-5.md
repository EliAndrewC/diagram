# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 5 of 15

Part 5 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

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
