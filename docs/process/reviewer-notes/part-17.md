# Process reviewer notes, part 17 (the GM's notes of 2026-12-17, RN-207 on)

A guessed number presented as practice, again: how big a crate should be (the GM, 2026-12-17):

<!-- item: RN-207 -->
The GM's words: `specs/491-fast-tests/request.md`, "2026-12-16/17: the total of simultaneous compilers, and why the build work misfired", from "Okay, so you'll be doing a smart version of the split then?".

His questions that morning, in order: "Any reason why only splitting it in half? ... that's still >40k lines of code each, which seems like a lot!"; "What is the best practice for crate size for something like this? Is it 10-20k lines? Or did you just pick that number arbitrarily?"; the line above; then "This should be captured and handed off to our process reviewer notes too."

Context, as it happened: 477 T664 measured each crate's peak compile memory and filed two splits (T703, T704), each "in two by lines" - a sizing guess that brought the projected peaks under a target, not a design analysis. Asked why two, the session wrote "along its natural seams" (no module graph had been looked at), then proposed "about 10-20k lines each" from memory and wrote it into T704 as a target. Only when the GM asked whether that was best practice did a research pass run. It found no standard crate size; the guidance is structural - split by dependency shape (a small vocabulary-only common crate, independent feature crates, a leaf tying them; matklad, https://matklad.github.io/2021/09/04/fast-rust-builds.html: "The most important property of a crate is which crates it doesn't (transitively) depend on"), find the crates that serialize the build with cargo build --timings (the Rust Performance Book: "any large crates that serialize compilation should be broken up"), keep generics off crate boundaries ("accidentally-quadratic" compile times), and beware a split that keeps the same deep shape ("not winning much"). By that guidance the project's l7r_shared (103k lines, 31 dependents) is the anti-pattern itself. T703 was already being built as a two-way line split when this came out; the criteria were added to its line mid-build, and T737 re-splits after it.

Same failure as RN-206, a second time within a day: a design number or mechanism chosen without the "how does the language or build tool already solve this?" step, then stated to the GM as if it were practice. It cost less here because the GM asked early. What to judge: whether RN-206's candidate (a prior-art question in measurement and structural-task briefs, the answer cited) would have caught both - T664's brief asked for a ranking by peak memory and got a split count from a fit, never "how do Rust workspaces split crates?" - and whether a GUESS-labeled figure should be barred from a task line's target until a cited source or a measurement backs it (the house rule "a number no research states is a knob, never a target" already exists for map work; `docs/guidance/research/research-doctrine.md`). The sourced guidance itself is a knob set for the reviewer to keep current (RN-205).

Build-slot queuing: an express lane by predicted length, shortest-first in the wide queue, the lane's width a setting (the GM, 2026-12-18):

<!-- item: RN-208 -->
The GM's words: `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: the queuing talk - an express lane and shortest-first for compiles", from "I think that idle builders sound like the biggest bottleneck right now".

Context, as it happened: the slots (`rust/gate/crates/rustc/src/rustc/slot.rs`) already held a small lane (451 T347), entered by a structural telling ("one crate alone", `kept/alone.rs`), `L7R_BUILD_SLOTS_SMALL` wide (default 1, already an environment knob, not hard-coded), beside two poll-raced wide slots with no FIFO and no ordering by length. No process ident owns the slots' queuing policy (COMPILER_RUNS_SUPERVISED covers test runs). For the reviewer: make it a decision - the lane's entry rule (structural or predicted length), its width as a reviewer-tunable setting, the wide queue's order (race, FIFO or shortest-first with aging), and the predictor - each with the measurements of 2026-12-18 (`queuing-slots.md`, to be filed under docs/records/measurements/) and a remeasure trigger.

How narrow the builders' overlap rule should be (the GM, 2026-12-18):

<!-- item: RN-209 -->
The GM's words: `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: the overlap rule too broad; the talk's holds kept", from "Oh, wow. Yeah, we definitely should be able to have multiple tasks".

