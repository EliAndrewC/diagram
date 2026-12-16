# The GM's request

Filed 2026-12-06, when the session reported on the features it had been working.

The GM, 2026-12-06 (verbatim):

> after the current validation action completes, then please give me a overview of which of the features that we have been working are closed and which of them we should make sure to close out now. Because I know that oftentimes when a feature grows very large, then some of its files get large enough that they end up being very token inefficient because later agents end up reading things that contain a lot of details that are no longer relevant. And if we're talking about task number 278, then I expect that feature 468 probably has a bunch of stuff and that it and possibly a few other features can be closed and their remaining work moved into new features that will not have this problem. And actually, that's something that you could look at right now, even before the validation lands.

The session's answer between them (2026-12-06, measured): 468 278/281 (live tasks.md 4.6K, plan.md 15.5K; archives about 1.3 MB), 470 165/167 (2K, 6K), 463 192/195 (live tasks.md 39K, plan.md 105K), 449 431/435 (31K, 113K, the port paused for the T437 talk). Builders are refused the archives and get one plan section at a time; plan reviews and spec-fidelity read a live plan.md whole, so the reading cost sits in 463 and 449. It proposed 468#2 (a follow-ups feature taking 470 T86 and 468's later findings, 470 closing now and 468 once T279 and T280 land) and 463#2 (step 11 as its own feature, 463 closing).

and, on that answer:

> Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449. And that means we can make step 11 its own feature with a fresh... Small plan.

So 477 receives feature 470's open T86 and whatever of feature 468 is open when it closes (T280 if not landed by then), each with its plan section and a pointer from its old box, none dropped; review findings on 468's and 470's changes from then on are filed here; 468 and 470 close.

The GM, the same message, on features left with no open work (verbatim):

> Also, you mentioned that there were six features with no open tasks. So does that mean that we have a tooling deficiency in which features are not getting closed out when their tasks are all done? Or I guess even looked at to see if their tasks are all done? That seems like something that maybe should happen automatically in the tooling. Like if the last task is clicked and checked off or whatever, then that automatically causes someone to look at it and see whether that means that the feature is done, and then close it out if it is. I don't know if that would be you as the orchestrator or if that would be a different subagent, but is that something that we are missing that we need?

