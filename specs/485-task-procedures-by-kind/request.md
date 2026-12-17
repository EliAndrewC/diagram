# Feature 485: task procedures by kind - the GM's words

The proposal, 2026-12-12 (also kept in 483 request.md and as reviewer note RN-189):

> Okay. So, of that process, how much of it do we think is necessary in order to produce the results that we have gotten, where we have put a lot of effort into making sure that what we produce is what we want and is correct? So it makes sense that there's a lot of steps involved to make sure that what we're doing is correct. But... Like, as an example, what we are doing is a specific type of task that should already be well understood, and therefore, I would be a little surprised if the task itself needs our normal planning and plan review and validation, frankly. Like, because the validation is the specialized process that we've put in place for validating that our process decision write-up is correct. So, like, our usual procedures around doing an audit and pre-planning of a task before we start, or at the beginning as we start, and then separately at the end, doing like an audit or a review to make sure as part of our validation for landing on main that what we did is correct. Like, is that necessary? Does any of that actually help us? Because we already know what the procedure is, and that, like, planning and validation is its own separate thing, isn't it? So I actually wonder whether some of what you're describing indicates a fundamental flaw in our feature and task processes, where we have this one-size-fits-all thing that maybe only applies to certain types of tasks. Whereas for something like this, which is a process decision editing task, then there should be a different procedure. I would imagine that the same thing would apply to a research task as well, right? Before we move forward, I would like to know what you think about all of this and whether there is perhaps, rather than having our process be something like, well, we always have a plan review at the beginning, and then we always have the validation through a subagent that we did what we were supposed to at the end, if there should be some other more generalized notion of how there should always be a check at the beginning, which by default is the plan review, but could be a different thing for a different type of task. Like, each task defines, or each category of task defines its own thing that comes at the beginning. And then instead of the validation at the end, we have different categories of tasks having their own way of being closed out, which would be one way for an implementation task, one way for a tooling task, one way for a documentation task, one way for a research task, et cetera. What Do you think about all of that? I mean, your suggestions also seem good. And I think that all four of your suggestions for cutting time, in particular, seem good. So I do think that we should probably do those. But more generally, is there a way that we could fold your ideas into a broader approach for how we handle different types of tasks? Like, if this is a type of task that just has its own checklist that says, "As we go through the task, here's what we do one at a time," with specific instructions for avoiding some of the pitfalls that you're talking about, and the checklist says what kind of pre-planning it does and what kind of post-hoc validation it does, which for this type of task will be different than something like a Rust implementation task, then does that end up saving us a lot of time and tokens on stuff like this?

The measurement it answered (2026-12-12, the 483 T33 trial, 50.5 min of wall clock, from transcripts and the event log; phases overlapped - the quiz writer ran beside a fix round - so the minutes sum to about 53.7, and each share is of the 50.5): writing the decision's files 3.7 min (7%); reading sources 15.0 (30%); make quick, process-refs, builder-checks 8.6 (17%); idle after a reply had come 7.2 (14%); three plan reviews with decide, claims-triage and hand-in 6.6 (13%); the quiz 6.0 (12%); the session's gaps 4.0 (8%); process-format 2.6 (5%).

## Approval and order (2026-12-12)

> Yes, you should please file a new feature. Starting with the process decision conversion kind, and then I think that you can work on those other four cuts in parallel, I expect, while working on that feature to the point where process decision conversion is its own type of task. And then we will want to do other types of tasks, but after we have that type of task, then we could do the next step for process decisions where I think I would want a single decision trial before moving on to batches of five to see how this goes, because that will be a good test of this. How does that sound? Can you please proceed with that?

(the four cuts: 477 T407-T410, built in parallel; after the conversion kind lands, one more single-decision trial of the process-decision format (483), then batches of five)

## The GM on the existing task categories (2026-12-12)

