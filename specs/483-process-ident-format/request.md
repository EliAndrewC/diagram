# 483 - the process ident directory's format

The GM's words, verbatim (dictated). Substitutions: none needed. The trailing "Um," and "Uh," fillers are kept as he said them.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 483's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-the-question-2026-12-07.md` (12938 bytes)
  - The question (2026-12-07)
  - The coordinating session's answer (checked by escalation-check: 3 KEEP, 1 REWRITE)
  - The direction he gave, and the filing (2026-12-07)
  - 483#0 / 483#2, answered (2026-12-07): the rule reaches the code that cites it
  - 482 folded in (2026-12-08)
  - The overnight pilot (2026-12-08)
  - The talk-through, recorded (2026-12-08)
- `request/02-the-gm-s-review-of-the-pilot-2026-12-09.md` (8727 bytes)
  - The GM's review of the pilot, 2026-12-09 (COORDINATOR_ONLY_ORCHESTRATES's CLAUDE.md)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## The GM's second review of the pilot, 2026-12-10 (history.md)

> In the reference history.md then something like this
>
> > Weighed: a builder task per doc tweak (477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in), the escape (it counts against the falsifier), or letting a small Edit of a .md doc through, filed onto staging by make file-staged. Taken: the small Edit, [...] Rejected: [...] Reopens: [...]
>
> should be a bulleted list with things like "Weighed" being bolded.
>
> And I don't see why "Measurement runs" is its own separate section within that document.  Shouldn't each measurement run be a `Measurements:` bulleted list within a previous section, since presumably each of them is tied to one of those entries?

> In the main CLAUDE.md it says "in its clone" which sounds like a reference to the old system of clones.  Other than that the reference CLAUDE.md looks good - when we eventually do the rewrite to the new format we should watch out for referneces to the old system of clones.

## The GM's second review of the pilot, 2026-12-10 (why.md, and named rules)

> Okay, I am now reading the why.md file.  One rule should be that we don't waste space repeating "always true" information, e.g.
>
> > The rule is a guard and not a note because the note failed: on 2026-11-28 the session wrote two spec amendments through ten review rounds and hand-landed five changes, then said it would stop, and nothing in the next session's context held it to that.
>
> That is just straightforwardly true of the project in general, why things are guards and not notes, and not specific to this rule, so we certainly don't need to capture the origin or history or whatever of this specific one.
>
> I also don't think that our file here should duplicate information in the history and in the refs file. So, for example this probably shouldn't be there:
>
> > Origin: 461 T129, widened by 461 T148, T255 and T260, 464 T84, 470 T13 and T102, and 477 T273. The guard's tests: tests/hooks/test-coordinator-hooks.sh.
>
> I'm ambivalent about all of the tasks and feature references in this document, because that seems duplicative of what is in the history file. Now, it doesn't really take up a lot of space, and so maybe it's good. I don't know. I'm curious what you think about that.
>
> I'm also slightly worried about the way that items are cross-referenced with letters. So you've got A, B, C, D, E, F, G, and H, which are in the main CLAUDE.md, and then they are referenced here. So I like the idea of that, like of having cross-referenced things, because it's a really good way to save space and whatnot. But I'm slightly nervous that these things will get out of sync if stuff gets rewritten. But maybe if the rule that we follow, and if this rule is enforced by checklists, is that we only ever add items and we don't insert them, then that won't be a concern. Though I would imagine that things could get deleted, and then in that case it would be weird because you'd have a gap. And so I wonder if it makes sense, just as process decisions themselves have idents, which are uppercased, then I wonder if it makes sense to have lowercased entries. Like, these entries are not decisions, but actually rules. So maybe a lowercased ident would be something like a rule. So for example:
>
> `COORDINATOR_ONLY_ORCHESTRATES` is a process decision, and its CLAUDE.md currently lists this for its (a):
> ```
> - (a) write of a spec.md or plan.md;
> ```
> So I think this could instead be something like
> ```
> - `spec_and_plan_writes`: write of a spec.md or plan.md;
> ```
> So then `COORDINATOR_ONLY_ORCHESTRATES` is the name of the "process decision" and `spec_and_plan_writes` is the name of the rule within that process decision. Process decision names must be globally unique, but I'm a little on the fence about whether that uniqueness should apply to rules as well. My inclination is that rule names should not be unique, and that if we need to refer to a rule outside of a file which is entirely devoted to a single process decision, then we can refer to it in a form like `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`. But even then, we probably don't need to do that unless there is another rule that happens to have the same name. And in that way, we can maintain references to both our process decision and to individual rules within a process decision, because both things seem useful to maintain references to, both in code comments that get parsed by our static tools and in our refs files that are mechanically assembled and mechanically checked, and that kind of thing.
>
> What do you think about that?

> Okay, yes, I agree with your note about always being the full version outside a decision's own files.

(the GM, 2026-12-10, on the session's answer: rule names unique within their decision, bare only inside that decision's own files, `DECISION.rule` everywhere else)

> Okay, I'm about to leave for work, but do you feel like you are able to take the proposed edits that I have suggested to our reference process decision and then while I am gone rewrite it and update the proposal so that when I get home we can see whether or not I am happy with the way that it looks and thus want you to proceed with rewriting the other $100 and some process decisions to use the same format?

(the GM, 2026-12-10: revise the pilot from the second review's notes; the roll-out still waits on his reading of it)

> Okay, those numbers seem acceptable for now. I feel like there are other things we could do to optimize, but it seems likewe've plucked the low-hanging fruit.
>
> So for this in the pilot:
>
> > Escape, a reason of two words, recorded: COORDINATOR_EDIT_OK for spec_and_plan_writes, code_writes, other_writes, log_scripts and unbriefed_edits, and BUILDER_BRIEF_OK in the dispatch for unbriefed_edits; CARRY_HERE_OK for carries; SCRATCH_READ_OK for scratchpad_reads.
>
> Are COORDINATOR_EDIT_OK and BUILDER_BRIEF_OK and CARRY_HERE_OK the names of other process decisions? If not then why are they capitalized as if they were?

(the GM, 2026-12-11, reviewing the pilot)

> Okay, so the you're saying the tool enforcement will happen at the same time as the rest of the rollout?

> Okay, so reviewing the content more, this gives me pause:
>
> > Reopens: the escapes used as routine (three in a day, a GUESS threshold, docs/process/audits/coordinator-guard.md), or an amendment by the agent taking more review rounds than the session's own (a median above five a week, a GUESS).
>
> Surely this kind of threshold should be about the percentage of tasks rather than the number of hours or calendar days.
>
> Another question about why.md:
>
> > The main session alone, and only where a builder pool stands. A subagent is who the work goes to, and a session with no builders has nobody to hand it to. The hook tells the main session by the payload's missing agent_id, as the pool-idle and context-cap guards do; the gate's carry cannot, which is why carries is the hook's and not the carry's.
>
> Why does that not have a rule ident like `main_session_alone`?  I would expect that paragraph to be reflected in our implementation e.g. by having subagents not execute the same hooks (or by having the relevant hooks exit immediately when run by a subagent instead of the main session).  Is that not what happens?  If not then that seems like a problem.  If so then should there not be a rule ident to reflect that behavior?

(the GM, 2026-12-11, reviewing the pilot)

> Okay, and do we have adversarial subagent reviews for all of these standards and sensibilities I've been laying out so that when we do our editing pass or create new process decisions in the future, something will be checking whether we did things correctly?

(the GM, 2026-12-11; answered: not yet - filed as T14, before the roll-out)

> okay and presumably these should also get rule idents?
>
> > An Edit's escape is a permit, not a token. The Edit and Write tools carry no command, so a reason stated in any Bash command opens a ten-minute permit (PERMIT_SECONDS, a GUESS) rather than a token in the edited text, which would stand in the file. CARRY_HERE_OK and COORDINATOR_EDIT_OK do not cover each other, so a carry's conflict repair states both; a mention of either token opens nothing.
>
> > A git write's files are judged as an Edit's, all git forms or none. A guard that sees some git writes and not others reads as one that sees them all. What it still cannot see is a write a program makes inside itself, whose paths no word of the command names (make and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync): seeing them means running the program's logic in the hook on every call.
>
> ?

(the GM, 2026-12-11, reviewing the pilot's why.md)

> My main concern about history.md is that it's fairly terse.  Which is good in the sense that it doesn't waste space or tokens.  But that's only good if future sessions are able to learn what they need.  How would we test whether they are, do you think?  Spin up a subagent and ask it to answer questions we believe are answerable by understanding the history file?  Something else?

(the GM, 2026-12-11, reviewing the pilot's history.md)

> Okay, can you make the suggested edits to the reference process decision then do the pre-rollout tasks now so we can decide whether we're good to proceed with the rollout?

(the GM, 2026-12-11: revise the pilot from his third review, then the pre-roll-out tasks - T14, T15, T16, T13 folded into T14 - before the roll-out decision)

> I'm concerned about the token cost of the sampling on the rollout for the history quiz - how many were you thinking?  Like 5%?

(the GM, 2026-12-11; answered: 5 idents chosen by criteria, the full-source control on the pilot only, questions from cheap sources first)

> yes you may add that to the list

(the GM, 2026-12-11, answering 483#3: process-format added to the agents dispatched without asking; the wave jobs wait on his roll-out decision)

> Okay, sounds good. I'm going to sleep, but hopefully when I get back in the morning, then you'll have done all of this and I'll be able to make a decision about moving forward after looking at the latest reference process decision. Thanks.

> Wouldn't we want to make edits until our quiz was answered correctly with all 14 questions "right" or at least none confidently wrong?  I'm also not sure what you mean by "the history quiz", i.e. the goal is to have a quiz which determines whether or not our process decision conveys enough information about the process decision and its associated rules to not be misunderstood.  Wbat kind of questions were you asking and then what did you do about the wrong answers?
>
> I agree that quizzing without the full source is good, but I'm worried that we've basically found that we've not captured nearly enouhg and need to ensure we know what to capture to make this good in the future before doing the roll out.
>
> The process-format not converging is also concerning - flagging due to "nitpicks" is one thing, but how much "new ground" was it finding after the first round or two?  I do agree we want it to be part of the wave when we do it, and part of making new process decisions, etc so it definitely should  join the wave jobs when we eventuallt do the roll out.

(the GM, 2026-12-12: process-format joins the wave jobs at the roll-out)

> For refs.json how efficienct would it be to do either of the approaches you're suggesting?  Like recompuiting over 100 of them on every lane landing sounds like potentially a big deal.  Is it?
>
> And yes please do those new tasks now that you've identified as needing to happen before the roll out.

(the GM, 2026-12-12: the pre-roll-out tasks - close the quiz's Q7 and Q10 gaps; a comprehension quiz with scenario questions on the rules, renamed from the history quiz; the three capture rules written down; process-format's new ground measured and its stopping rule)

> I think it is worth the complexity to only do it for decisions naming files changed in the batch, because we need to get that validation time down eventually, and part of that is not making it unnecessarily worse. Let's regenerate at landing with the efficiency - please add that as a task. I guess that has to go after the roll-out though, since the files in question don't exist yet.

(the GM, 2026-12-12: answers 483 T09 - refs.json regenerated at landing, only for the idents whose naming files the batch changed)

> Also, do your findings suggest that a quiz is necessary literally every time?  If we had so many findings from the quizzes, then that implies it is NOT safe to consider a process decision done without a quiz, unless the lessons learned from the quizzes have explained the generalized rules we need to follow in order to do things right next time.  Though even then it sounds like we don't need a sample per se - before the rollout we should convert 1 more process decision, apply our new rewrites to it, including all of the generalized lessons we believe should let someone pass a quiz, then see if it worked by measuring whether the quiz was passed.  Certainly we shoujld do some version of that before the rollout, right?

(the GM, 2026-12-12: the validation trial before the roll-out - one more decision converted by the written rules alone, then quizzed; filed as 483 T33)

> Okay, so going back to the findings from our quiz, what general lessons learned about how to write process decisions did we capture, and are they integrated into the general procedures for writing a process decision or the adversarial subagent reviews which validate it?

(the GM, 2026-12-12; answered: not yet integrated - T29 writes them; the session adds a fourth lesson (a rule's scope and its reason), the reviewer's bundle carrying each entry's named source so drift is checkable, and a mechanical check that every task citing a rule has its history entry)

## The GM on the spec-cycle's round time (2026-12-12)

> why does each round take 10-12 minutes?  Can we add this to the process reviewer notes?

> I don't think we should do the rollout yet, but based on what you're saying, why don't we fix the other problems? You know, tighten the vaguely worded rules and add process format to the wave jobs, like I asked, which I thought you were already going to have done, but... You know, you could do that first. And then instead of doing the rollout, let's do it on one additional process decision and see how it goes. I think I'm okay iterating one at a time until we feel like we're happy with the results, and then maybe if we think we're happy, we could try doing five at a time, and then stopping after each one, and then just making sure things work before we roll out to over 100 process decision directories, you know?

(the GM, 2026-12-12: no roll-out yet; process-format into the wave jobs now; the pilot's loose rule lines and the four vague standards fixed; then one more decision at a time, then batches of five with a stop after each, before the roll-out)

> And these things should be worked now, but they don't need to hold up the the pre-launch, pre-rollout testing that we're doing. So you should, like, move on and still do the next trial with the one additional process decision, even if you aren't done with these tasks yet, as long as you're done with the other tasks that are prerequisites for that.

(the GM, 2026-12-12: 483 T40 goes out once its prerequisites T38 and T39 are in, not waiting on 477 T397-T399)

> Okay. That seems like we're trending positive, but if the grader found four things that we should fix, then are we still leaning towards finding ourselves in a situation in which we just have to run one of these tests every time? Like, that's part of the review process, you know?  Or do we feel like with a few more iterations, we could have the instructions for how to write this, and then the existing review process tweaked enough to produce process decision documents which do not need to be tested and graded in this way? Because I'm kind of on the fence, and I'm not sure. What do you think?

> Okay, sounds good. Let's give that a try, and then we can see whether that cheaper process works on the next trial that we do. And if it seems like it does, as evaluated by a single quiz, then we're in good shape. And if it seems like it does not, then we can reevaluate. So I guess go ahead and give that a try, and let me know how that next trial goes on one additional process decision, and then we can go from there. Sound good?

(the GM, 2026-12-12: the test-derived scenario check in process-format, tried on the next trial (483 T40's decision) and evaluated by one decision quiz)

## The GM on one procedure for every kind of task (2026-12-12)

> Okay. So, of that process, how much of it do we think is necessary in order to produce the results that we have gotten, where we have put a lot of effort into making sure that what we produce is what we want and is correct? So it makes sense that there's a lot of steps involved to make sure that what we're doing is correct. But... Like, as an example, what we are doing is a specific type of task that should already be well understood, and therefore, I would be a little surprised if the task itself needs our normal planning and plan review and validation, frankly. Like, because the validation is the specialized process that we've put in place for validating that our process decision write-up is correct. So, like, our usual procedures around doing an audit and pre-planning of a task before we start, or at the beginning as we start, and then separately at the end, doing like an audit or a review to make sure as part of our validation for landing on main that what we did is correct. Like, is that necessary? Does any of that actually help us? Because we already know what the procedure is, and that, like, planning and validation is its own separate thing, isn't it? So I actually wonder whether some of what you're describing indicates a fundamental flaw in our feature and task processes, where we have this one-size-fits-all thing that maybe only applies to certain types of tasks. Whereas for something like this, which is a process decision editing task, then there should be a different procedure. I would imagine that the same thing would apply to a research task as well, right? Before we move forward, I would like to know what you think about all of this and whether there is perhaps, rather than having our process be something like, well, we always have a plan review at the beginning, and then we always have the validation through a subagent that we did what we were supposed to at the end, if there should be some other more generalized notion of how there should always be a check at the beginning, which by default is the plan review, but could be a different thing for a different type of task. Like, each task defines, or each category of task defines its own thing that comes at the beginning. And then instead of the validation at the end, we have different categories of tasks having their own way of being closed out, which would be one way for an implementation task, one way for a tooling task, one way for a documentation task, one way for a research task, et cetera. What Do you think about all of that? I mean, your suggestions also seem good. And I think that all four of your suggestions for cutting time, in particular, seem good. So I do think that we should probably do those. But more generally, is there a way that we could fold your ideas into a broader approach for how we handle different types of tasks? Like, if this is a type of task that just has its own checklist that says, "As we go through the task, here's what we do one at a time," with specific instructions for avoiding some of the pitfalls that you're talking about, and the checklist says what kind of pre-planning it does and what kind of post-hoc validation it does, which for this type of task will be different than something like a Rust implementation task, then does that end up saving us a lot of time and tokens on stuff like this?

> Yes, you should please file a new feature. Starting with the process decision conversion kind, and then I think that you can work on those other four cuts in parallel, I expect, while working on that feature to the point where process decision conversion is its own type of task. And then we will want to do other types of tasks, but after we have that type of task, then we could do the next step for process decisions where I think I would want a single decision trial before moving on to batches of five to see how this goes, because that will be a good test of this. How does that sound? Can you please proceed with that?

(the GM, 2026-12-12, answering 483#4 and #5: feature 485 filed; after its conversion kind lands, one more single-decision trial, then batches of five)
