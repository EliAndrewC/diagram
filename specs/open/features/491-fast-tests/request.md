# Feature 491 - request

The GM's words this feature comes from.

## 2026-12-16: test speed the primary focus, stopped by measurement

> Okay, good stuff. So going back to the tests and the question there, um, I guess I agree that we don't need to fully implement the most complete version of making our unit tests fast and getting, for example, every single unit test under one millisecond. Like, the diminishing returns on doing all of that now and putting other work on pause is probably disproportionate to the other things that we are also trying to accomplish. However, I do believe that making our tests faster is going to yield such enormous speed up on all of our ability to iterate on everything, that that should be our primary focus at the moment, because every single change that we make is essentially bottlenecked today on our tests being slow.  So with this in mind, your next steps do seem to be good and sensible, and measuring and refactoring the slowest modules first seems like a good idea. But I strongly suspect that we will get so much mileage out of doing the test refactor that we're talking about that we might need to spend a considerable amount of time on it, even at the expense of other priorities. But we'll see. And honestly, once we get the tests down to something that makes them less of a bottleneck, then that might be the point at which we can stop, which might mean that we only need to do 20% of the refactor in order to get 80% of the benefit, since that is often the case with these things. But we'll see, and that will be based on our measurements, presumably.

(the GM, 2026-12-16 ~18:3xZ)
## 2026-12-16: how fast a test should be

> Okay, so looking at those numbers, you mentioned that 100 milliseconds is the threshold for a fast test, but to be honest, if we're talking about compiled tests, then I think 100 milliseconds is pretty slow. That's only 10 tests per second. And so I would say that even 10 milliseconds should count as a slow test. Do you disagree with that? I mean, you're much closer to the implementation here, but like, I would hope actually that most of our tests would take under a millisecond. Does that seem like an unrealistic goal to you? I understand that our project is complicated and that not every test will be that quick, especially tests that are doing things like doing complicated map operations and such, but I don't know. I might even go so far as to say that like any test that takes above a millisecond should trigger some kind of like, even if it's just a one-time review when the test is first implemented, where we ask ourselves whether the test actually deserves to take that long or something. I'm not suggesting that you add in that kind of review right now, um, because I'm mostly just spitballing here, and this does seem like a good thing to pass along to our process reviewer notes so that this can be considered later in a more rigorous way. But can you just tell me in general what your thinking on this is? Because I strongly suspect that our tests could be made mostly 10 to 100 times faster while still accomplishing the same thing. But is that just magical thinking on my part? I'd really be curious to know what you think.

