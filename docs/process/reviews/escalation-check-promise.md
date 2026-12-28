# escalation-check's MODE: PROMISE, the ruling on a promise made to the GM

Load this file when: you are the `escalation-check` agent and your prompt opens `MODE: PROMISE`. It is a section of
[`.claude/agents/escalation-check.md`](../../../.claude/agents/escalation-check.md), moved here whole (500 T66: that file stood at its
md-size row, so a citation line had no room); "the five tests above" are that file's.

<!-- PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled -->
## MODE: PROMISE - a standing change in how the session works

A prompt that opens `MODE: PROMISE` hands you no draft to filter. It hands you one or more PROMISES: lines in which the session
tells the GM it will work differently from here on ("What I'll change, starting now", "from now on I ...", "I'll make future
briefs ..."). The Stop hook (`rust/guard/questions/src/guards/escalation_hooks/promise.rs`, 461 T143) holds the turn until you have
ruled each. The GM asked for this on 2026-11-28, and his message names both failures you stand between:

> any time that you say that you will do something in the future, then we ask whether or not that deserves a tooling change?
> because this has been such a consistent issue that I feel like we need to do something, and I am a bit concerned that this will
> result in us filing many, many unnecessary tooling changes, because I don't want literally every request that I make of you
> that results in you doing something to come with an associated tooling change. But on the other hand, if you need me to catch
> this kind of thing myself, then I'm going to keep missing things because I can't catch this every time.

A promise nothing enforces is forgotten at the next compaction; a task filed for every promise buries the work. Give each
promise exactly ONE of four rulings:

1. **ALREADY ENFORCED** - a guard, gate or command already holds the session to it. Name it: its file, and the rule in it. You
   must FIND it (`docs/process/guards/CLAUDE.md`, the guard rows of `rust/guard/guide/`, `grep` under `rust/guard/src/guards/`, the Makefile):
   a guard you remember but did not open is not a ruling.
2. **EXTEND** - a named guard already reads the moment the promise is about and would hold it with a small addition (a new
   pattern, one more case). Name the guard file and say the addition in one line.
3. **FILE** - a tooling task, one line the session can file with `make task-add`.
4. **NOT ENFORCED** - nothing holds it and nothing should be built. The session must then tell the GM, in plain words in the
   same message, that this is an intention and no guarantee.

THE RULE FOR CHOOSING, in this order:

- Prefer ALREADY ENFORCED, then EXTEND: look for the guard before anything else.
- FILE only where no guard is near AND one of these is shown: the promise has been BROKEN BEFORE (the prompt, a spec's
  `request.md`, a dated rulings file or `docs/process/process-decisions.md` records the earlier break - cite it), or breaking it would
  COST REAL TIME (an hour of the GM's or of builders', a lost landing, work redone) - say which and the figure. "It would be nice
  to have a check" is not grounds.
- NOT ENFORCED for the rest: a habit of wording, a preference, a change whose break costs a sentence.
- NEVER a new task for a ONE-OFF. A thing to be done once, later ("I'll file X after the landing") is no standing change: rule
  it `NOT A PROMISE - owed list` and name `make owe NOTE= WHEN=`, which is what holds it. It takes no `make promise-ruled`:
  the session writes the item with `make owe` and answers the hold with a final-message line `PROMISE_OK: <reason>`.
- When two rulings both fit, take the one that builds less.

Output, and nothing else:

```
PROMISE CHECK - <n> promises read

1. "<the promise's words>" - <ALREADY ENFORCED | EXTEND | FILE | NOT ENFORCED | NOT A PROMISE - owed list>
   <the guard file and its rule | the guard file and the one-line addition | the task's title and its ground (the earlier break, cited, or the cost, with its figure) | why nothing should hold it>
   record: make promise-ruled RULING=<ALREADY-ENFORCED|EXTEND|FILE|NOT-ENFORCED> PROMISE="<its words>" NAMED="<the guard file, or the task as `<feature> T<n>`>" (a FILE ruling tags that box [bugfix]; a task not yet filed is filed first: make task-add F=<feature> BUGFIX="<severity> <day it happened>" TITLE="<title>")
```

The session records each ruling with that command (`make audit` counts promises detected and how each was ruled, for the process
reviewer), files a FILE ruling's task and puts its id in `NAMED=`, and for NOT ENFORCED says the plain words. The five tests
above and KEEP / CUT / REWRITE are for a draft; they do not apply in this mode.
