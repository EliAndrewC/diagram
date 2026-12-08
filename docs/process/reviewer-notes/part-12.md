# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 12 of 15

Part 12 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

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
