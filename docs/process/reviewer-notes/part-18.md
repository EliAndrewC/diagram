# Process reviewer notes, part 18 (the GM's notes of 2026-12-19, RN-216 on)

Small savings are taken, since they compound (the GM, 2026-12-19):

<!-- item: RN-216 -->
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: small savings compound; ask first whether a hook is needed (494 T93, T94)", from "if we can save 3% here and 3% there".

Said of the red-first run (RN-215), whose end saves 1 to 3% of builder time. For the reviewer: a saving of a few percent is not declined for its size alone; weigh it against what it costs to build and keep, and count a task's or a day's small savings together. The finding of this kind is easily lost: a review that ranks by size reports the largest and drops the rest, so what was measured and not taken stays listed with its figure.

Before a hook is made faster, ask whether it is needed at all (the GM, 2026-12-19):

<!-- item: RN-217 -->
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: small savings compound; ask first whether a hook is needed (494 T93, T94)", from "when evaluating hooks, sometimes there can be a tendency to hyper-optimize a hook".

The incident: the prompt hook's tree sync dates from one clone a session. 477 T301 cut its time, 477 T184 logged its steps, 494 T45 took its GitHub fetch out, and the session filed 494 T93 to make it faster still; he asked whether it was needed, and it was not. Its setup also set his name, email and merge settings again at every prompt. For the reviewer: each hook and each step of one is asked, in this order, what would break without it, whether that reason still stands, whether something else does it already, whether it can run once or elsewhere, and only then how fast it is; a hook's speed task answers the first three before it measures.

Builders set aside for work that compiles nothing, counted apart from the Rust ones (the GM, 2026-12-19):

<!-- item: RN-218 -->
The GM's words: `specs/497-lane-builder-followups-6/request.md`, "2026-12-19: builders set aside that cannot compile", from "I also have another question about ways of possibly increasing our throughput".

The figures of the day, for the reviewer to test: one builder count of 6 for every kind of task; a builder's own process held 65 to 88 MB (six read, PSS, 2026-12-19 17:49Z) while the container stood at 5.7 GiB of its 10 GiB in anonymous memory and the load at 53 to 76 on 22 cores; of 542 task ids named by develop's commits in seven days, 386 changed Rust code and about 122 only documents, comments or scripts (read from the commits' files, filings not told apart, so a ceiling); six conversion trials took 65 minutes each on average, so some 92 decisions are about 99 builder hours in one line. For the reviewer: how many such builders, what else limits them (hand-in conflicts, the promotion's queue), whether the Rust count could rise once these leave it, and whether a kind of task rather than one number should set a builder count.

Whether a repair made at validation comes back to develop the best way (the GM, 2026-12-19):

<!-- item: RN-219 -->
The GM's words: `specs/497-lane-builder-followups-6/request.md`, "2026-12-19: whether a validation repair should come back to develop this way (RN-219)", from "Also, just regarding that conflict".

They ask for the practice of others to be researched: Gas Town, OpenAI, and what is becoming usual for this kind of flow.

How it stands: a batch's fix-up is committed on the batch, lands on main, and only then is main merged into staging and develop; validation forms no batch until that merge is in, promotion goes on. The figures, for the reviewer to test: of the last 30 takings of main in the lane's log (2026-12-17T01:27Z to 12-20T01:30Z) 8 met a conflict and owed a repair; r653, one `if` condition both sides changed, held 10 changes back from 01:30Z for an hour and more, most of it waiting for a build slot (497 T31). The session's view, no source behind it: copying the fix onto staging does not clear the conflict, since git still sees two different changes of one line; a real merge of the batch's branch, fix and all, into staging does, and could be made as soon as the fix is written, while the batch is checked again, by the builder who wrote it. For the reviewer: that against today's order, against a fix made on staging first, and against no second long-lived branch at all; what each costs where the batch fails again.

Looked at sooner, at the GM's word of the same day: 497 T42 measures and researches it and puts a recommendation to them; the reviewer reads its record.

New tasks and features straight onto develop, each a file of its own (the GM, 2026-12-19):

<!-- item: RN-220 -->
The GM's words: `specs/497-lane-builder-followups-6/request.md`, "2026-12-19: new tasks straight onto develop (T45, RN-220)", from "I know we've gone back and forth".

