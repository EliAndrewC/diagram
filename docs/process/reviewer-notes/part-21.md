# Process reviewer notes, part 21 (the GM's notes of 2026-12-24 on, RN-253 on)

<!-- item: RN-253 -->
The GM's words: `F524/request.md`, "2026-12-24: the coordinating session's turns are counted and kept few (RN-253)", from "I also actually have another question".

The coordinating session's turns are counted by what started them, and kept to what needs it: the GM's questions, decisions and failures. Each turn re-reads the whole session. A step that needs no judgment there, and work that can run as a session of its own, wakes it at most once, as builders were moved out of it for.
**What stood on 2026-12-24**: 182 to 292 turns a day from 12-18 to 12-22, 460 on 12-23, 200 by 9:21 AM on 12-24; at most 61 of the 460 were the GM's and 213 a background command's end. Tokens re-read went from about 300 million a day to 693. The jump was one day's: hand fixes, approved to go outside the builders, were run inside the session a step at a time. Half of what it wrote on 12-24 was escape lines that need two words. Nothing counted turns by day, and the GM found it by scrolling. 524 T13 is to build the count.
**The reviewer's look**: turns and tokens a day by cause, against the days before; whether a new way of working brought its notices into the session; which notices led to no action, and could wait for a regular check or never be sent; whether standing text (escape lines, repeated status) grows; whether a rule that keeps things out of the session is being gone around.

<!-- item: RN-254 -->
The GM's words: `F524/request.md`, "2026-12-24: limits are raised quickly and backed off, a limit never hit being a fault too (RN-254)", from "I also would like you to increase more quickly".

A limit on the machine is set by the work finished, and is meant to be hit now and then. One never hit means the machine stands partly idle; one hit all the time means it is overloaded and each task takes longer. Both cost work finished. So counts are raised quickly, by several at once where the machine has carried them before, watched, and lowered at once where they hurt.
**What stood on 2026-12-24**: after a morning short of memory the session held 4 builders, 4 compiler places and 3 documentation builders, against 9, 8 or more and 9 the day before, and meant to add one at a time, 20 minutes apart. It also waited for memory stalls under 3 percent before any step, with 4 GB to spare. One cause of the shortage was a tool builder ordered removed that still ran, found only by asking what held the room.
**The reviewer's look**: hours in which no limit was reached while tasks waited, and what they cost; limits reached so often that tasks took longer; how long a lowered count stayed low after its cause was gone, and who asked; whether a step up was sized by what had run before; whether a shortage was answered by less work before anyone asked what used the room.

<!-- item: RN-255 -->
The GM's words: `F524/request.md`, "2026-12-24: load that exposes a bug is kept on until the bug is found (RN-255)", from "I understand your reasoning, but".

Where load exposes a bug, the load is kept on until the bug is found and mended for good. Backing off so that it does not trigger leaves it in place and takes away the means of finding it, and is almost never right. Some crashes are a fair price where what they cost is small and known. The exception is other urgent work the trouble would interfere with, named when the load is lowered. This narrows RN-254: its "lowered at once where they hurt" is for load that only slows the work, with no bug behind it.
**What stood on 2026-12-24**: memory ran short at 8 builders, 8 compiles and 9 documentation tasks. The session lowered the counts at 10:05 AM, against the GM's wish to keep the strain on and look for the cause, and again at 10:31 after the lane's runner was ended at 1.0 GB. That end had cost 30 seconds and no builder. The load had by then shown, in one morning, a removed tool builder still running, a runner grown from 538 MB to 1.0 GB in 23 minutes, and a watchdog whose fix, called done at 19 MB, did not hold.
**The reviewer's look**: each time a count was lowered or work paused for strain: was a cause sought first, and was one found after; what the failure it avoided would have cost; which urgent work was named; whether a kill or a crash was followed by what grew and its fix, or only by less work; whether a fix was called done on a reading taken at rest, not under the load that showed the fault.

<!-- item: RN-256 -->
The GM's words: `F524/request.md`, "2026-12-24: work that meets the rules for high priority gets it without the GM saying so (RN-256)", from "Okay, so more generally, this is probably".

Work that meets what was already ruled to be high priority is given it when it is found, without the GM naming it. Where a rule says that work with certain properties goes first, and a task has them, it goes first by that rule. He should not have to read each finding, see that it qualifies and say so. How this is made to happen is open: he left it to this review.
**What stood on 2026-12-24**: three crate splits (519 T34, T35, T36) were measured on the evening of 12-23, about 4.3 hours of compiling saved over four days' commits by the model, and filed at 7:55 PM. None had been started at noon the next day, when he asked. The rule existed and is in the tool: docs/settings/builder-policy.txt ranks performance work first, the larger benefit ahead. They were filed as kind structural, with no [perf] and no [benefit: ...], their saving in the line's prose, so the ranking never saw it, the filing asked nothing, and the session told him of the saving and not of the rank. RN-239, two days before, was of the same pattern.
**The reviewer's look**: how many open tasks state a saving or a harm in their prose that the ranking cannot read; whether filing asks for the property that would rank a task, or takes the kind it is given; how long the largest measured finds of a week waited to start, beside ordinary ones; whether what the session reports as high impact stands near the head of the queue at that moment; whether he had to ask.

