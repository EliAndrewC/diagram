<!-- Part 1 of feature 500-task-procedures-by-kind-4's request.md, the GM's words verbatim, whole dated sections (477 T294); the index there lists every part -->

## 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks

On 477's 600+ tasks (99 open) and 485's 179 (87 open), and files of megabytes some tools read whole (477 plan-review.json 1.6 MB, archive/ 2.6 MB):

> If something gets read in full by tools and it's multiple megabytes, that seems like a really big freaking deal. And if round histories are growing too, then frankly, it sounds like we might want to close out this feature just as a precaution, and then hand this general question off to the process reviewer for later. And then, I don't know, like maybe in the short run, until the process reviewer is able to take a systematic look at this, we could limit ourselves to, I don't know, like no feature growing beyond 100 tasks or something. Like, once it hits its 99th task, then by the time it files the 100th task, it does so in a new feature, either by closing out that feature and moving things over or by filing a new one and leaving the old one. I think that we should close out the feature entirely as a preference, but I guess if the remaining tasks are in progress in the sense of all either being worked or still being, like, scheduled, where all, every task is either currently being worked or is scheduled to be worked, then there's no need to preemptively close it out and move the tasks because we can instead just let the feature close on its own. But this feels like something that is worth being a little paranoid about until we have a chance to have a lot more confidence and assurances about it than we have right now. And also for that matter, um, I'm not sure that it's okay for tasks.md to even be 40 kilobytes, frankly, because doesn't that get loaded, like, constantly? I mean, I understand that that's, like, a sensible size for a single markdown file to be, but for something that is getting loaded just, like, so constantly, assuming that it is, which I might be wrong about, then that's probably the type of file that we want to keep really small. Although, I guess maybe that just gets handled for us if tasks go into their own individual files, because then we don't have a single tasks.md file at all, and then this concern is moot. And then presumably, we would have, like, a directory for completed tasks, and then moving a task file from open to completed would be part of what happens when we tick it off, I guess, I would assume. Does that sound right to you?

> I mean, I do understand what you're saying about trying to make a more systemic fix, but I'm just concerned that, like, if we end up splitting up the large files or archiving things off, but it's still part of the feature that our sub-agents might end up loading in, then it's just kind of a rake to step on or a pit to fall in, or whatever. You know? It's, it's a foot gun, potentially. That's my concern. What do you think?

(the GM, 2026-12-16 ~16:5xZ)

## 2026-12-18: the GM approves the move's further successors

> I see - yes I approve the creation of these new features.

(the GM, 2026-12-18, answering 489#0: approve features 492, 493, 494 and 495, the further successors 489 T07's move claimed)

## 2026-12-19: a question list for every type of work

> I realize that we are still in the process of doing the rewrites of our process decisions to conform to our latest standards, and that much of our work on the process reviewer is going to come after that is done. However, I would like to at least talk about some of the steps that will be coming next after that, since implementing the process reviewer is a thing that is going to have to come in many stages. And I don't actually remember what we had thought might be the next stage after that, but one of the ones that I am most interested in is the idea of having a different specialized checklist for every type of work that we are doing, where obviously individual tasks will have their own itemized like, list of things, or I guess maybe features have their list of tasks or whatever. But totally separate from that when we're doing a type of work, then there are a set of questions that we need to make sure have been considered. Or when we are taking types of measurements, then we need to make sure that we are considering what we are measuring. Or when we are evaluating the effectiveness of a hook, then we need to consider whether the hook is still serving its purpose, and then looking at how long it takes, and then seeing if there's a better way to do it, et cetera. And I believe that we have documented a bunch of different types of work, and we have identified that these different types of work will have their own different types of checklists, but I don't think we've written those checklists yet, nor do I think we have the tooling around how they will integrate into the work that our builders do, nor do I think we've really, like, kind of thought through how this all slots into our architecture per se. So, is that something that we could perhaps suss out now so that when we are able to move on to that, we are able to hit the ground running? What do you think about that? Like, can you tell me where we're at currently in this and what, if any, checklists we already have, and then what the next steps would probably even be when we are ready to move on to that particular phase of our design and implementation work?

(the GM, 2026-12-19, at about 15:26Z)

The session's answer, summarized: two things are kept apart. A PROCEDURE is the steps of work already known (485's three parts, one kind a task); a QUESTION LIST is what must be considered, short, every list that applies attached to a task by what it touches, answered with evidence, its completeness checked by a tool and its answers judged by the plan reviewer. Six steps: (1) settle the types of work from the tasks done; (2) collect the questions from the process reviewer notes and the mistakes on record; (3) write the hooks' list and the measurements' list; (4) build the attaching and the completeness check; (5) trial them; (6) add types one at a time, dropping a question that never catches anything.