A spec-only filing goes onto develop at once where its text merges (468 T192); five of that evening's did not, each adding to the end of the same files, and waited over an hour. T45 mends that, 498 gives each task its file. For the reviewer: how many filings still wait, and does any filing need staging?

Process decisions sorted for the factory's extraction - core, per-repository, or pulled in - with per-repository settings and tags (the GM, 2026-12-20):

<!-- item: RN-221 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-20: process decisions sorted for the factory's extraction, per-repository settings, and tags (RN-221)", from "Here's another thing I would like to talk about".

For later, at the extraction of the process tooling into its own project (`docs/gm-rulings.md`, 2026-12-09), not now: no task is owed (his words). What he expects then:
- each process decision is sorted as core to the general factory, specific to a repository (the maps ones are this repository's), or optional, pulled in by a project that wants it (as a shared library would be);
- numbers, counts and toggles now hard-coded in the decisions become settings per repository, or per user, not global;
- process decisions carry a tag or label saying what kind they are (maps-specific, for one); which tags are useful is open, and he expects they will pay for themselves in several ways.
The reviewer's look: whether a new decision or knob made before the extraction can be told core from repository-specific from what it already says, and where the tags would first earn their keep.

A count or toggle is a setting the orchestrator changes on the GM's word, never a task (the GM, 2026-12-21):

<!-- item: RN-222 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-21: a count or toggle is a setting the orchestrator changes, never a task (RN-222)", from "Then this is something that I see you say a lot".

He saw a task filed each time a count changed (the doc slots, 499 T80; the builders, the compiler slots before) and calls it a red flag. What he expects:
- every integer count or toggle of how much runs at once (builders, doc slots, compiler tokens, the quick compiler lanes and the like) is a setting in a config file the orchestrator changes directly when he asks, no task filed;
- that this is a general rule for the knobs, toggles and settings of every process decision - itself a process decision, or folded into ones that exist;
- the process reviewer holds it as a general part of every review.
Filed at once, high priority: 499 T83 (the settings file and its one command), taking in 499 T80.
The reviewer's look: each knob a decision names - is it changed by a setting, recorded with who asked and why, or does changing it still take code; and whether `make builders-set` (461 T161), the one count already so, is the shape the rest should take.

<!-- item: RN-223 -->
The GM's words: `specs/491-fast-tests/request.md`, "2026-12-21: a unit test over 10 ms, again (RN-223)", from "I think any test over 100ms probably needs to be rewritten".

The second time he has set these bars (the first: RN-201, 489 request.md "2026-12-16: how fast a test should be"): a unit test's norm under 1 ms, over 10 ms a rewrite, over 100 ms a rewrite without question, outside "extremely special circumstances". He expected them to stand as project guidelines already; they stand only as RN-195 and RN-201, and 491's spec leaves the thresholds and the write-time check of a test's time out as this reviewer's to weigh. What came of it: 491 T24, every test in the minutes-long crates that is not a unit test rewritten or moved (not only the slowest), high priority. The reviewer's look: whether the bars become a written project guideline (where a builder writing a test meets them) with the write-time check RN-201 weighed, and the named exceptions it would allow.

<!-- item: RN-224 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-21: re-measure the limits after a change in build efficiency (RN-224)", from "This general process of noting the RAM bottleneck".

The concurrency limits - compiler tokens (8, from 477 T621's 12-16 fit: 3.83 GiB base, 0.235 GiB a rustc), builders (6), the sampler's thresholds - were set from measurements taken before the crate splits (497 T93, 499 T91, 499 T38), which cut what a compile costs in memory; nothing re-measured them after. Meanwhile builds waited on a token 44% of their time at the host's lowest CPU pressure, the limit set by memory, not CPU (a measure-reader, 2026-12-21). What he expects as a standing process: the binding bottleneck (memory now) noted, and every limit set from it re-measured and adjusted after any change in build efficiency, rather than left at the value fitted before it. What came of it: tokens 8 -> 12 for builders started from 14:45Z, then builders 6 -> 7 -> 8, each measured (owed #487, #488 and its re-fit).
The reviewer's look: whether a limit fitted from a measurement names what would move it (its falsifier) and a landing that changes that input re-opens it - a crate split, a build-speed fix, a change to what runs at once - so the re-measurement is the tooling's trigger, not the session's memory.

<!-- item: RN-225 -->
The GM's words: `specs/491-fast-tests/request.md`, "2026-12-21: no test takes gigabytes; heavy integration tests are one-offs (RN-225)", from "obviously no test should be taking up multiple gigabytes".

The occasion was not a suite test: 499 T25's builder checked its fix by hand with an unbounded `script` capture of a live `claude attach`, which reached 4.7 GB before memguard killed it (2026-12-21T14:33Z; 501 T11 files a guard on such captures). His point is general: a test's MEMORY is a bar as much as its time; a test that needs gigabytes is no unit test, and an integration test that heavy never runs at a builder's checks, promotion or validation - it is a one-off, run on purpose. What the guidance holds today: the engine's (`docs/guidance/engine/gate.md`: a placer's unit test first, `tests/gate/` only for what no unit test can replace); for the tooling, time alone - 477 T647's fast tier (under 100 ms serial) and RN-201/RN-223's bars - and no class of test by the resources it takes or where it may run.
The reviewer's look: whether the tooling's guidance names the classes (unit; integration in the tiers; one-off heavy) with a memory bar beside RN-223's time bars, where each class runs, and how a builder's hand check of its own fix is bounded.

<!-- item: RN-226 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-21: a builder's memory logged, then a cap set from it (RN-226)", from "whether there should be some maximum amount of RAM that a single builder is allowed to take up".

A builder at 4.7 GB has "gone haywire" in his sense: not doing what it did not intend, but taking an action whose cost to the shared machine it has not realized. Memory, not CPU, is his concern. The load sampler logs the containers' total and the single largest process every 10 s, but no builder's own memory, so no figure says what a builder normally takes or where a cap belongs; he wants the logging first (sampled, approximate is fine, p10/median/p90 per task beside time, turns and tokens) and the cap decided from it, not reasoned in advance (his guess, "only a couple of gigs ... certainly not more than three", is a guess to test). Filed: 501's per-builder memory task.
The reviewer's look: whether a resource the builders share has a per-builder figure logged and a bar set from it, and whether crossing it reaches the builder as a named warning while it can still change course - before memguard's kill, which reaches it only after.

<!-- item: RN-227 -->
The GM's words: `specs/500-task-procedures-by-kind-4/request.md`, "2026-12-21: the overhaul as a category of work, and why 14 trials have each needed a fix (RN-227)", from "I should ask a broader question about the process decision conversion trials".

Two things. First, a category of work the guidance does not name: the OVERHAUL, a systemic change too expensive to do all at once and redo - here, converting about 100 process decisions to a new layout. Its shape, in his words: figure out how it will work and what it builds toward; a reference change, checked; trials one at a time, each fixing the procedure itself (not bugged, not wasteful, no preventable issues), until satisfied; then the rollout. He expects more overhauls and wants the guidance and the reviewer to know the category. Second, an open question he does not know the answer to: trials 1-14 each found a procedure fix (streak 0, three clean in a row the bar), which he finds excessive, though the faults are getting less severe. Is that normal for a procedure this complicated, or a sign something upstream (the design, the reference change, how a trial's findings are sorted) is wrong? The figures per trial (cost; fixes by class and severity; general tooling vs the conversion's own; repeats): a measure-reader, 2026-12-21, recorded beside the trial streak in 500.
The reviewer's look: whether the overhaul is a named kind with its phases and their exit bars; whether a trial's findings are sorted so a fault in the general tooling the trial merely ran into (the lane, the tick, the filing) does not reset the conversion's streak; whether the curve of fixes per trial, by severity, is tracked and has a stopping rule other than "three clean" (e.g. no BLOCKING fault in N trials, the remaining COST faults fixed in the rollout); and whether trials can be cheaper than a full conversion when the question is the procedure, not the decision.

<!-- item: RN-228 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-21: guess and check vs measure twice, cut once (RN-228)", from "is there really any reason not to just bump the number of builders".

His names for the two ways to change a setting or a procedure: GUESS AND CHECK - make the change, watch, keep or back out - where a wrong guess is cheap, quick to see and undone in one step; MEASURE TWICE, CUT ONCE - measure before changing - where a wrong guess costs real time, turns and tokens, harms what others share, or cannot be undone cheaply. The occasion: I held the builders at 6 pending measurements; he asked what the downside was. Measured, there was none that called for a measurement first: compile memory is bounded by the build-token count, not the builders, so 2 more add about two Claude sessions (shared memory 5.8 GiB of 10 at 15:27Z); the change is one command to undo; memguard is the net. Set to 8 at 15:35Z as guess and check. The trial conversion is his example of the other kind: about 100 decisions, where a fault found after a rollout is redone 100 times (RN-227).
The reviewer's look, recorded in these two names: whether a change was sorted into guess and check or measure twice, cut once by its cost if wrong, its reversibility, its blast radius and how fast a wrong guess shows - and whether a measurement was asked before a cheap, reversible change, or a costly one was tried unmeasured.

<!-- item: RN-229 -->
The GM's words: `specs/500-task-procedures-by-kind-4/request.md`, "2026-12-21: fix causes, not symptoms; the stopping rule stands; the tooling as an experiment (RN-229, RN-230)", from "Is fixing symptoms not causes, like a general thing that we're doing?".

Fix the cause, not the symptom, as the rule in almost all cases ("unless there's some weird one-off"). The evidence that we do otherwise, from the 14 conversion trials (a measure-reader, 2026-12-21): `procedure-close`'s scope refusal fixed eight times, one input at a time; a comment-only change compiled as code, four times; the close-out's stop in a pool tree, fixed by 500 T21 and T28 and met again in trial 14; the fix-round brief's missing-task error twice; and the same day the arbiter on lane-634 found push-checks' refusals filed piecemeal (492 T29 the audit-register part alone) while each cost a 20-minute validation attempt. The pattern: a task is filed from the instance seen and its builder fixes that input. His second point, on the stopping rule: three clean trials in a row stands; a tooling fault that would waste time, turns and tokens across many conversions is fixed before the rollout even when the conversions come out right - the conversion is a long-term project, wanted sooner only so far as it is efficient and spares the weekly usage.
The reviewer's look: whether a fix task names the class of fault and the cause, not only the input that failed, and lists the other sites that share it; whether a fix closes only when the case that found it, and its siblings, pass; and whether a fault found again after its fix landed is tracked as a recurrence that re-opens the cause.

<!-- item: RN-230 -->
The GM's words: `specs/500-task-procedures-by-kind-4/request.md`, "2026-12-21: fix causes, not symptoms; the stopping rule stands; the tooling as an experiment (RN-229, RN-230)", from "Now, as for the procedure fixes, it sounds like".

How he holds the process tooling: an experiment whose result is not known. He is serious about the maps and not ambivalent about the diagram project as first conceived; about the tooling - our own "software factory" - he does not know whether it will pay off, stabilize in a month, or prove more brittle in three, after which he might rip it out and make maps with an off-the-shelf framework (Beads, Gas Town). He would not call that a failure: a null result is a valid result, and learning that re-implementing what large open-source projects did is not worth it for him is a finding; he is enjoying the work and has learned how agentic development works. He wants this sensibility in the project's documentation in time, and wants the process reviewer to help him judge over time whether the tooling decisions are paying off.
The reviewer's look: a standing, periodic account of the tooling's return - what it costs (tokens a week on process vs on maps, faults found per week, recurrences, time to land) against what it buys - its trend, and at what figures switching to an outside framework would be the better call; and whether the root docs say plainly that the maps are the aim and the tooling an experiment in service of them.

<!-- item: RN-231 -->
The GM's words: `specs/495-task-procedures-by-kind-3/request.md`, "2026-12-21: T43 round 1 - the overhaul as a feature-level category; how a checklist answer is made, and how much care it gets (RN-231)", from "Now, I think my other question has to do with these checklist items".

A checklist question exists because it needs judgment - what needs none is enforced by the tooling. Two failures to steer between: the PERFUNCTORY answer, every item ticked without the question considered, which makes the list useless; and the RUNAWAY answer, one question launching a reread of the code and docs or an adversarial review where a cheap look settles it, which balloons the tokens. His example: hooks question 1, "is it needed at all?" - for a hook tied to a live process decision whose code, at a cursory look, does what the rule says, the answer is yes and cheap; question 2, "is a hook the best way?", is read from the rule's own reasoning, and agreed or not. He does not know whether a question should carry directions for how it is settled (a cheap test, a question to ask, an adversarial check, a written justification), and says the lists cannot be rolled out without deciding it.
The reviewer's look: for each question in use, what settles it in the common case and at what cost, what sends it deeper and how far; whether its answers show it was considered (evidence named, not a bare yes) at a cost in proportion; and, from the record of answers over time, which questions catch things, which are always answered the same way, and which cost more than they catch.