(the GM, 2026-12-16 ~17:5xZ, on 477 T624's spread)


## 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work

> Okay, so the other things which you're not filing as tasks, because they seem to be lower priority to you, I still would like to be captured somehow. Uh, maybe they just get captured for the process reviewer or something like that, because graph shape does seem important, and the dynamic trait at crate boundaries is the kind of thing that we probably want to keep an eye on or whatever. But I, I agree that these things are not all equally high priority, so. Um, yeah. And then I also agree that because tests are currently the bottleneck, we should focus on tests. But then as time goes on, compilation will be a larger percentage of the time that we spend, and then it makes more sense to focus on that. And I think that we want to get both tests and compilation under control before we move forward on other stuff, because that is the thing that is just slowing down our ability to iterate in general.

(the GM, 2026-12-16 ~18:2xZ)

## The measurement it starts from

477 T624 (docs/records/measurements/2026-12-16/test-speed/results.md): 9,507 Rust tests take 2,790 s serial; 541 at 1 s or more (1,814 s, 65%), 2,969 at 100 ms or more (2,665 s, 96%), 6,538 under 100 ms (125 s, about 19 ms each); the slow ones mostly git worlds - lane runner::run 325 tests at 1 s+ (1,048 s), land hand_in 113 (348 s), land file_staged 74 (371 s), lane snapshot 96 (343 s). 477 T622 already took the reviews crate from 482 s to 3.5 s.

## 2026-12-16: the stopping point is the GM's, and cheap wins come early

> To be clear, I will be checking in periodically to see how things are going, and we might stop before tests have stopped being the tier's bottleneck or the bottleneck of the process generally. Or we might wait until that has happened before we stop working on tests, 'cause it might make sense to work on other things first, because it's all about, like, trade-offs. And I would expect in particular that some of the other interventions that were suggested, some of which we are going to have to measure, might just be easier to update. Like, updating Rust and using a newer compiler might produce significant speed-ups and be really easy, because it might not require much in the way of code changes, such that that would be worth doing sooner, even earlier in the stage when that is not the bottleneck yet. But right now, the low-hanging fruit or the biggest intervention is clearly still the unit tests, because so many of those tests are so expensive.

(the GM, 2026-12-16 ~18:5xZ)

## 2026-12-16: optimization by what is built, and the knobs the reviewer tunes

> Something that occurs to me is that we might want different optimization levels for different stages of compilation. So, for example, if we are compiling in a builder, then we should probably just not need any optimization whatsoever because the builder is compiling a version that it and only it will ever run, right? Like, it's compiling something for its own limited testing, and that's it. Whereas hooks that are compiled on the develop branch are the actual hooks that we use in the project, which means that those benefit from more optimized compilation. However, the rest of the project itself is just going to get recompiled very, very shortly. So, the median number of times that most of the project will run after being compiled is, like, I don't know, one. So, optimizing for running efficiently doesn't really make sense there. However, when validating and moving something to main, that's when more optimization makes sense, potentially. I mean, that actually probably varies depending on whether we are actively developing everything or not, because, like, in the case of both develop and main, then when we are developing heavily, then whatever we compile for main almost always gets thrown out immediately before literally even being run because there's probably stuff in the validation queue already. So, we immediately begin throwing it away. So, in that case, like, if there are any active builders or anything in the promotion queue or anything that's promoting, basically, then I would expect that the correct amount of optimization to do for main is no optimization whatsoever, because we actually only care about how quick it compiles, not how quick it runs, right? But then for stuff on main, maybe in that case, if it's literally the last thing in the whole system that is in the process of landing, then and only then does that landing use optimized compilation. Does that make sense?

> Okay, that sounds good. And then, yeah, all of this should, like, go to our process reviewer notes since these are the kinds of numbers and settings and toggles that, in the long run, the process reviewer might experiment with tweaking or at least measure the efficacy of over time, you know?

(the GM, 2026-12-16 ~19:2xZ; also on RAM: "saving RAM is our biggest bottleneck ... any Rust changes which make compiling take less RAM would be huge" - 477 T655 measures each lever's peak memory and test builds apart from tool builds)

<!-- copied verbatim from specs/489-lane-builder-followups-2/request.md, the sections 491's plan D12 quotes -->
## 2026-12-16: measurement tasks rank right after showstoppers

> Related to these questions about what has already been worked and what hasn't, I know that we have some prioritization built into our scheduler such that, for example, tooling tasks and fixes come before project tasks. You know, like, we don't actually currently have any map work being scheduled because map work is on pause until we figure out our just build system and this whole process. But I know that in the meantime, there are certain types of things like critical bug fixes that jump to the front of the queue, so to speak. Is that right? And then, um, can you tell me where measurement tasks fall in that? Because I think that things designated as, like, showstopper bug fixes or, like, critical errors that we need to correct immediately should obviously always be in the front of the queue. But I think that I would want measurement tasks to happen as the next priority down, even in advance of other bug fixes or tooling tasks or process improvements, because the measurement tasks are often how we determine which fixes it is that will actually do a lot of good.

> So if that is not already how we do that prioritization, then I think I would like it to become that. Unless you know of some reason why that's a bad idea, in which case we can talk about it. Thank you.

(the GM, 2026-12-16 ~17:5xZ; today the policy ranks owed lane repairs, [detection], [blocking], then class perf by benefit, then class bugfix - measurement tasks have no class)

## 2026-12-16: big savings for little effort first, on principle

> For that matter, I think you are doing some additional measurements already, and if those measurements, once you reach those tasks, if you have not already, indicate that there are probably big savings with very little effort, then we actually should just prioritize that stuff sooner on general principle, because big savings for little effort is inherently a high-priority task, you know?

(the GM, 2026-12-16 ~19:0xZ - the policy then ranks perf work by measured saving per effort, not saving alone; a measurement's report prices each lever's saving and effort; a big-saving, small-effort lever is filed at once and ranked right after the measurement class)

> Yeah, that sounds good, and that also seems like something to pass along to the process reviewer because that is the kind of thing that the process reviewer should have as, like, a general rule or something. I mean, I think it might still be the case that when you make new rules like this, they don't get incorporated into process decisions because our process decisions are still in, like, a weird in-between state. So that's fine, but, like, in the long run, anytime we make a procedural change like this, then the relevant process decision would need to be updated or a new process decision created, et cetera.

(the GM, 2026-12-16 ~19:0xZ - RN-204: big saving for little effort first, as a general rule; and every procedure change lands with its process decision updated or created, the reviewer checking for ones that did not)

## 2026-12-16/17: the total of simultaneous compilers, and why the build work misfired

> Okay, so it sounds like we could potentially have a lot more builders running in parallel as long as we have a real way of managing the number of simultaneous Rust compiler invocations that are happening then. Like, instead of having to constantly bounce around with the number of builders that we allow, we could probably have a relatively constant high number that might even be higher than what we have now, but then be more aggressive about making sure that we're doing whatever kind of locking happens around the invocation of Rust compilers. Does that sound right to you?

(the GM, 2026-12-16 15:37Z)

> Okay, so like, I guess I'm still confused then. Why do we have a limit on the number of compilers per builder when the thing that we're trying to throttle is the total number of simultaneously running compilers? Like, if, if the issue with running out of memory is simultaneous compilers, then making it so that only a safe number of compilers are running at a time by doing just whatever locking we need to do seems like the obvious thing, which is what I thought we had implemented. But now it sounds like you're telling me we didn't implement that. We implemented something completely different. What am I missing here?

(the GM, 2026-12-17 ~05:2xZ)

> Okay, sounds good. Let's do that, I guess. But like, holy moly, this was quite a runaround, and I'm, like, not sure what I could have said or done differently in order to get you to build the obviously correct thing. So, we should pass this exchange to the process reviewer notes to make sure that whatever checklist we use in the future and whatever, like, review process we use, like, catches this kind of thing, because this was just such a misfire in terms of build improvements that, like... I guess I'm just trying to think through what could have been done differently to prevent us from wasting such a huge amount of time on such a catastrophically bad set of design choices when there was an obvious thing that I thought was the thing that I was explaining and directing you to do, which also then turns out to be the idiomatic way to do this in Rust. And so, I think that if we can eventually develop a better checklist for this kind of thing, then we'll just be in much better shape. So, I want this added to the process reviewer notes just so we can try to figure out how to avoid these kinds of mistakes in the future, you know?

(the GM, 2026-12-17 ~05:3xZ; RN-206; 477 T700 builds the token pool)

> Okay, that sounds good. So thank you for updating the note, but I should probably also hasten to clarify that... Implementing something that is technically in line with what I ask, like arguably implements the letter of my request but not the spirit of it, should not cause something to be counted as having fidelity with what I asked. Like, I mean, I don't know. If I asked for something to be compiled at a different stage in the process, and then it was rewritten from Rust to C++ and then compiled in C++ instead of Rust, then that would technically be in keeping with my brief, but obviously that wasn't what I meant. And so, I don't know whether this is a case where an adversarial subagent being asked to decide whether or not something met the spirit of the request or not would have flagged this, though I suppose that is measurable. Like, we could literally take my brief and then do that check, which I suspect the process reviewer will want to do if and when it ever picks this up later. But that probably does need to become part of this, in addition to the other stuff that you were saying, because just making an evaluation of whether or not an implementation technically has fidelity with my words is not the actual standard that we are trying to meet. The actual standard that we're trying to meet is, did we do the thing that was asked for and not a different thing that either doesn't even count as that or that technically counts as that, but in practice is just a different thing than was asked for. So go ahead and add that context to the notes that we are passing on to the process reviewer for this incident. Thank you.

(the GM, 2026-12-17 ~05:29Z; RN-206)

> Not only the compiler upgrade but those other options which might potentially save RAM as welll, since it sounds like saving RAM is our biggest bottleneck and therefore any Rust changes which make compiling take less RAM would be huge.  That alone might make "break up crates into smaller crates" a bigger intervention than it initially seems, now that I think about it.

(the GM, 2026-12-16 ~19:2xZ; 477 T655, T664, and the crate splits T703 and T704)

> Okay, so you'll be doing a smart version of the split then?  And not the one that makes our version the anti-pattern?  And also not the quadratic one?

(the GM, 2026-12-17 ~15:1xZ, after the sourced crate-size guidance - matklad's dependency-shape advice, the perf book's --timings test, cross-crate generics; 477 T703, T704, T737)

## 2026-12-21: a unit test over 10 ms, again (RN-223)

> Okay, and I wouldn't limit it to the slowest 20 because if the 21st slowest test was scanning the entire repo we want to optimize that too! this seems pretty high priority FWIW

> I think any test over 100ms probably needs to be rewritten and TBH any test above 10ms probably does too, don't you think? Why woulda Rust unit test needto be more than 1ms in most cases, without extremely special circumstances?

> Does our porject not already have project guidelines around this? I thought we'd discussed these exact 1ms / 10ms / 100ms thresaholds before.

(the GM, 2026-12-21, about 13:45-14:00Z, on 491 T24: the crates whose test runs take minutes)

## 2026-12-21: minutes for unit tests, and the low hanging fruit (491 T24)

> Because multiple **minutes** for Rust unit tests sounds kind of crazy TBH.

(the GM, 2026-12-21, 13:37Z)

> ok, but even if we don't have a check, you're looking at all the low hanging fruit of slow tests, definitely fixing anything over 100ms and probably anything over 10ms if that seems doable?

(the GM, 2026-12-21, 13:58Z, on 491 T24)

## 2026-12-21: no test takes gigabytes; heavy integration tests are one-offs (RN-225)

> Yikes. Yeah, I mean, like, we've been talking about time as a measure of, uh, tests, but, uh, obviously no test should be taking up multiple gigabytes of, uh, of space. I mean, that's not a unit test anyway. I mean, there might be certain types of integration tests that can only be run when taking up that much space, but those are certainly not the types of integration tests that should be running on builds or kind of at promotion or even on validation. You know, that should be like a one-off thing, right? I assume that our project guidelines and what have you distinguish between, like, unit tests and integration tests of that sort, but, uh, what do you think?

(the GM, 2026-12-21, about 15:10Z, on memguard's kill of 499 T25's builder's 4.7 GB `script` capture of a live `claude attach`)

## 2026-12-26: compiling moves out, the test work stops, 491 closes

The first answers whether compiling, the second half of "both tests and compilation under control", is this feature's work or its own:

> For 491 we can move compiling out of the feature into standalone tasks.

(the GM, 2026-12-26, about 8:35 AM ET)

The second answers the session's Q3: "can we stop reworking tests there?", "I'd say stop", "If you say yes, 491 can close." It was
put with these figures, both interim until the reading due 2026-12-28: test steps in the promotion checks went from 572 to 222 minutes
over two days, and compiling from 958 to 1,771. It said too that the last measurement and the leftover test work move out into
standalone tasks.

> and yes 491 can close in the manner you describe

(the GM, 2026-12-26, before 9 AM ET)