The incident: at 2026-12-18 ~15:20Z `make builder-next` passed over 90 open tasks as overlapping 490 T02's held tree at `rust/guard` and `rust/guard/shared` - T02 a process-decision conversion whose only edits there are `PROCESS:` comment lines - and 18 more for 489 T57's one-constant change at `rust/gate/crates/rustc`, with 5 of 9 pool trees free and 4 builders of 6 working. The rule blocks any task naming a held tree's crate or path prefix, so a same-crate change that would merge cleanly waits as if it conflicted. 489 T59 narrows it for now (declared files, or a conversion's comment lines). Why it is crate-wide (`rust/guard/shared/src/builder_queue/policy/held.rs`, 470 T27): on 2026-12-01/02 eight tasks edited `rust/guard/shared/src/tree*` in parallel and 5 of the night's 8 regressions came from that crate (format, lint, a regex limit, a compile break) - the cost a narrower rule must weigh. For the reviewer: make the overlap a decision - its unit (crate, file, hunk, or none with conflicts resolved at hand-in), what a conflict costs when two same-crate tasks do collide (the integrate repairs' history), and a measure of builder-minutes lost to over-broad blocking against conflicts avoided, with a remeasure trigger.

Where coverage runs in the pipeline: builders, promotion or validation only (the GM, 2026-12-18):

<!-- item: RN-210 -->
The GM's words: `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: coverage in builders, the no-edit reruns, tool-crate splits, the lane crate's tests", from "Wait, when you say that coverage builds are happening in builders".

What stands: since 477 T678 (2026-12-17, 550c77db49; his ruling that day that builders run "a more limited form of coverage", on 477 T672's figure that 28 of 35 first-attempt batch reds 2026-12-14..17 were coverage in a crate the batch changed), `make builder-checks` runs `rust cover` over the crates CRATE= names once every other check is green; `BUILDER_COVER=0` leaves it to the landing tier. Measured 2026-12-17 21:00Z..12-18 15:16Z: 101 builder coverage builds (8,384 s, median 75 s, the longest 2-5 min) and 149 coverage runs (5,301 s), 13,685 s, 22% of builders' compile, test and coverage seconds. He held coverage, like lint, to validation for throughput, and asked whether it moved. For the reviewer: weigh builder coverage's cost (that 22%) against the batch reds and ejections it prevents (T672's 28 of 35), and promotion's coverage likewise, as a decision with a remeasure trigger - as lint's placement was (measured, settled at validation).

When the GM's words read as a requirement change: do it, do it and flag it, set it aside and say so, or ask (the GM, 2026-12-18):

<!-- item: RN-211 -->
The GM's words: `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: builder coverage was a misreading; lift the splits and the lane-test chain", from "the thing that I had said yesterday was not intended to imply".

The incident: on 2026-12-17 he said builders run "a more limited form of coverage", meaning builders write tests aiming at 100% coverage without running coverage; 477 T678 read it as a requirement and made `make builder-checks` run `rust cover` over the changed crates (550c77db49). Over 18 hours that was 13,685 s, 22% of builders' compile, test and coverage seconds (RN-210), and it reversed his standing placement of coverage, like lint, at validation, with no one telling him it did. He expects more such phrasings. For the reviewer: a checklist deciding, for words that would change a standing requirement or decision, among (1) do it, (2) do it and tell him it was read as a change and why it is or is not a good idea, (3) do not, and tell him so with the reason, (4) ask through escalation-check - neither literal compliance with a bad reading nor ignoring a good idea. Likely inputs: does it reverse a recorded decision or ruling (here: coverage at validation), what does it cost by measure, is a narrower reading available, is it reversible. "Do the literal thing" (`docs/process/feature-work/part-1.md`) is the rule this would refine.

Which kinds of task still earn the plan review and the validation review (the GM, 2026-12-18):

<!-- item: RN-212 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-18: the task reviews - what they cost, what they catch, by kind of task", from "I would like to talk about our reviewer sub-agents that run every time we do a task".