## 2026-12-19: the first three steps now, nothing in force before his review

> Yeah, I think that settling the work types is something that I would like to have done sooner rather than later, because that's just a useful framework to have in place so we can hit the ground running when we begin. Um, and then, I do feel like we could do a version of the second step where we don't actually put things in place, but we do collect sets of questions and then kind of as you say, have them ready to go for when we begin our implementation. I think that these checklists are something that I might want to review, similar to how I was reviewing quite a lot about our process decisions, because I want to make sure that they are sane and that there's nothing that I can spot that's obviously wrong with them. But collecting the questions does seem like something that we can do in advance of actually moving on to the additional steps, like the two lists for hooks and measurements. So, um, I guess maybe we could, as you say, schedule steps one and two as tasks that are not being held, and could we do step three where we write those lists, but then before we actually put those lists into effect, then that would be a thing where you would be waiting for my review. So maybe it's like multiple tasks where one of the tasks is making the lists, and then there's a task that, like, waits on me where you as the orchestrator would let me know when that is ready, and then I can look and then tell you whether to proceed. And that kind of thing. And in fact, that would probably be a good time for me to review our other checklists as well in order to make sure that what I am looking at and signing off on, that, like, the general framework is good. And then we can kind of do what we were doing with our process decision reviews, where those rounds of reviews go through however many revisions they need until we kind of have it right, and then we start rolling it out by actually making the changes. Since, as you say, the first couple of steps can happen while the conversion trials continue. And then only after I give my sign-off there would we proceed with steps four through six. Sound good? Do you think you can file and schedule the appropriate parts of that with an appropriate prioritization?