> Something that also occurs to me is that I think we already have a notion of task categories, don't we? Because this came up when we were talking about this notion of a task resulting in follow-up tasks, and how different categories of things should have different defaults on how many follow-up tasks can result from it. And then separately, when doing post-hoc evaluation, we should have different thresholds for what we would consider to be anomalous or a problem in terms of the number of follow-up tasks, right? So, do you think that those categories map onto different types of procedures that we would have, or do we need to kind of slice and dice and group things differently than the initial pass that we did there? I bring it up because figuring out what the different categories are probably needs to be part of this new feature, even if we don't have to nail down the final list or groupings right away.

## The GM on nesting procedures under categories (2026-12-12)

> So while I think I agree that the categories and procedures are not one-to-one, I think that one should probably be a subset of the other. Like, if docs is a category, then it sounds as if docs as a category will have different procedures associated with different types of documentation tasks. Does that sound right to you? And the reason why I think it's worthwhile to have them grouped like that is that over time, there may be other things that they have in common, and if we explicitly have a relationship between these different types of categories, then that allows us to ask which types of, for example, documentation procedures tend to use the most tokens or result in the most follow-up tasks or take the most wall clock time or result in the most bugs, et cetera. Does that make sense to you? And it also could help us figure out when we need to re-categorize or split an existing category like speed into a different category or something. Or alternatively, when it would make sense to join two categories together, et cetera. Now, of course, I expect that a type of procedure could exist in multiple types of categories. Like, maybe there is a single type of procedure that is used in both the speed and structural categories. I don't know. And maybe at first that will be true because we just don't have a whole lot of different types of procedures because we have not actually developed the different types of checklists that they will use. And that as we go forward, they will deviate. But in general, how does that sound? Also, I keep seeing you describe this snag about file sizes going over limits and that that is, like, holding up our process, which sounds like something about our process is bugged if I just keep seeing different versions of that message pop up that are, like, delaying installing things and then costing us time and tokens. So I'm not totally sure what to do about that, but I am just observing this pattern that I am seeing.

> That's fine. Some of these tasks are relevant to the owner of the other account on the laptop, and so I may switch accounts partway through after keeping an eye on the usage because, as I think is documented in the hooks, this is a shared laptop, and so there are two people who use it. And then in some cases, we work on the same projects, and then in some cases, we have our own distinct projects. And so, because these are generalized process tasks that are intended to benefit both of them, then I will probably end up switching accounts partway through as we approach our cap. But in the meantime, please proceed with all of that, and I would like for you to prioritize the things that are blockers for our next trial of the process tasks. Are you able to do that? Like the process decision review. Like, I want to get to that as soon as possible in terms of task prioritization. So please make sure that the tasks are prioritized appropriately so that we are able to do that, which I believe is a supported thing that you are able to do, but let me know if that's a problem.

