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
