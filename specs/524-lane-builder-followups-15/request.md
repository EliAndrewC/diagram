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