The reviews predate the builders and their context limits; he asks which still pull their weight and for which kinds of task (his guess: measurement tasks may not need the plan review, and a filing checklist or stronger process decisions might ask its questions cheaper). December's ledger to 12-18: plan reviews 748 passes, 645 CLEAR, 97 BLOCKED (about 13%); validation's batch reviews about 320 passes. The audit (filed in 489 from this note's words) measures, per kind of task, each review's catch rate, the share of catches acted on, and wall and tokens per real catch, from the ledger's own rows; its figures are this note's starting point. For the reviewer: route each review by kind on those figures, as a decision with a remeasure trigger, and weigh a filing checklist against the plan-review pass where the plan step only adds questions known in advance.

The audit's answer (489 T82, `docs/records/measurements/2026-12-18/489-t82-task-reviews/results.md`, 596 landed tasks from 2026-12-08) and what the GM settled on it the same day (the same request, "2026-12-18: the audit's answers - a filing checklist for no-code tasks, validation's review left off"): the plan review stays for code (80 of 631 passes BLOCKED; structural 40%, mechanism 22%, local 9%; 45 of 60 followed blocks led to a source change or a filed task); a filing checklist replaces it for measurement tasks and tasks landing no code (4 of 73 BLOCKED, text alone; 489 T89); validation's batch review, off since 2026-12-09 (477 T290's trial), stays off (10 of its last 60 findings fixed before main; follow-ups 0.61 a landed task against 0.62). He wants this reviewed periodically, as a system. For that review: the same figures by kind again once 489 T88 makes the ledger say what a review caught; what the plan review lets through, which the audit did not measure; whether the checklist's tasks reopen more often than the reviewed ones did; and the trial's two overdue check-ins (492 T07, T08, held for the direction talk).

Whether a check moves to an earlier stage because validation found the fault (the GM, 2026-12-19):

<!-- item: RN-213 -->
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: a check moves earlier only where what slips through breaks develop, not because validation found it", from "Because I am concerned that we do have a recurring pattern here".

The incident: one bad line in a measurement file failed validation's `check process-idents` in four batches on 2026-12-19, and the session filed 494 T74 to run that check at every filing and every promotion as well; 496 T35 asked the same of `make builder-checks`. Both were undone on his words. The earlier case is RN-210 and RN-211 (coverage in builders). For the reviewer: a check added to a builder's run, the filing or promotion states how often what it catches has broken develop for others and what it costs every run; "validation found it" alone is no reason. The other repair is at validation itself: name the right change, show the line, do not rerun on a known fault.

Time, turns and tokens logged for each task (the GM, 2026-12-19):

<!-- item: RN-214 -->
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: time, turns and tokens logged for each task (494 T86)", from "I think that time, turns, and tokens should all be things".

Until then only time was on record; turns and tokens stood in session transcripts, which an agent read by hand for each question. 494 T86 logs a task's totals with the weekly percentage and its account, 494's next task what they went on. For the reviewer: its figures on a task's cost come from these lines, not from transcripts read again. The weight he gives
them (the same request, "2026-12-19: a breakdown of time, turns and tokens beside the task time breakdown (494 T84)", from "time is the
most important factor"): time first, token usage second, turns as far as they move either.

Whether a builder runs its new tests before it writes the code (the GM, 2026-12-19):

<!-- item: RN-215 -->
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: whether running the failing tests before the code earns its compile", from "what do you think about not doing the test-driven development thing".

Measured over 12 hours (`docs/records/measurements/2026-12-19/red-first/results.md`): of 33 tasks that landed code and ran their tests, 5 had a surprise and none changed its design. Three were faults of the test's own setup, which the first run after the code shows as well; one test passed early and stayed as a pin; one, 489 T99's, tested nothing until it was rewritten, and only the early run could show that. The runs took 207 of 4,382 builder minutes, of which 40 to 136 would be saved (an estimate). Decided on his rule: the early run goes, the tests and the 100% coverage stay, and it is kept only for a bug fix whose fault the builder has not seen happen. For the reviewer: make it a decision with a remeasure trigger. Falsifier: tests later found to test nothing, or fixes that did not mend their fault, in tasks with no early run; the measurement did not search for such cases before the change, so a base rate is owed.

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
