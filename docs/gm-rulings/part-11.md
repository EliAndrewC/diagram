# The GM's standing rulings that no spec records, part 11 of 12

The head, with what this file is for and which part holds each entry: [../gm-rulings.md](../gm-rulings.md).

## RN-082: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-082 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Okay, yeah. And I mean, one thing you should add to the process reviewer notes is that as with all things, while I do consider this to be suboptimal, like the current state of affairs is suboptimal from a user experience perspective, if it turns out that the costs of doing things differently are significant, then everything is about trade-offs, and it might be that what we are doing now is actually the best combination for my needs. So as an example, if we made this specific problem better by massively increasing the number of sub-agents that we use, but those sub-agents consume a lot more tokens and also do a worse job because they lack the context that the main session has, then I would not want that. Now, on the other hand, if the sub-agents take longer in wall clock time and use a very small marginal increase in the number of tokens that is below the threshold of something that I would notice or care about, and in exchange for that, the main session is available to me considerably more, then that is a good trade-off, even though neither one is strictly better than the other. So, this kind of thing is inherent to everything that the process reviewer needs to care about, but I felt that I should mention these specific sensibilities here to make sure that they are part of the notes in particular.
<!-- END SOURCE -->

## RN-083: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-083 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> How often does this happen and how much does it delay us in general? ... This seems like a good question to put to the process reviewer in the long run, regardless of what we are able to answer now. But I am also curious.
<!-- END SOURCE -->

## RN-084: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-084 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Well, it's the first case that we've noticed. We don't know whether it is the first case. I suspect this has happened a number of times before. And, yeah, I mean, it does seem like a good idea to maybe have some kind of hook or something that if a builder exceeds a certain amount of time active, or if its task looks like it's going to take more than a certain amount of time, or both, then I guess it can escalate that to you, and then you can make a determination about whether that is called for in this case or if that was something that just seems excessive given what we are trying to accomplish. Because it sounds like in this case, we probably don't need quite so many measurements, and when the task was created, then probably the plan reviewer just didn't think very hard about whether the juice was worth the squeeze, so to speak. And I mean, obviously, taking more measurements is good because having a larger sample size is always good, but that has to be weighed against other factors, like whether or not we are going to tie up an entire builder for hours. And in this case, it was probably exacerbated by the fact that it's not just taking up a builder, it's doing so many compiles that it's taking up a compiler slot. So, it probably made every other builder slower as well, if I had to guess, which seems like a different problem. And I don't think that we need a rule that, like, measurement tasks that involve running the compiler a lot need to be deprioritized or whatever, but those kinds of tasks probably do need to be given some extra scrutiny in a way that is both built into our tooling and part of the process reviewer. So, why don't we pass this along to the process reviewer? And other than that, I think you're right that this can just be in the shakedown's watch list rather than filed as a set of tooling improvements at this exact moment, even though I believe that we will want tooling improvements for this. But I'm happy to wait and let the process reviewer do that and make recommendations rather than treating that as something that we feel like we have to fix now or even file now.
<!-- END SOURCE -->

## RN-085: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-085 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> And it makes me nervous that we are once again falling into the trap of making a hook to address a problem that we saw, but then having that hook create a whole bunch of extra turns that eat up a lot of time and tokens. Is that what's happening here? If so, then in addition to trying to address it in some way, we should also pass this along to the process reviewer notes as yet another example of something that we keep falling victim to.
<!-- END SOURCE -->

## RN-086: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-086 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. And one thing that we can pass along as part of this set of notes, to the process reviewer notes, is that this is exactly the kind of thing that I would hope a checklist-based approach to creating new hooks would help with. Because what we're describing as having missed is the kind of thing that if there was an actual checkbox that had to be checked that always got created anytime we made a hook, then that means that whether or not we did a good job, we would not just forget to check that kind of thing, you know?
<!-- END SOURCE -->

## RN-087: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-087 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> I agree that the fix would be mostly a brief change in that case, but I do think that this is something that our tooling could probably help and even enforce. Like, if we found that this was enough of a problem to be worth it, and this is the kind of thing I would hope that a process reviewer would be able to measure and compare costs and benefits on, but, like, if we run coverage and then there are let's say 20 uncovered lines, and then we try to begin another coverage run, but we find that there were files with uncovered lines that have not changed since the last run, we could just immediately fail. We don't have to actually do the coverage run. We could just immediately exit and say, "No, the coverage is still bad because you have not even attempted to fix all of the missing coverage. So please try to fix all of the missing coverage, and then we will actually do this." And that seems like the kind of thing that could be executed relatively quickly, such that if the brief fails to direct the fix-up agent to do things correctly, then the tooling can further enforce it. I don't know that we need to make that change now. Like, we could start by just changing the brief and then pass this idea along to the process reviewer. But then if we do change the brief and find that this is an ongoing issue, even in advance of us making the process reviewer, then maybe that means that we will do it.
<!-- END SOURCE -->

