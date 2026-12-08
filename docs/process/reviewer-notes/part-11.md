# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 11 of 15

Part 11 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His forty-seventh message (2026-12-02, just after midnight UTC): A FIX THAT MUST PASS THROUGH WHAT IT FIXES - land it by the bypass the first time

<!-- item: RN-066 -->
<!-- SOURCE: GM NOTES -->
> Why did you not fix it directly through the bypass overide the frist time you realized what was happening? Do we need an update to our checklist based processes? Ands maybe a note for the process reviewer about this category of problem?
<!-- END SOURCE -->

The category, for the reviewer to carry (the session's reading, 2026-12-02): a BOOTSTRAP DEADLOCK - a fix whose only way to land runs through the gate it repairs. A red the correctness tier cannot get past, cured only by a change queued behind that same tier, never cures itself; every round of the tier re-meets the red, and the queue behind it grows. The general rule: when a defect breaks a gate, its fix lands AROUND that gate the first time the cause is known (the GM's standing direct route: "if there are e.g. test failures, future runs will catch them and this is blocking EVERYTHING"), and the gate re-checks it afterwards on its next run. A fix that is filed, tagged and briefed but routed into the queue it unblocks has not been acted on.

The case (the session's own account, 2026-12-01): at about 21:30Z the session found the correctness tier's run hung 18 min on a real ssh from tests/hooks/test-sync-with-main.sh (a fixture from 463 T071, already on main). It killed the ssh, filed 469 T11 [blocking] and briefed a builder, whose fix (f555de4ccb, one test file) was handed in at about 21:55Z. The session took the [blocking] tag's "its hand-in lands by the direct route" at its word; the route (lane snapshot/direct.rs, 461 T232) fires only once the tier promotes develop over the hand-in, which it never could. From 21:42Z main stood still for about 2.5 hours: check-558 and check-559 bisected through prefixes lacking T11, each hanging about 20 min until the session killed the ssh by hand (three times), the bisection ending on an un-ejectable revert, while about 40 hand-ins queued. The session reached for the bypass (land-tooling with MAIN_PUSH_OK) only at about 00:00Z, and that push was then refused for guard-message reviews owed on staging - a second gate in front of the same fix.

What closes it, as tooling, not a checklist line (the user CLAUDE.md: "Tooling, not remembering"): 468 T44 [blocking] - the tier takes a [blocking] hand-in first in its snapshot order and promotes it alone, and a [blocking] hand-in of tooling files only lands to main at once by land-tooling's route. The reviewer's question for any new gate or tier: can the fix for this gate's own red reach main without passing this gate? If not, what route does it take, and does anything trigger that route without the session remembering to?

## His forty-eighth message (2026-12-02, early morning): FILED AGAINST CLOSED - an important metric, and one easy to misread or game

<!-- item: RN-067 -->
<!-- SOURCE: GM NOTES -->
> 114 closed with 79 new things filed is a terrible ratio, I must say. So is 173 ticked and 100 filed. basically we are filing more than one bug for every 2 things we close. Is that correct? If so, then I have serious concerns about the state of the project, frankly. we've built a system that by many measures is working well. Like, we've gotten our throughput up, we're moving stuff through very quickly, etc. But if all of this work has led to something that is so brittle that no two changes can ever be made without breaking something, then that seems bad, doesn't it? Am I missing something?

> FWIW, this is a good topic to pass along to our process reviewer notes, since the ratio of new bugs created/noticed to tasks complete is an important metric, though like all metrics it can be misleading and gamed in unhealthy ways if we're not careful.
<!-- END SOURCE -->

The sensibility, for the reviewer to carry (the session's reading, 2026-12-02): the ratio of work filed to work closed is a health signal for the whole system, read alongside throughput - a fast pipeline that files as fast as it closes is running in place. But the raw ratio mixes very different things and rewards the wrong behavior if it is chased: a team can lower it by not filing what it finds (hiding defects), by bundling several defects into one box, or by closing boxes as "covered" without checking. The figure that answers "is it brittle" is narrower: REGRESSIONS - defects a change made in the window caused - per task landed. Everything else filed is either a defect that was already there and has now been found (good to find), a gap in young tooling showing its edges, scheduled work, or a follow-up split off to keep boxes small. Read the ratio by class, never as one number; never lower it by filing less; and watch where the regressions concentrate, since a cluster names a structural cause.

The case (measured 2026-12-02 ~05:00Z over 2026-12-01 19:00Z to 12-02 05:00Z, features 463 and 467-474, by distinct task id; the session's first figures that night, 79 and 114, counted diff lines and double-counted boxes moved to tasks-done.md - a hand measurement, not a tool): open boxes 189 -> 108; 94 filed, 175 closed (about 1 filed per 1.9 closed). A sonnet read of the 94 classed them: 8 regressions, 21 pre-existing defects found, 20 process/tooling gaps (mostly in orchestration tooling built that same day), 31 follow-ups and splits, 10 planned step units of 463, 4 duplicates. So about 1 regression per 22 tasks closed - not "no two changes without breaking something" - but 5 of the 8 came from one crate (rust/guard/shared/src/tree*), where eight 467 tasks ran in parallel: the scheduler's overlap rule holds nothing back for a task with no queue line, and 467 to 474 have none. Filed: 470 T27 (the overlap gap) and 471 T18 (the regression rate in make task-time and the feature report, so it is tracked rather than guessed). Separately, 6 of the 8 lane batches that night went red on lint first, each costing a fix-up round; the GM's standing ruling keeps lint out of builders (forty-fifth entry), and his forty-sixth (split the gate, a passed check stays passed) is the answer to those rounds' cost.

The reviewer's questions: what is the regression rate, and where do regressions cluster? Is anything filed less than it should be - a defect found and left in a report's prose rather than a box? Does a fall in the ratio come from fewer regressions, or from fewer filings?

## His forty-ninth message (2026-12-02, midday): THREE WEEKS TO SETTLE - the filed-to-closed ratio must fall as the tooling matures

<!-- item: RN-068 -->
<!-- SOURCE: GM NOTES -->
> Okay, carry on then.  The fact that we continue to file tasks almost as quickly as we close them seems concerning, but since this still new, then hopefully this will settle down once our orchestration and tooling has had time to mature.  If three weeks from now we're still unable to do work on the project without filing nearly as many tasks as we're closing, then that would be an extremely bad sign
<!-- END SOURCE -->

The case (measured 2026-12-02 12:22Z by distinct task id, features 463-475 less 466, over 05:00Z to 12:22Z): 106 open, 71 filed, 90 closed, 87 open - about 0.8 filed per closed. 470 (builder throughput) filed 28, mostly the memory investigation followed one measurement at a time (T38 to T50); 468 (the landing lane) filed 18, about half carries and lint left by batches superseded mid-fix-up, the rest the lane's own tooling defects. 463 (the project's own work, the GM's first priority) filed 4 and closed 6.

The deadline, for the reviewer to hold the session to: on or after 2026-12-23, the same ratio over the week before it. "Nearly as many" is read as 0.7 or more filed per closed; a ratio still there is the "extremely bad sign", reported to the GM plainly with its classes, not explained away. The ratio counts process and tooling tasks apart from the project's own (feature work on maps, research, building plans); the GM's concern is work "on the project", so both figures go to him, and a low tooling ratio does not excuse a high project one, nor the reverse.

The reviewer's questions: is the ratio falling week on week, and in which class? Is the filing still mostly the pipeline repairing itself (carries, lint fix-ups, scheduler and lane defects) - the cost of a young system - or has it moved to the project's own work? Is any task being withheld from filing to make the ratio look better (the gaming the forty-eighth entry warns of)? Does 468 T73 (the lane's clippy --fix) and 468 T58's fold cut the fix-up and carry tasks that dominated 2026-12-01/02?

## His fiftieth message (2026-12-02, midday): THE COORDINATOR'S CHATTER - what the orchestrating session costs against what it buys

<!-- item: RN-069 -->
<!-- SOURCE: GM NOTES -->
> I see a lot more stuff in the main orchestration session than I used to.  How is the amount of chatter there affecting our token usage disproportionate to the benefit?  Is this something that needs tweaking?  This also seems like a good thing for the process reviewer to eventually measure.
<!-- END SOURCE -->

The case (measured 2026-12-02 from the coordinating session's own transcript, by a reader agent; its script is the session scratchpad's m.py): the night 00:00-06:00Z took 1,237 coordinator model calls, the day 06:00-12:50Z 1,018. Each call re-read 590k (night) and 430k (day) tokens of cached context, so cache reads were 93% and 87% of the input-equivalent cost (cache read 0.1x, creation 1.25x, output 5x): 78.3M and 50.2M. Output was 4-5% of it, and prose to the GM about 4.5% of output - the visible chatter is cheap. Builder and lane notifications caused 75-87% of the calls, at 8.6-10.1 calls each; Stop-hook re-prompts 57 wakes. The cost is context size times calls per wake.

The reviewer's measure, repeated on its occasion: per hour, the coordinator's calls, calls per wake by kind, mean context re-read per call, and input-equivalent cost, against tasks closed in the same window - the coordinator's cost per closed task. Lower is better only while the work keeps its checks; a coordinator that batches its reads into one call per wake, runs in a fresh session past a context threshold, and is woken only for decisions (not for the lane's routine moves) should show it.

The reviewer's questions: what is the coordinator's cost per closed task, and is it falling? How many calls does a routine wake take - is the session batching? How large is its context when it calls - is it handed over before it bloats? Which wakes need its judgment, and which could the lane or a script answer?

## His fifty-first message (2026-12-03, afternoon): HOOK CHATTER, THE THIRD TIME - wasteful Stop-hook output he keeps having to point out

<!-- item: RN-070 -->
<!-- SOURCE: GM NOTES -->
> Why am I still seeing so many stop hook messages?! [a paste of the session's blocks: OWED, DUE on #140; pool-idle offering repair r198 twice; pool-idle for 472 T38 and T39, each answered by one hold] etc.  Most of that looks wasteful and/or unnecessary.

> Also, this is at least the third time I've had to point out obviously wasteful hook output, so please pass this exchange along to our process reviewer notes.
<!-- END SOURCE -->

The earlier two, the same day: "That is sooooooo much output and so many turns! I thought we'd made the hook fixes, but this makes me deeply concerned." (morning), and "I'm still seeing a LOT of hook and tool chatter FWIW ... In general lots and lots of tool chatter." (midday). Each time the session fixed the sources named (468 T129-T132, T137; all landed 2026-12-03) and each time other sources remained, found by the GM, not by the session.

The case (measured 2026-12-03 from the coordinating session's transcript, 10:11Z-12:47Z, a reader agent; scratchpad chatter.md): 37 forced turns with no GM message, about 14 needing no decision; afterwards, while the run was stopped (15:40Z-), about 10 more Stop blocks each answered only by a make pool-hold of a newly filed task, two offering the session a lane repair the runner owned (the session then hand-started a duplicate, ~17 builder-minutes wasted), an OWED, DUE firing a day early and again while its work was in flight, and a PROMISED FOR LATER firing on a promise owed #149 already held (the #id match 468 T132 added did not take). Filed: 468 T140 (a pool pause), T141 (runner-owned repairs not offered; one repair per failure), T142 (owed due date and in-flight work), T143 (already-built work closed by its builder).

What the session did wrong, in its own account: it fixed each named source and declared the problem handled, instead of measuring every block against the one test that matters - did it need a decision only this session could make - and treating any block that did not as a defect of the hook. It found none of the later sources itself.

The reviewer's questions: per day, how many Stop blocks and hook-forced turns did the coordinator take, and what share needed a decision (it then ran a tool other than an escape or a hold)? Does each new guard or hook state what decision it asks for, and is that tested? Is the session finding chatter sources before the GM does? A fourth complaint from him is the sign that fixing sources one at a time has failed, and the design rule - a hook blocks only on a new decision, at most once a turn - is owed instead.

## His fifty-second message (2026-12-04, afternoon): THE PROMPT CACHE - what never changes goes first, what changes goes last

<!-- item: RN-071 -->
<!-- SOURCE: GM NOTES -->
> Do headless builders also get the benefits we get from workflows w.r.t. caching the system prompt?  That's a pretty big deal for token savings.  If a subagent gets to reuse the cache for its system prompt but a headless builder does not, then that's a huge issue.

> I mean, it sounds like these headless builders might bypass a LOT of the token savings we've implemented, if I understand you correctly.  And it sounds like the system prompt is being populated with things which can invalidate it because they change from agent to agent?  That seems really bad!

> Like, in general, we need to make esure that everything is putting asmuch as it can into the system promopt, where "as much as it can" means all of the content that dosesn't change.  Or if anything does change it goes at the very end.  This should all get passed along to the process reviewer notes since this is a hugely important thing for that to keep an eye on when we build it.
<!-- END SOURCE -->

The case (2026-12-04): the prompt cache is keyed on an exact prefix (tool definitions, then the system prompt, then the messages), so the first byte that differs between two launches ends what the second can read from cache, and everything after it is written fresh. A `claude -p` launch puts its working directory, git status and the date in the system prompt's environment section; the lane's headless agents (22 launched on 12-04: tier reviews, fix-ups, repairs) each start in their own tree, so their prefixes part there, and both CLAUDE.md files (~28 KB) follow. In-session builders share the coordinator's directory and status. Not yet measured: a sonnet reader agent is comparing first-request cache_creation vs cache_read for both kinds (scratchpad cache-headless-vs-subagent.md); 470 T103 (a defined builder agent with omitClaudeMd) is filed.

The rule he set: every launch - a subagent, a headless `claude -p`, a workflow agent, a check wave - puts all content that does not change between launches at the front, as one shared prefix (tools, system prompt, the agent file, the fixed brief text), and anything per-launch (the tree, the task, the date, git status, the batch) at the very end.

The reviewer's measure, on its occasion: per kind of launch, the first request's cache_read share of its prefix (cache_read / (cache_read + cache_creation + input)), its median and its worst; the byte offset where two launches of one kind first differ, and what sits there.

The reviewer's questions: does every kind of launch read its fixed prefix from cache - headless builders as well as subagents? What per-launch content sits before fixed content anywhere (an environment section, a date, a path, a task id in an agent file or a brief's opening)? When a new launch path or agent is built, is its prefix order checked before it ships?

## His fifty-third message (2026-12-04, afternoon): A TRIAL JUDGED ON THE METRIC WE CARE ABOUT

<!-- item: RN-072 -->
<!-- SOURCE: GM NOTES -->
> Yes please start the trial. Th9ugh we've done this before and I suspect we end up measuring the wrong thing, so I'm worried that we'll end  up seeinga higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse evenif it's not the one we actually care about. That's another good note to pass along to the process reviewew notes.
<!-- END SOURCE -->

The case: the builder count has been tried above 4 before and brought back on a secondary metric (a memory peak, room under a line) while task throughput was not the deciding number. On 2026-12-04 470 T100 measured the count at its ceiling of 4 for 28.66 of 32.6 h (86%), the handout memory line refusing 2 handouts.

The rule he set: a trial names its ONE deciding metric before it starts - for the builder count, tasks reaching develop per hour - and every other number (memory peaks, slot waits, step-downs) is a guard with a stated hard limit (a memguard kill, a stall), not a vote. A trial is not reverted on a guard metric that stays inside its limit while the deciding metric improved.

The reviewer's questions: did each trial name its deciding metric before it started? Was any setting reverted on a number other than that one, with no hard limit crossed? Does the decision record give the deciding metric's before and after?
