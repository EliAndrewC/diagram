# Request: lane and builder follow-ups, fifteenth feature - 523's overflow

523 reached 99 task ids by 2026-12-24, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for opening it, and this file holds none. Those its opening rests on stand where they were recorded, uncopied:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, 489's part
  `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: overflow features need no new
  approval", the words `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` applies;
- on the work itself, `specs/523-lane-builder-followups-14/request.md` and the requests it names.

That 524 is the feature taking 523's overflow is the session's choice (its dispatch of 2026-12-24), not his words.

## 2026-12-24: the coordinating session's turns are counted and kept few (RN-253)

The GM, about 9:21 AM ET, dictated, while the coordinating session was working:

> I also actually have another question that doesn't directly relate to this, but over time, it seems like this orchestrator session has gotten really chatty. Every message that gets sent here costs a turn, which eats up a bunch of tokens. And we put in a considerable amount of effort with a lot of rules that have to do with kind of keeping things out of the session. So, like, one of the reasons why we run builders in subprocesses instead of as just, like, agents within the main session is because that means that when they complete, it does not automatically create a turn in the main session. But we are just lousy with turns right now. I mean, I'm just scrolling up and I'm just seeing that it's just constant chatter all the time. And I'm not sure what a lot of those messages are, and some of them are clearly things that you're, like command line tools that you're running in response to questions that I ask you, which is good. I mean, that is the kind of thing that should be in the main session, but I have to think that most of what I'm seeing does not actually belong in the main session. So, is this a case where we once again, like I spent several days not paying attention to something and then we kind of just gradually got worse about it because our process reviewer is not yet in place in order to keep an eye on it and stop it from happening? Is that right or am I misunderstanding? I'm also just seeing that your messages contain a huge amount of content under owed okay and unfiled okay, which, like, is surely eating up tons of tokens. So that seems like a bad sign to me.

The session's answer, its figures counted from its own transcript:

> **You're right, and most of it is my doing.** It got worse in one jump yesterday, not gradually.
>
> | Turns in this session | Dec 18-22, per day | Yesterday | Today to 9:21 AM |
> |---|---|---|---|
> | Total | 182-292 | 460 | 200 |
> | Started by a background command finishing | 46-93 | 213 | 124 |
> | Started by an agent finishing | 14-44 | 89 | 21 |
> | Started by you | 40-72 | at most 61 | few |
> | Tokens re-read | 255-315 million | 693 million | 194 million |
>
> **What the messages are:** mostly my own scripts finishing. You approved doing small fixes by hand, outside the builders. I've run them inside this session, one step at a time: test, then file, then clean up. Each step woke me, and I wrote you a note each time. The research and the memory trouble added more. So the work moved out of the builders and its chatter moved in here, which is exactly what running builders separately was meant to prevent.
>
> **The OWED_OK and UNFILED_OK lines** are about half of everything I've written today. The check only asks for two words, and the long lists were my habit. They're a smaller cost than the turns themselves, but pure waste, so from now on they're a few words.
>
> **Would the process reviewer have caught it?** Probably, if it had been counting this. Nothing counts turns per day right now: there's a warning when one wake-up runs long, but none for too many wake-ups.
>
> **What changes now:**
> - **One script per fix,** covering test, file and cleanup, so a fix wakes me once at most.
> - **The research filer** will only wake me when something is refused, starting with its next run. Until now it woke me on every success.
> - **Routine finishes get no write-up.** They wait for the 20-minute check, and you'll hear from me when something goes live, breaks or answers a question of yours.
> - **A count of turns per day by cause,** with a warning past a limit, plus a length cap on those lines, is being filed as a task so this can't creep back unseen.
>
> **The bigger step:** hand fixes should run as their own separate sessions, the way builders do, with only failures reaching this one. I'll start the next hand fix that way.

The GM, a few minutes later:

> Okay, that sounds good. And in the meantime, can you hand off this exchange, like my last message and this one and your reply, to our process reviewer notes? Just so that in the future we can make sure that this is something that does get tracked as we eventually build that.

## 2026-12-24: limits are raised quickly and backed off, a limit never hit being a fault too (RN-254)

The GM, about 10 AM ET, partly dictated:

> I also would like you to increase more quickly than once every 20 minutes. Like... And also probably increase more quickly than just, like, one compile per increment, you know? I mean, like, look, we were at, at least eight simultaneous compiles. I think we might have actually gotten it up to 10 or 12 at one point after we made some efficiency improvements. And again, just we know that we can support much higher numbers than what we have now, and so I don't want to waste most of the day ramping it up just so gradually that like, we can always back off if we raise it too high. You know what I mean? Like, it's just wasteful for us to raise it this slowly when we know we have room.
>
> In general, our goal here is not to absolutely prevent us from ever getting hit with the out of memory killer or disk throttling or running out of RAM or whatever. Our goal is to maximize throughput, which can mean hitting those errors occasionally and then backing off quickly. And like, obviously, we don't want to be throttled on disk usage or to run out of RAM or to throttle the CPU or whatever. But if we treat those as things that can never be allowed to happen, then that's actually just as bad as if we're just, like, having them happen all the time, because in both cases, we are unnecessarily handicapping our throughput. So this is a good thing to pass off to our process reviewer notes, because this is the sensibility that we should have. Like having a limit literally never get hit is a problem because it means that we're not making use of the system resources we have. And then seeing our limits get hit a lot is a problem because it means that we are miscalibrated and we are overloading the system and then actually making things take longer rather than slower. And this is the guideline that we should use for deciding how quickly to ramp up our usage, you know? Like, we should be more willing to ramp it up somewhat quickly, keep an eye on it, and then scale it back if it turns out that we went too far, which is better than spending hours and hours with a system that is not being used because we are too reticent to increase our usage for fear of hitting some kind of-

## 2026-12-24: load that exposes a bug is kept on until the bug is found (RN-255)

The GM, about 10:33 AM ET, on the limits lowered after the lane's runner was ended for its memory:

> I understand your reasoning, but isn't that just going to make it so that these bugs persist and we don't find them? Like, isn't it better to deal with some of these crashes if it lets us actually find what's wrong and fix it permanently?

And a few minutes later:

> This is probably another good thing to pass along to our process reviewer notes. Like, when we find that we are having problems like this when we are under load, where the load exposes bugs, then backing off so that the bugs don't trigger, thus making us unable to find them, is almost never the right move. That would only be the correct move if, for example, there was other really urgent work that needed to happen where we needed to, for example, not let this interfere with it. But under most circumstances, it's better to just find the bugs and then permanently fix things.

## 2026-12-24: the open feature on faster promotions, 525, waits on the GM

The number 525 (`faster-promotions`) is claimed for it. The filing takes no feature without a spec, and he wants none written before he has
signed off on the strategy, so its request stands here until then and moves to 525 with its spec. Its first task is the rerun rule below.

STATE: OPEN, WAITING ON THE GM. No spec, no plan and no review of either before he has seen the measurements and signed off on the
general strategy. Its tasks are held until then.

### 2026-12-24, about 11:15 AM ET: promotion is to be made fast

The GM, dictated, while the morning's batches went red one after another:

> Wow, so you're saying it might take more than another half hour on top of the hour it's already taken? That seems crazy, right?  I mean, to be clear, I knew that our promotion process was horribly broken, but I didn't realize it was quite that broken. And I don't even just mean this morning. I mean we need to spend a considerable amount of time today making it fast. But yikes. Is there nothing we can do to speed that up, like temporarily as a one-off?

### 2026-12-24, about 11:35 AM ET: working parts held back by a couple of failing tests

> Okay. And if this is just a couple of failing tests and we otherwise know that everything is good, then you're really telling me that we can't just put things on develop now, like the parts that work? We are really, truly blocked on this? I mean, I keep asking, "Can we just expedite this?" And you keep telling me no, and I really just don't understand why not.

The session then moved develop by hand to check-3873's snapshot, at 11:40 AM, and proposed the rule: when a batch fails on a test or two,
rerun those at once; if they pass, promote the batch and report the unreliable test as a fault to fix.

### 2026-12-24, about 11:45 AM ET: this feature, and what comes before its strategy

> That does seem like a good fix to make, but why don't we, instead of making that right away, why don't we file a new feature for speeding up promotions, and then we can make that one of the tasks in it? But this is not a... This is, I guess, like an open feature where I want to wait and see how our promotions have done, and I want to do a more thorough analysis, and then I want to kind of sign off on our general strategy before I have you review the feature plan and such. So go ahead and add that so that it's captured, but then I wanna talk more about it. However, first I want to wait until I have those overnight measurements of the 1:00 a.m. to 7:00 a.m. work that we did. And then I suppose we can also put something similar together for promotions, like how did the overnight promotions go between 1:00 a.m. and 7:00 a.m.? I would really like to know that. And can you give me breakdowns of kind of not just how long they took and what the range was, but also where that time went? How much of it was compiling? How much of it was tool compiling? How much of it was retesting? Et cetera, et cetera. And I'd like to see those numbers on average and on the 10th, 50th, and 90th percentile examples. Thank you.

### What the session saw this morning, for that talk (its observations, not the GM's words, and no strategy)

- check-3872 ran 25.3 minutes and named its five red crates only at its end.
- check-3873 (13 minutes) was red on one test of rustc's that passed on its rerun; check-3874 (7 minutes) on one test of land_filing's,
  its cause not known when this was written.
- After check-3873 no batch ran for about 6 minutes, while develop was probed and the red crate run again.
- A red batch is followed by a new snapshot that runs its checks from the start.
- Hand-fix sessions carrying the critical mark took the compile slot kept for promotion.

## 2026-12-24: work that meets the rules for high priority gets it without the GM saying so (RN-256)

The GM, about 12:00 PM ET, asking after the crate splits found the evening before:

> My guess is that it didn't get worked, just because in general, my experience has been that identifying something as a huge savings does not cause it to get prioritized, even though it is supposed to. And since I never explicitly said, "Hey, make this your highest priority," then you probably just did other stuff instead.

And at about 12:03 PM:

> Okay, so more generally, this is probably a good thing to pass to our process reviewer notes, because the general pattern here is we identify something that would be extremely high impact. We talk about the impact it would have. We measure the impact it would have. We say that things that are high impact like this should be prioritized. But then, because I do not explicitly say, "Okay, and so as per our logic, this should be high priority," right? Then it doesn't get marked as high priority, and then it just doesn't get worked for hours and hours until I ask about it later. So, how do we make that not happen? I mean, I don't know that that's something that you and I should try to answer now. Maybe this just gets passed off to our process reviewer notes, but this is such a consistent pattern that we need to figure out something, because I realize that I can just be more clear, and I can personally dictate the priority of every single task. But the goal is that I shouldn't have to, because if we establish that things with properties A, B, and C should be high priority, and then a task has properties A, B, and C, then by the transitive property, it should have high priorities without me needing to say, "Okay, now do the thing."

## 2026-12-24: a limit is not raised to fit a command that is far too slow (RN-257)

The GM, about 12:42 PM ET, on the session's change of the early conflict check's limit from 10 seconds to 60:

> I'm not sure that raising the time limit is the right move exactly, though I agree that just continuing blithely on is not the right move either. I mean, if we want to put a timeout on it, then erroring seems like a good idea. And if we can't run a git command in 10 seconds, then that means that something is seriously wrong and we need to I don't know, escalate to the orchestrator or slow down or something, right? But I don't think that just saying, "Oh, well, sometimes a simple git command takes 60 seconds, so we should raise the timeout to 60 seconds," that's crazy. That's exactly how we got in this situation to begin with, and I would like you to pass this incident along to the process reviewer notes as an example of what not to do. Do we not already have checklists that are meant to stop you from doing this exact thing and drawing this exact conclusion? Are you not using them? I realize that our process reviewer is still largely not built yet, so hopefully that will be able to catch this kind of thing. But I'm actually kind of surprised to hear you do this when I thought that we had already invested some amount of effort in preventing this, you know?

## 2026-12-24: a speed-up is judged against what the work should take, not against the old time (RN-258)

The GM, in the same message:

> Also, for what it's worth, getting a Git command down to two seconds is much better, but two seconds is still quite a lot of time for a Git command to run, isn't it? Like, what the heck? That seems like a real problem to me.
>
> Am I wrong? Am I missing something? Like, I feel like we might need our checklists to be updated to indicate something like this, because a recurring pattern that I see is that there will be a something that, by all rights, should take a tiny fraction of a second, and then it takes more than 10 seconds. And then you make a plan that says, "Oh, well, if we have something that takes 15 seconds and then we make it take only two seconds, then that's much better. Therefore, that is a reasonable goal and we should consider ourselves done." But that's still crazy if something is still taking an order of magnitude longer than it should, right? I mean, if something should take, I don't know, 20 milliseconds and takes two whole seconds, then that's still 100 times slower than what it should actually be. And so, I really need our performance evaluation to not do a thing where if something takes four orders of magnitude longer than it should, for us to say, "Oh, well, we sped it up by one to two orders of magnitude, therefore we should consider ourselves done," and not even think about whether or not something is still deeply broken. Like, maybe this is just a process reviewer note for now, because I don't know that we can structurally fix this while also trying to just fix what is currently on fire. But this is such a recurring problem that we need to do something in the long run about it.