## RN-088: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-088 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Okay. Well, for what it's worth, none of the other containers are active. So, we could probably just begin raising back up now instead of waiting. And I agree that the process reviewer should take a look at these times and thresholds, so we can pass that along. I mean, to be honest, it's probably already in the, like, 60-something notes that we've already left for it, but we might as well pass this along here, because even just having duplicates can be useful data to let it know what we were thinking about when designing it.
<!-- END SOURCE -->

## RN-089: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-089 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Your decision in that case is reasonable, but please pass this question off to the process reviewer notes, because it's the kind of thing that I would probably want a more thorough assessment of at a later date. Because there might be things that you and I are not considering right now about the early builder and what it saves versus what it gives up that a thorough process reviewer might think of. And even if our decision turns out to be correct after a thorough review, it's still a good exercise for the process reviewer once it exists.
<!-- END SOURCE -->

## RN-090: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-090 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-13.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Okay, that's fine. And I'm not gonna worry too much about these times, but... I had actually kind of expected that the fixes that we've already made were going to speed up this kind of thing. I'm not that worried because this is not impeding builders, and therefore it is not having a large effect on our throughput. So, this is the kind of thing that the process reviewer can take a look at once we build it.
<!-- END SOURCE -->

## RN-091: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-091 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> And then as for the hook, I think the current behavior is just not acceptable, and you should implement the real fix overnight. Because just constantly seeing that stop hook reporting a problem and forcing you to structure your output to end with a message formatted a certain way with the sched okay format is just not a good way to do this. It really has not been doing what we want it to in terms of implementing its functionality within an acceptable price. Now, I don't have any strong opinions about the particular way it should be implemented. Like, whether what you are saying the real fix is, is the actual best behavior or not, I don't know. But quite frankly, no hook should be erroring this much. And that, in and of itself, is a good note for the process reviewer, which is that, like, a hook that just errors constantly, even if it is correct to block whatever is happening, means that we are using a failed hook as a normal way of ensuring correctness, when in fact the failed hook should be the safety net that fires only occasionally. And that just doesn't seem to be what's happening here. So, I don't know. Maybe we do need to leave it for the process reviewer rather than fixing it overnight, just because I don't have a lot of confidence that whatever you do overnight would actually work. So yeah, I guess unless you feel supremely confident that you understand what the fix is and that it'll be totally great and you don't have any qualms about your ability to knock out something perfect overnight, then if, if that's the case, then great, do it. But otherwise, yeah, I guess we should probably just leave this one for the process reviewer now that I talk it out.
<!-- END SOURCE -->

## RN-092: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-092 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> I think that rather than just presuming that we should do this in a tooling task in 477, uh, let's actually just pass that question off to the process reviewer, because I genuinely do not know whether it is a problem for things to grow this large. And that's something that, rather than us trying to guess that it's a problem, I would like the process reviewer to formally investigate it as an open question. But in the meantime, I don't want to spend time implementing a fix for something that might not be a problem. So my preference this morning was to clean up those old s- old tasks for tidiness just out of an abundance of caution, but I don't know that I will care in the future if we take measurements and find that it's not an issue. And that's why I would prefer to not have an open task for it now. Thank you.
<!-- END SOURCE -->

## RN-093: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-093 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Out of curiosity, is it normal for spec reviews and these kinds of agents to take between 10 and 15 minutes to file a feature? We've done a whole lot of work, and so, uh, because of the size of what we're doing, it wouldn't surprise me if the answer is yes, and that that's a good thing. But this is probably yet another question for our process reviewer notes, where uh, filing new features is a thing that we do a lot. We've done it several hundred times already, and making sure that the process overall gets reviewed so that each piece justifies its time and tokens seems like a good idea. Uh I don't think we need to do anything now, because I don't see any obvious issues since these features that we have closed out were very large, and that probably affects the time that it's taking for these new features to be open. I would certainly consider it to be a problem if this amount of time was being spent on much simpler features than these. But in this case, I don't know that it's necessarily a problem. But that's something that the process reviewer can look at when the time comes.
<!-- END SOURCE -->

## RN-094: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-094 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> I am also a little curious about the small cleanups that you were talking about, which you say are either wording tweaks or test tweaks. This might itself be a question for the process reviewer, but do you think it's better for those to be separate tasks as opposed to just all one single task? Or do you think it might not even matter that much because our overhead on doing a single task is relatively low? What do you think?
<!-- END SOURCE -->
