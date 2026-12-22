# Feature 490 - request

The GM's words this feature comes from.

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

## 2026-12-21: T43 round 1 - the overhaul as a feature-level category; how a checklist answer is made, and how much care it gets (RN-231)

(the GM, 2026-12-21, about 17:00Z, reading question-lists/review.md)

> Also w.r.t. specs/495-task-procedures-by-kind-3/question-lists/review.md I have a few thoughts.  The main one is about the overhaul category that I discussed with you earlier in this conversation, like within the last few hours, which I think probably needs its own category. Although, like, I guess what's weird is that that is the category that a feature would have, but not necessarily the category that a task would have, except insofar as I guess a task might inherit the categories of its feature, you know? Which I think does make sense as maybe a thing. Uh, how do you think that that should work, and do you think that there are other types of categories that maybe belong at the feature level, but where tasks within the feature might themselves have other categories?

> Now, I think my other question has to do with these checklist items and whether checklist items themselves should have an attached, like, direction for how it is that the determination is made, right? Because, like, to some extent, something being a checklist item means that it is not something that our tooling just strictly enforces in all cases, right? Like, anything that is a checklist item requires some amount of judgment, because if it didn't require judgment, then we would simply enforce in our tooling and procedures and whatever that, that we just do the correct things in the correct order, you know? Like, I don't think we would rely on checklists by and large for that. So, I don't know to what extent we actually even need to have, like, annotations attached to the questions saying how we make the determination, but I'm not sure that we don't either, because in some cases, we might have, like, suggestions about questions to ask, or, um, some of these might require adversarial subagent checks, or some of them might require, like, I don't know, like, a justification in some way. Uh, I'm, I'm honestly not sure, because until we really see these in use, uh, I guess it seems like the two opposite problems that we are both trying to avoid are, on the one hand, having these lists be iterated through and every item checked off in a perfunctory way without the question even really being considered, thus making the checklist useless, and that would be bad. On the other hand, any one of these questions has the potential to launch, like, a very expensive review of our code and our documentation and our materials that would eat up an enormous amount of time, turns, and tokens, which would be extremely wasteful if the answer was kind of obvious from the start and could be ascertained without needing that. So, for example, like, looking at the very first item on the hook list, where it says, "For a hook," then is it needed at all? Well, I mean, that's something that I think in most cases we would be able to easily say yes. Like, if, if a hook is something that is directly tied to an active process decision rule, and a cursory and cheap look at what the hook is doing does appear to indeed implement that rule, then... Or at least it's trying to implement that rule, you know? Then, uh, then the question is answered, you know? It is still needed. Now, is a hook the best way to do it? I don't know. Like, that's, that's the next question, uh, on the list, and I think that the process rule itself, like, if, for instance, that hook is something that we, uh, have a process rule for, then the process rule probably does explain, uh, why it is that a hook is necessary, so we can consider that logic, and if we find that we agree with it, then great, et cetera. Like, that's the kind of thing that we want to make sure is done as we go through these checklists. And when it comes to a checklist item, I'm not sure actually how to best make sure that we do the right amount of care and consideration. You know what I mean? Where I want to make sure that we don't just kind of automatically and habitually check off every item without giving it due consideration. But I also want to make sure that these checklists don't suddenly balloon our token consumption by making the process reviewer or making whatever is using these, whether it's the process reviewer or a builder or whatever else, uh, whatever is doing this, uh kind of, like, reread all of the code and, like, recheck all of the documentation and then launch adversarial subagent reviews for every single checklist item. Like, that would be bad and costly. So, I don't know. As we think about rolling out these checklists, we can't roll them out without thinking through what this means, right? So, what do you think about that? And I mean, you should pass this message, like, my concern here, off to the process reviewer notes for the future, just because I want to make sure that in the long run, this gets captured and integrated into the process reviewer more generally. But in the short run, what do you think we should do about this proposal and how we use these checklists? Because I'm honestly not sure.

## 2026-12-22: T43 round 2 - the feature shapes need another pass

On `specs/495-task-procedures-by-kind-3/question-lists/review.md`, the shapes alone; his other answers on the page are still to come.

> I don't think that the list of four feature shapes that we have makes much sense. Now, overhaul is one that we've already talked about, and that's fine, but none of the other three actually belong there as far as I can tell. Sweep is something that is going to get replaced by standalone tasks. Incident also, frankly, feels like something that would be done through standalone tasks. And experiment is something that you've called out as being done months ago, but not recently, and so it's not remotely clear to me that that will exist going forward. Now, on the flip side, consider a feature like the standalone tasks themselves. That feels like something that deserves a feature shape, doesn't it? I mean, even if that feature shape doesn't have its own, like, checklist or whatever, like, surely we could come up with a better labeling system, you know? Uh, I just think that you need to take another pass on this before I can sign off. Do you think we should talk more about what those feature shapes should be, or do you wanna just take another stab at it and then have me review it when you're done?

On the coordinator's three candidates - Overhaul, Changeover, Research - put to him the same evening (500 T54):

> Changeover is good, so I like changeover. Now... Yeah. I think you're, uh, on the right track, so yeah, please proceed, uh, with the next pass. Thanks a lot.

## 2026-12-22: T43 round 3 - the four shapes approved, Changeover's questions to be written

(on review.md's question 1; its questions 2 to 11 are still open)

> yes those 4 shapes are right and you should write the questions for Changeover, thanks

## 2026-12-22: T43 round 4 - SIGNED OFF, with one rename

(the GM, 2026-12-22, about 12:15Z, on question-lists/review.md, round 4)

> For 495, my only remaining piece of feedback is that I would like to rename "When work resists" which I find to be unclear.  We should call it "Repeated failure to achieve a goal".  With that rename I approve it to move forward.

What the coordinator takes from it, told to him the same morning: this is the sign-off T43 and T44 wait for. He had one piece of
feedback left, so review.md's other open questions (1 to 12) go by the suggestion written beside each: Changeover's ten questions
stand; the four gaps in standalone tasks are settled before its move; the two lines and the four rules for answering stand and are
tried on the first twenty tasks; the overhaul's ten questions stand; the eleven types stand; procedures go by how far a change
reaches and question lists by type; hooks get the tenth question, "Does it leave correct work alone?"; a figure's name is checked
against what was counted; a new or changed measuring tool is run on a small case whose answer is known; the checklists in use go by
the table's last column. Questions 8 and 11 carry no suggestion (a small change to a hook answering only question 1 and the ones it
touches; a quick count answering only questions 1, 3, 4 and 10): taken as yes, the lighter way, and watched in the twenty tasks.

Asked whether he would have any of these otherwise (the GM, 2026-12-22, about 12:25Z):

> And yeah I accept your recommendations on 495 including whatever you think is best on the unanswered questions