The GM, 2026-12-06 14:51 UTC (verbatim, the coordinating session's transcript), on features 385, 413, 431, 450 and 453, whose only open box was the GM review:

> Do those five features have actual questions which are waiting for my review? Or is it just that there was, at some point, something escalated as needing my review, but when you look at it now, it seems obvious that I don't actually need to be asked?

The session answered that none had a row waiting and that such a feature would close itself (T04); he did not object.

This feature was asked for by the GM, so it is approved by the asking (the GM 2026-10-18: *"you should treat features that I have asked to be filed as automatic approval, and therefore you should not ask in the future"*).

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 477's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-08-a-task-s-box-ticks-when-it.md` (16828 bytes)
  - 2026-12-08 - a task's box ticks when it reaches develop
  - The GM, 2026-12-09 ~10:3Z (after asking what the overnight 7.5 hours of 477 work consisted of)
  - The GM, 2026-12-09 ~11:0Z (after a three-line CLAUDE.md note was filed as its own builder task, 477 T272)
  - The GM on a process design made without review (2026-12-12)
  - The GM on what catches a stopped coordinator (2026-12-12)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-12: a priority the tools carry (477 T436)

The GM, asked directly:

> when I ask for something to be prioritized that's not something our tooling supports, i.e. you need to remember to do something about it?

## 2026-12-15: one kind of test, one comment form (477 T574, T576)

> Also, what are our doctests, exactly?  Should they exist?  Should our Clippy tests/checks exist? If those are providing real benefit then that's one thing, but if there's a class of test we have which adds complexity to the project which could instead be converted to a regular test then we should surely just do that, right?!
>
> To be clear, I'm not advocating for this rewrite so much as I'm trying to make sure the logic is valid.  So far you're telling me:
> - we have two types of tests: the main type and the one-off type we use for only 34 tests out of thousands
> - our tools would have to change a `//!` parser/check to a `//`
> - something about Clippy though I'm not sure what that is
>
> In general, there are big costs over time to having multiple ways of doing things in a project.  Sometimes there are even bigger benefits - sometimes not.  I'm just trying to figure out which is at play here.

> Okay, so what are your recommended adjustments?  I agree we should keep linting, especially since the linter (I believe) applies the fixes automatically. And if the //! parsers are a real cost then is it really no worth a small one-time cost to get rid of them?

> Sounsd good please do all 3 of those.  And don't hold off on any of them

(2026-12-15. "All 3 of those": the session's three adjustments - remove the doc-test step that runs no doctest (the 34 fences were 17 `text` blocks, so there were none; 477 T574), keep clippy, and one comment form, plain `//` everywhere (477 T576).)

## 2026-12-15: what causes our merge conflicts (477 T577)

> look at whatever things are our biggest source of merge conflicts and fix it, because I keep seeing that come up constantly and it's obviously costing a lot of time, turns, and tokens

> You should not be considering the last week because we made huge changes just yesterday! But everything from overnight and throughout the day today. Maybe do this task last to get more good data

(2026-12-15, as 477 T577's task line quotes them.)

## 2026-12-16: a stall nothing woke the session on (477 T617)

> will that detect things like "validation: 13 queued" with nothing happening?

(2026-12-16 ~13:1xZ, on the watchdog's wakes, as 477 T617's task line quotes them.)

## 2026-12-16: promotion's time, and a reviewer that watches for an emerging bottleneck

On the session's estimate that a fix takes 20-40 minutes from staging to develop:

> Whoa. So, this is actually a different problem then. It sounds like you're telling me that it takes between 20 to 40 minutes for things to go from staging to develop? I mean, we have designed this pipeline so that builders are meant to be fast, the promotion is allowed to be a little bit slower because we still need the correctness checks, and then the really slow stuff that we still consider to be worth doing runs in the validation. But you're saying that just the promotion is between 20 and 40 minutes? 40 minutes to run our correctness checks? What the heck? I think that that's a way bigger issue than the trial stuff that we're doing. How the heck did that happen? That didn't used to take that long, did it? Did this just become increasingly heavy over time without us noticing? Do we have, like, a bunch of unit tests that take forever or something? How does that time break down? That's crazy.

> Incidentally, we should probably add this to our process reviewer notes, because this is exactly the kind of thing that I would want a process reviewer to be periodically looking at and seeing whether or not our entire system has slowed to a crawl because a bottleneck has emerged without any individual task paying attention to it, you know?

(the GM, 2026-12-16 ~14:5xZ)

## 2026-12-16: a check on slow tests, and the reviewer watching test time

On the reviews crate's tests going from about 0.15 to about 8.1 minutes a tier run on 2026-12-12 (477 T622):

> Okay. Um, I think we have some kind of checks that are automated to test whether any individual unit test ends up taking a long time, don't we? Or is that something that I'm misremembering, and therefore it didn't catch this because it doesn't exist? Or is this a case where, like, there are just a whole bunch of tests, and so the number of tests somehow made it take this long? Like, what actually is making it take that long? And, uh, I think as we go and figure this out, you should add it to the process reviewer notes, just so that we know that it's the kind of thing that the process reviewer will eventually be able to handle.

(the GM, 2026-12-16 ~15:1xZ)

## 2026-12-16: test speed - how many tests take a second, and tiers of tests

> Gotcha. Um, and I guess it's good that we have a check to see if any single test passes 60 seconds, but 60 seconds is a lot. I mean, if a test took like 51 seconds, I would still consider that unacceptable. Frankly, if we're talking about Rust, which we've chosen because it's fast, then I would think that any single test taking even one second seems questionable. How many tests do we have that take a full second to run? Like, even saying one second is generous, to be clear. I mean, I understand that there might be some tests that are doing really complicated stuff that involves invoking external commands or maybe even running Git actions or something, although I wouldn't think that we would want to run those very often. That might be the kind of thing we do during validation. And this makes me think that maybe there should be like tiers of tests where, frankly, if a unit test that we run during promotion takes even like 10 milliseconds, then that's an awful lot of time, isn't it? I guess where it gets weird is that like CPU contention and whatnot can make the amount of time variable, so I don't know if that's like something that we want to hit a hard cap on. And then now that I'm thinking out loud, I don't know that there are actually types of tests that we only run at validation, and I think it's more that the promotion gate just runs a portion of the tests based on what was modified or something, and that's why we have it end up being faster. But in general, yeah, like test speed is going to be one of the biggest limiting factors on how quickly we can iterate and develop. And like a 60-second threshold is just like nuts in terms of if a bunch of things take 59 seconds, then we're screwed, you know? If even one thing takes 59 seconds, that adds a huge bottleneck to our entire system. So like, I don't know. I mean, what are our tests doing that actually should require this kind of time? Like, honestly, what are our tests doing that even require a unit test to take 100 milliseconds, much less 10 milliseconds? Let's go ahead and raise the soft cap to 100% for today, because I really want to get to the bottom of this, and this seems more important than just about anything. Or actually, no, I'm sorry. Uh, let's raise the soft cap to 90%, not 100%, because I did just think of a few things I want to save some usage for. But yeah, I don't know. This seems like something we need to get to the bottom of ASAP.

(the GM, 2026-12-16 ~15:0xZ)

## 2026-12-16: unit tests apart from end-to-end tests; hook tests chosen by what changed

> Okay. And I mean, I guess let's say that the answer ends up being that our tests are slow because we're just doing a lot of stuff with Git. Now, in some cases, it does make sense to have, like, an end-to-end test that actually uses Git. But I think that it probably makes sense to distinguish that kind of integration test or end-to-end test from what we would think of as a unit test. Like, we can achieve 100% code coverage through mocking or whatever the Rust equivalent is. I don't know what they call it. And that would make all of our Rust tests very fast. And then I think that kind of end-to-end stuff could either go in the validation queue, like we, we do that when validating but not when promoting. Or I guess in the case of some of our hooks, we might want to do the real Git actions because in some cases, the hooks might not be meaningfully tested otherwise. And the trick is always to decide when you're doing so much mocking that your tests no longer actually prove the correctness of your code, and when the mocking is okay because you validated all of the branch logic and the single end-to-end test or whatever proves things, you know? And that can be a tough call, especially since we run our hooks and other tools off of the develop branch, not off of main. So, the tests that really need to happen in order for us to have confidence might need to be a little bit slower. Though, again, I think that probably only applies to, like, our hooks and stuff. And are we being smart and only running the tests for, like, the specific hooks that change when we, like, change a hook and stuff? I mean, I think that seems like where I want to focus because just if it takes this long to do our testing, then something has gone really fundamentally wrong.

(the GM, 2026-12-16 ~15:1xZ)

## 2026-12-16: fast tests by default, enforced when a test is written

> And in general, I'm hoping that that's something in the long run our process reviewer can keep an eye on, not only to review in a post-talk way, but so that when we add new tests, then there's like a checklist and some like sanity checks that get applied by the builders who are doing it and stuff like that, that... Make it so that, like, we end up doing the smart thing by default and in an enforced way.

(the GM, 2026-12-16 ~15:2xZ)

## 2026-12-16: a gap found by hand is filed, and worked at once

> Also, every time you run into one of these issues where, like, something gets deadlocked and then we didn't catch it in an automated way, is that something that a task gets filed for to, like, catch next time automatically? And then that task gets, like, immediately worked, or at least immediately added to the queue of tasks that we are actively working now? I just want to make sure.

(the GM, 2026-12-16 ~15:3xZ)

## 2026-12-16: the Stop hooks slow again

> It looks like the stop hooks are taking a long time to run right now. That's another thing that we've had problems with in the past, and then every time I go for, like, a week without paying attention to it, it goes back to taking a really long time for the stop hooks to run. What are the stop hooks doing, and what's taking so long?

(the GM, 2026-12-16 ~15:3xZ)

## 2026-12-16: compiles limited by count, not by an instant memory reading (477 T621)

> if the number of compilers is the issue, why wouldn't we just say that there can't be more than a certain number of compilers running at a time ... which I thought we were already doing

(the GM, 2026-12-16 ~14:3xZ, as 477 T621's task line quotes him)

## 2026-12-16: the builder count raised step by step once compiles are bounded

> Sure, that's fine, but like weekly usage is something that I manage with my soft cap. So, that's not something that we should be having our number of simultaneous builders gating on, because I'm not worried about what if we get so much done so quickly that I run out of usage sooner. I mean, burning through usage is bad if we are doing it inefficiently, but if we're burning through usage because we are being efficient, then that's great. And then, of course, I understand that my time, focus, and attention personally for reviewing things will often be the bottleneck, but that's going to be true no matter what system we have, so. Yeah, let's do that. And I do accept your suggestion that we probably should have a task or, I don't know, maybe it's probably not even a task per se. It's probably like you as the orchestrator might be raising the builder cap one at a time as you monitor what the numbers seem to be doing and what seems to be safe and effective. And then you're right that in the long run, that is something that the process reviewer should handle.

(the GM, 2026-12-16 ~15:4xZ, on 477 T628/T631: compiles bounded in rustc, the builder count by non-compile memory)

## 2026-12-16: the per-turn scheduler demand (SCHED_OK) - should it exist?

On the pool-idle Stop guard's demand that the session brief the policy's pick or write `SCHED_OK: <N TN> <why>`:

> So, I understand that there is a hook that is kind of forcing you to say more messages that talk about whether the scheduler is okay, but that looks like a very outdated design to me that we probably want to stop doing, right? Because we currently have other mechanisms by which we detect whether or not things are stalled, whether or not the scheduler is doing all right. And that is the kind of thing that happens both through automated tooling and through, I think, like a periodic timer. You know, like we run something every hour that just kind of checks, checks on the general state of the system, and then I think there's also something that runs every 20 minutes to kind of check for things being stalled. And both of those are just much, much cheaper than having every single message checked to see whether or not you emitted a specific, like, scheduler is okay status, which is adding time, turns, and tokens to, like, everything. So, is any of that even something that we should be doing anymore? This is also, incidentally, the kind of thing I would want the process reviewer to evaluate, you know? Like, my previous note for the process reviewer had to do with, like, evaluating the amount of time that the hooks take, but this is a broader question about, like, is this a type of hook that should exist? Is it serving a purpose? And that is a different kind of question that we would want a review of something like this to be able to take into account.

(the GM, 2026-12-16 ~15:5xZ)

## 2026-12-16: one file per task, and task numbers unique by a lock (477 T589)

> Yeah, that sounds good. I like that. And yeah, like you say, uh, if you can just make sure that the task numbers are themselves unique because there's some locking around picking them, then we get the best of both worlds. Sounds good to me. Thanks.

(the GM, 2026-12-16 ~16:4xZ, accepting T589's shape: each task's plan section, review record and queue entry its own file; T<n> drawn from one locked counter in the shared git directory, unique at filing, never renumbered)

## 2026-12-16: why the session intervenes so much

> I see that you keep having to resume things by hand. And it looks like you are filing a task to fix whatever is wrong that caused that. But why are you having to, like, free trees manually, and, like, why did task 625 get stuck, and why are you having to intervene so much? I mean, I guess maybe the answer is just generally that our tooling is still kind of brittle and buggy, and we are in the process of fixing it, but it's slow going, and it's slow going in part because we're continuing to make adjustments and figure out how this should all even work. And that necessarily means that at any given time, we're just finding new stuff that's broken. Is that right? But, like, nothing is fundamentally wrong, and it looks to us right now like it's just a lot of little bugs that you're noticing as the orchestrator and then stepping in to handle while you file tasks to fix them for the future. Is that what's happening? I just want to make sure.

(the GM, 2026-12-16 ~17:2xZ)