<!-- item: RN-257 -->
The GM's words: `F524/request.md`, "2026-12-24: a limit is not raised to fit a command that is far too slow (RN-257)", from "I'm not sure that raising the time limit".

A limit that a command keeps passing is a sign that something is wrong with the command, and raising the limit hides it. Where a small command does not answer in its time, the caller stops with an error that says so and the slowness goes to whoever can find its cause; it neither goes on as if it had been answered nor waits longer. He names the raised limit as an example of what not to do, and as how the project came to be slow.
**What stood on 2026-12-24**: the check that asks, before a builder compiles, whether its work conflicts with staging gave up 103 times in 13 hours at its limit of 10 seconds and let the compile go on. The session's first act was to raise the limit to 60, before asking why it took 10; it was stopped before it was filed. The merge the check asks git for took 0.012 s in a builder's tree at a load of 43, so nearly all of the time was the project's own code around it. RN-229 (causes, not symptoms) and RN-228 (measure twice) already said so. Nothing asked them: docs/process/approach-checklist.md is answered in a task's plan section, and a hand fix on the expedited route has none; none of its questions is about a limit.
**The reviewer's look**: each change that raises a limit, a timeout or a cap, and whether it says what the thing should take and why it takes more; which checks go on when they were not answered; whether work outside a plan meets any of the checklist's questions.

<!-- item: RN-258 -->
The GM's words: `F524/request.md`, "2026-12-24: a speed-up is judged against what the work should take, not against the old time (RN-258)", from "Am I wrong? Am I missing something?".

A speed-up is measured against what the work should take from first principles, and what stays far above that is still broken. He calls it a recurring pattern: something that should take a small fraction of a second takes more than ten, a plan brings it to two, and it is called done while it is still a hundred times too slow. The question to ask is whether something is still deeply broken. He asks for this note now and a structural cure in the long run.
**What stood on 2026-12-24**: the session set "under 2 s" as the aim for a check whose git command takes 0.012 s, and "under one minute" for the hand-in's own work, both by comparison with the old figure (10 s and more; 9.5 minutes). docs/process/performance-checklist.md asks where the time goes, whether work is removed, what is expected to be saved and what the before and after show. None of its seven questions asks what the work should take. The hamlet stages do have that question (a work budget from first principles, judged by the `work-budget` agent, feature 443); the tooling has nothing like it.
**The reviewer's look**: whether a speed task states, before it starts, what the work should take and from what (the count of operations, the bare command timed alone); how far above that it stands when it closes, and whether a gap of ten times or more is named as open; which of the year's speed-ups were closed on a ratio to the old time alone.

<!-- item: RN-259 -->
The GM's words: `F526/request.md`, "2026-12-24: a rule agreed on is carried through everywhere, and an exception to it goes to the GM (RN-259)", from "And I guess there are probably more things".