(the GM, 2026-12-12: 485's conversion kind and the next trial first; the run list of filed fixes after)

## 2026-12-15: a command that expands process rule citations (485 T53)

> We should be able to run a command line tool which takes a list of process rules like NO_POLLING.busy_waits and COORDINATOR_ONLY_ORCHESTRATES.main_session_alone and then prints: the title of the process decision; the rule summary bullet point from the process decision's CLAUDE.md; the explanation bullet point from the process decision's why.md - Thus avoiding this repetition while still allowing us to pull exactly the information we need without loading the entire file.

(the GM, 2026-12-15, as 485 T53's task line quotes him)

## 2026-12-15: a builder's comment-only change compiles nothing (485 T58)

> if we're only updating comments then we should probably not even have the builders recompile, since that can happen at the promotion phase

(the GM, 2026-12-15, as 485 T58's task line quotes him: the builder's checks skip the compile for a comment-only change, the promotion running them)

## 2026-12-15: the close-out run in a subagent (485 T56)

> Why am I seeing so much chatter in the main session? ... why is that not happening in a subagent?

(the GM, 2026-12-15, as 485 T56's line records it, cut where the line cuts it: a conversion's close-out run in one subagent)

## 2026-12-15: what a comment-only change costs a builder (485 T59)

> does it take 4 to 9 minutes for the Rust compiler to run on our codebase?! Like just for updating comment?!

(the GM, 2026-12-15, as 485 T59's line records it: the citation trials' make builder-checks times)

## 2026-12-15: citations drop the copied summary (485 T54)

On '<!-- PROCESS: NO_POLLING.busy_waits - A wait the harness tracks is not polled: ... -->':

> Do we really need the whole thing? As opposed to just <!-- PROCESS: NO_POLLING.busy_waits -->?

> Why do we need it in code though?

> it's the wrong level of detail

(the GM, 2026-12-15, as 485 T54's line records it, each piece between its ellipses)

## 2026-12-16, the GM (on the close-out cost measurement)

> scripting the close-out sequence since making things mechanical is almost always a win

(Answering the session's offer to script the close-out sequence in place of the close-out-cycle agent, whose own turns were 25% of five close-outs' cost.)

## 2026-12-16: the close-out's decision quiz (485 T130)

> So presumably we don't need the quiz going forward, so those token expenditures won't be a thing going forward.

(The GM at 05:00Z, on the close-out cost measurement's quiz share; added by 485 T130's builder from the session transcript.)

## 2026-12-16: the format review's rounds, measured; the changes and the next five

On the session's per-round measurement of 520 format findings and its proposals - `tested_behaviors_stated` made a mechanical check, the top content rules as pitfalls of the conversion kind's working checklist, rulings carried forward between runs, the three-run cap kept and measured again:

> Okay sure let's try doing all of that, and then after making all of these changes do 5 more process conversions with the new system and measure its token spend.  You can raise the soft cap to 65%

> and then I'll check in tomorrow morning when I wakeup to see how it went

(the GM, 2026-12-16 ~05:20Z)

## 2026-12-16: the format fix round as a task kind (485 T132)

> Okay, and the format fix thing you're filing fits into our general approach for different types of tasks getting different processes, right?

(The GM at 05:04Z, on the session's filing of the format fix round's apply step; added by 485 T132's closing half from the session transcript.)

## 2026-12-16: conversions one at a time until the process holds

On the second round's close-outs stopping at each fix round (485 T156, T157, T163, T166):

> Okay, so it sounds like after this trial is over we'll take a look but then should go 1 at a time until we have the process nailed down

(the GM, 2026-12-16 ~12:4xZ)

## 2026-12-16: finish the fix-ups, one trial close-out, then stop and talk

> Looks like you're making pretty good progress, so, um, I guess keep going with all these tasks and fix-ups, and then after you've made them, then I guess you're gonna do that one new trial conversion for the new system. And then after that, I want you to stop and talk to me about how it went, and then we'll talk together and then proceed. Sound good?

(the GM, 2026-12-16 ~14:0xZ: the session lands the close-out's fix-ups, then runs one conversion's close-out on the fixed system - 485 T138 - and stops to report before T139's and T140's close-outs)

## 2026-12-17: the one-at-a-time conversion trials, once the pre-talk run list is done

> So, if you do make it through all of these tasks that you currently still have waiting, then I would like for you to begin those one-at-a-time conversion trials that we talked about, which, if memory serves, has you doing a single conversion and then measuring how long it took and where the tokens went, and then if there's any obvious changes to make, and then repeating it, and so on. One at a time. And then we can check in when I get back and see where things are at, which again, might not even come up because I think that i- if you're not even done with the pre-queuing talk tasks, then maybe that won't even matter, and then I can decide at that time whether I still want you to do that with the next five conversions or stop and do that later, you know? But if you don't hear from me between now and when you are finished with the other still-waiting tasks, then I do want you to proceed with those one-at-a-time tasks, which I think we decided would do no more than five process decision conversions in that manner. Does that sound good to you?

(the GM, 2026-12-17 ~22:5xZ, leaving ~00:00Z until ~03:00-04:00Z; open then: 485 T138-T140, T136 and T137 done)