(the GM, 2026-12-19, at about 15:40Z; both copied from the session's transcript)

## 2026-12-19: the reference files leave specs/ out

> and yes, I do want you to file that feature, but I think that before we work that feature, we should fix our reference assembly code and reference checks for our process decisions to exclude the specs directory, because I don't think that those should be included. And then, um, I believe that it is mechanically possible to just go back and then fix all of our open ones that have all of our existing converted process decisions that are already in the new format with just a simple mechanical pass, so we could fix that at the same time, right?

(the GM, 2026-12-19, at about 17:25Z)

## 2026-12-19: up to fifteen trials

> honestly, I think that we should extend the one-at-a-time trials from 10 to 15 as a maximum number, just because it seems like it might take us that long to do three in a row that don't have a problem. But, uh just keep plugging along with that otherwise

(the GM, 2026-12-19, at about 20:20Z) The rest stands: one at a time, the fixes in between, and his go-ahead before any rollout.

## 2026-12-20: up to twenty trials

> Okay, so we should probably extend the trial by another 5 conversions, since we **still** haven't had a trial conversion without needing changes, so we almost certainly won't have 3 in a row with no process changes needed unless we extend the number from 15 to 20.

(the GM, 2026-12-20, at about 12:05Z) The rest stands: one at a time, the fixes in between, and the GM's go-ahead before any rollout.

## 2026-12-20: a dry run of the conversion's tools, its cost bounded (495 T87)

> It does seem unfortunate that 11 trials in, we're still finding every time that something about the conversion process needs to be fixed

> won't that dry run really chew through tokens?!

(the GM, 2026-12-20; the words as T87's line quotes them, copied from there by its builder)

## 2026-12-20: trial 12 run on Julie's API key

> Can you kick off trial 12 using Julie's API key, since it seems ready to go?  I'm okay spending that much on it

(the GM, 2026-12-20, at about 21:35Z, of a $200 API key given that afternoon for "a few small tasks" while the weekly soft cap stood; 495#1)

## 2026-12-20: which fixes come in between

> I thought we only blocked on fixes to the process decision conversion procedure itself, not general fixes.

(the GM, 2026-12-21, at about 01:12Z) A trial waits only on fixes to the conversion procedure the trials before it found; a fix to the converted ident's own sites or any other tooling does not hold the next trial.

## 2026-12-21: what counts as a procedure fix

(the GM, 2026-12-21, about 04:25Z, on the trials' success test)

> we realized after the previous one, or possibly the one before that, that you had been interpreting our success criteria differently than what was intended, where I had said that a trial would be considered a failure or, uh, not a failure, but like having problems if the trial conversion found changes that need to be made, which in context meant changes to the trial conversion process. But then you had interpreted that as indicating that if any changes to the code, like any tasks being filed or whatever, because things were out of date or something, or what we had implemented was actually not in line with what the process decision mandated, then that counted as a failure. But I don't count that as a failure. That's a success of the trial conversion. It's only a problem that should delay the rollout if the process of doing the conversion itself needs fixes.

> I'll count general things the conversions would keep hitting as a procedure fix, FWIW.

So a trial fails only on a fix to the conversion procedure or to a general fault every conversion would keep meeting (a close-out stopped at a task cap with no successor, a check that refuses what conversions write); faults in the converted decision's own code or sites are the trial working. Read that way, trials 8 to 12 each needed such a fix (12: the task-cap stop and the house-style check reading a generated record's quotation), so the count of two or three clean in a row starts at trial 13 (500 T04).

## 2026-12-21: no most trials - one at a time until three clean in a row, then ask

(the GM, 2026-12-21, about 04:30Z)

> I think that we already have, like, 20 maximum trial conversions of doing one at a time before we, like, stop and reassess or something. But I think we should remove that as the maximum, and we should just kind of say that we will keep doing one trial conversion at a time sequentially until we get three in a row where there are no process improvements that we need to make to the conversion process itself, which includes things that lots and lots of process conversions would hit over and over again in an annoying or expensive way, even if they're not specific to the process conversions. And then once we've had three in a row, then we stop doing more trial conversions, and then you ask me whether or not we should proceed with the rollout.

## 2026-12-21: the trials first, then the throughput fixes

(the GM, 2026-12-21, about 06:30Z, before sleeping)

> Okay, and where are we at with our trial conversions of the process decisions? Is that still prioritized as, like, our highest priority stuff, so that, like, when there is a set of tasks that come out of a trial conversion, that we do those as immediately as possible, and then immediately move on to the next trial conversion as soon as those are done, and so on? I'm going to sleep soon, and I'm hoping that when I get up, we will have made it through a number of additional trial conversions, and be much closer to being able to do the actual rollout. Is that the current highest priority, with the tooling efficiency fixes that we expect to increase our throughput, the next highest priority behind that?

## 2026-12-21: the overhaul as a category of work, and why 14 trials have each needed a fix (RN-227)

(the GM, 2026-12-21, about 15:30Z; trials 1-14 each found a procedure fix, the streak 0)

> Okay, that's all cool. Um, and then I guess I should ask a broader question about the process decision conversion trials and the way that they're going. I think we've now had basically 15 trials in a row where something was wrong with the process of converting, and that seems excessive, doesn't it? I mean, it's not normal for it to take us 15 tries to get something right like this. So, uh, I kind of just, like, wonder why that's the result that we're seeing. I mean, maybe the answer is that this is normal and that this is a complicated procedure that we are developing and that a normal and expected number of tries for getting it right is in the dozens. So, like, perhaps I am unrealistic in my expectation that we would have gotten this in a smaller number of conversions. But I don't know. It feels like it is at least worth a sanity check. And, like, this question is one that I feel is worth handing off to the process reviewer, though I am actually much less certain in this case what a process reviewer would even do about this kind of thing. Because it's not just about things like conversion trials, though that is a category of task that I think we want to be very careful with, because it i- it is a lot of work, and if we do things all at once and then find problems, then we are likely to waste a lot of time, turns, and tokens doing things wrong and then having to go back and redo them all. And if you think about all of the changes that we've made, then, like, if we had just done dozens of passes on all 100 process decisions, that would have just burned through an absolutely insane number of tokens and would have just been bad. So our general approach is something that I want our process reviewer to understand and our project guidelines to understand as a category of thing. Like, this may be, in fact, its own category of task that doesn't even exist yet, that we might call something like the overhaul category, where what we are doing is making a systemic change that is very expensive, and therefore, that will exist in a type of feature where the first thing that we need to do is figure out how that will work, and then we need to make sure that we know what we are building towards and make sure that we are good, and then do a reference change and then make sure that that is good, and then do iterations of conversion trials where we make sure that that process is efficient and works well and that the procedure itself is not bugged and is not wasteful and does not run into a bunch of preventable issues. And then we iterate one at a time, as we are doing here, until we are satisfied, and then we proceed with a rollout. Now, this is not the last time that we are going to do that kind of thing for a general overhaul, and therefore, I want the process reviewer to know about this. And I guess a potential outcome is that we do a lot of individual trials and just find that every single time that we do a trial, we find more things that are wrong or broken or need to be fixed about our conversion process. And I'm honestly not sure what the process reviewer should do next, because I'm honestly not sure what we should do next here. But I would like this message of mine and kind of this data about this overhaul that we are doing to be passed to our process reviewer notes for later. And then that should allow us to be able to consider this question in a more considered and rigorous and systemic way at a later time. And then after you pass those notes along, I am curious what you think about this here and now and what, if anything, we should do differently or if we should just keep proceeding one trial at a time until we have fixed all of the bugs. It does seem like the bugs are getting less severe, which is good, but it still seems like we are finding things that are worth fixing before we move to the full rollout.