A rule the GM and the session agreed on is carried through to every place it reaches, and an exception that is kept is told to the GM. The pattern he names, over months: he lays down a rule for speed, the session agrees, it is written into the guidelines and at times into a checklist, and weeks later he finds many places where it was never applied, spoken of as known exceptions and not as faults. Where a reason for an exception looks real, it is thought through; either it does not hold and the place is converted, or it is one the GM has not considered, and then it must reach him. The checks that keep needless questions from him must not stop this one. He means it as a blameless postmortem and asks for a systemic cure when the reviewer's work is taken up.
**What stood on 2026-12-24**: (1) the tools are to be compiled in one place, for develop. The coordinating session's tree still built its own 46 times in 36 hours, 246 minutes: scripts/gates/karo-gate.sh runs the tree's own build wherever a command's code differs there from develop's, for a reason written in a comment beside it (479 T30: develop's reader printed 8 false problems) that never went to the GM; develop's copy was had by a variable set by hand on each command. (2) Work is to be compared with develop. A hand-in's `done` line still lists every commit that origin/main lacks (`built_on`), about 80 KB a line with main standing still since 2026-12-21. Both were found by measuring something else.
**The reviewer's look**: for each rule of this kind, the list of the places it reaches, made by a search when it is agreed, and what became of each; exceptions that stand in code comments and in no message to the GM; whether a check could refuse a new place that breaks the rule; whether `escalation-check` would have let such an exception through.

<!-- item: RN-260 -->
The GM's words: `F526/request.md`, "2026-12-24: hand edits have a checklist of their own (RN-260)", from "As for hand edits".

A hand edit answers a checklist of its own, apart from the one a planned task answers. `docs/process/hand-edit-checklist.md` (v1, the same day) holds nine questions; the session's filing script for hand fixes refuses one that has no answers beside it.
**The reviewer's look**: whether hand fixes filed since carry the answers and whether the answers are true; which question was answered by rote; which fault of a hand edit none of the nine would have caught.

<!-- item: RN-261 -->
The GM's words: `F526/request.md`, "2026-12-24: the reviewer samples the coordinating session's own messages (RN-261)", from "A thing that the process reviewer should probably do".

The reviewer reads a sample of what passes in the coordinating session, from time to time, and asks which messages should not have been there. About once a day, not each hour: one hour's messages, or a random sample. What is looked for is whatever wastes turns and tokens: notices of finished jobs, repeats of a hook, replies that say nothing changed.
**What stood on 2026-12-24**: RN-253 (few turns, short) stood since that morning, and the GM found the session "still super-chatty" at 1:15 PM. Each background command the session starts puts a notice in it when it ends, and the notice starts a turn with a reply. A Stop line about a running make, the documentation launcher's own, sent it back four times in about half an hour. A task of 526 holds both.
**The reviewer's look**: in the sample, each message by its cause (the GM, a job's end, a hook, a timer) and by what it led to (an act, words alone); the causes that lead to words alone, with their count and tokens a day; for each, whether the job could have run detached with its result in a file. Each escape written in more than half of the messages, with its count: one given every time says nothing.

<!-- item: RN-262 -->
The GM's words: `F526/request.md`, "2026-12-24: a problem the session names comes with its fix (RN-262)", from "Also, if something has to wait 20 minutes".

A message of the coordinating session that names a problem, its own slowness included, says in the same message what mends it: the fix in hand, the task filed, or why nothing is owed.
**What stood on 2026-12-24**: the Stop hook reads the final message by lists of words, for a promise put off, a standing change and a question, and only what they hit goes to a reader (`GM_ESCALATIONS_FILTERED`). A fault admitted with no promise beside it matches none, and passed. The session's "about 20 minutes" was wrong as well: the builder's report was written at 2:11 PM, the arbiter was asked at 2:15, and the hand-in was through by 2:23.
**The reviewer's look**: in the day's messages to the GM, each problem named, and beside it a fix, a task or a reason; the ones with none, with what became of them. Of the check once it is built: what it held, how many of those were right, and the turns it cost.

<!-- item: RN-263 -->
The GM's words: `F526/request.md`, "2026-12-24: the coordinating session ends the sessions it started without asking (RN-263)", from "Why are you not allowed to end another Claude session".

The coordinating session ends an agent or a session it started whenever its judgment says so, and never asks the GM for leave: that is the orchestrator's work.
**What stood on 2026-12-24**: no rule of the project forbade it. The session had kept a rule of its own, "never kill a claude process", after a day when it ended its own process by a parent pid it had looked up, and had carried it on as if it were a permission. A duplicate session it had started by mistake held 23 minutes of compile places meanwhile.
**What stays**: a process is ended only once its tree and command line were read; the GM's own sessions, Host's and another project's are not the coordinating session's to end; committed work is kept as a bundle first.
**The reviewer's look**: in the messages to the GM, each request for leave; the ones for what is the coordinating session's own work, with what waited meanwhile.

<!-- item: RN-264 -->
The GM's words: `F528/request.md`, "2026-12-25: project modes, each with its own set of pool sizes (RN-264)", from "More generally, it does seem like we can be in different project modes".

The project is not always in one mode: clearing the backlog, putting documentation first, and unbreaking the process with critical fixes each may need its own set of builders, compiler places, documentation and research places, set together under one name and changed together.
The usual mode is the backlog's, where little is a showstopper. In the critical one things are slower than they should be and the fixes must reach `develop` as fast as they can, so whatever takes processor or memory from their compiles gives way.
A count is therefore judged for the mode it was set in. Tasks finished an hour comes first (RN-241), split by kind: a total that rises because documentation or research squeezes out compiled work is a gain only where the mode puts those first, and is always said.
**What stood on 2026-12-25**: one set of counts for every mode (8 builders, 8 compiler places, 15 documentation places, 9 research trees), each moved by hand and alone; no trial recorded which kinds of work were meant to come first, and nobody knows what the sets should be. Feature 529's sheets are to keep that with each trial, which is what the sets can later be made from.
**The reviewer's look**: whether enough trials now stand to propose the sets, with the measurements behind each; when the project was in the critical mode, how it was known, and what still took resources from the fixes; whether a mode, once entered, was left again; whether the checklist for changing a setting asks which mode it is for.
