# Request: make promotion fast

The GM's words, as he dictated them, copied whole. The headings and the paragraphs outside the quotations are the session's.

STATE: SIGNED OFF by the GM on 2026-12-25, about 2:10 PM ET (last section). What stands above it is the way there; where the two differ, the last
section holds.

## 2026-12-24, about 11:15 AM ET: promotion is to be made fast

The GM, dictated, while the morning's batches went red one after another:

> Wow, so you're saying it might take more than another half hour on top of the hour it's already taken? That seems crazy, right?  I mean, to be clear, I knew that our promotion process was horribly broken, but I didn't realize it was quite that broken. And I don't even just mean this morning. I mean we need to spend a considerable amount of time today making it fast. But yikes. Is there nothing we can do to speed that up, like temporarily as a one-off?

## 2026-12-24, about 11:35 AM ET: working parts held back by a couple of failing tests

> Okay. And if this is just a couple of failing tests and we otherwise know that everything is good, then you're really telling me that we can't just put things on develop now, like the parts that work? We are really, truly blocked on this? I mean, I keep asking, "Can we just expedite this?" And you keep telling me no, and I really just don't understand why not.

The session then moved develop by hand to check-3873's snapshot, at 11:40 AM, and proposed the rule: when a batch fails on a test or two,
rerun those at once; if they pass, promote the batch and report the unreliable test as a fault to fix.

## 2026-12-24, about 11:45 AM ET: this feature, and what comes before its strategy

> That does seem like a good fix to make, but why don't we, instead of making that right away, why don't we file a new feature for speeding up promotions, and then we can make that one of the tasks in it? But this is not a... This is, I guess, like an open feature where I want to wait and see how our promotions have done, and I want to do a more thorough analysis, and then I want to kind of sign off on our general strategy before I have you review the feature plan and such. So go ahead and add that so that it's captured, but then I wanna talk more about it. However, first I want to wait until I have those overnight measurements of the 1:00 a.m. to 7:00 a.m. work that we did. And then I suppose we can also put something similar together for promotions, like how did the overnight promotions go between 1:00 a.m. and 7:00 a.m.? I would really like to know that. And can you give me breakdowns of kind of not just how long they took and what the range was, but also where that time went? How much of it was compiling? How much of it was tool compiling? How much of it was retesting? Et cetera, et cetera. And I'd like to see those numbers on average and on the 10th, 50th, and 90th percentile examples. Thank you.

## What the session saw this morning, for that talk (its observations, not the GM's words, and no strategy)

- check-3872 ran 25.3 minutes and named its five red crates only at its end.
- check-3873 (13 minutes) was red on one test of rustc's that passed on its rerun; check-3874 (7 minutes) on one test of land_filing's,
  its cause not known when this was written.
- After check-3873 no batch ran for about 6 minutes, while develop was probed and the red crate run again.
- A red batch is followed by a new snapshot that runs its checks from the start.
- Hand-fix sessions carrying the critical mark took the compile slot kept for promotion.

The figures for the talk: `numbers.md` in this folder; the night of 2026-12-25 by itself: `night-1225.md`.

## 2026-12-25, about 1:00 AM ET: the "only fast tests" task joins this feature, and when it is picked up

> Can you move the "only fast tests" task  inrto the promotion strategy feature?  I'd like to pick that up tomorrow morning.

### The task, whole (it was 493 T40, moved there from 477 T647; its box is closed there when this feature is filed)

- (moved from 477 T647) [perf] [kind: structural/tooling] [benefit: 40 min/day, docs/records/measurements/2026-12-16/test-speed/] A fast-unit-test tier (477 T624's proposal, docs/records/measurements/2026-12-16/test-speed/results.md): a test is fast when its serial time alone (libtest --report-time, --test-threads=1, load under 30) is under 100 ms - 6,538 of 9,507 Rust tests, 125 s or 4% of the 2,790 s serial sum - and the correctness tier (make rust-changed) runs the fast tests alone, each held to a 1 s ceiling in its parallel run (the measured contention: parallel/serial per-test p90 2.1x at load 12-29, 8.0x at load 50-100), a test over it reported by name, not failed; the 2,969 tests at >=100 ms (lane, land, task, checks' git-and-make worlds) move to validation (make land's gate); tooling: a measure subcommand under rust/gate/crates/measure/ that does what 477 T624's run-binaries.sh and tests-tsv.sh did, and a per-test kind list the rustc crate reads (libtest name filters, as kept/readers.rs passes); GM decision owed first: what the tier gives up (a slow test's red is met at validation, by ejection, not at promotion)

What the session adds for the talk:

- Its figures are of 2026-12-16 (docs/records/measurements/2026-12-16/test-speed/results.md) and are to be taken again: many slow tests were rewritten since (feature 491), and promotion's tests changed.
- On 2026-12-24 most of a batch was compiling: in check-3911 (16.4 minutes, 26 crates) the crates' own test times added up to about 3.5 minutes, in check-3912 (15.9 minutes, 30 crates) to about 3. Slow tests left out save at most that.
- The slow tests were to move to validation, which is off: until it is on again they would run nowhere after a builder's own tests.

## 2026-12-25, about 12:00 PM ET: a filing never compiles or tests anything - THE FIRST THING TO FIX

> Oh, yeah. Also what does it mean filings promoting since 11:57 in my status line? Like, it says testing. Does that mean that when we file new tasks, that that kicks off the compiler to run tests as part of the promotion? Surely that shouldn't be a thing that we do. We should add that to the promotion cleanup feature as a really high priority thing to fix, like maybe the first thing that we fix.

What was found: a filing of NEW task files goes onto develop at once and tests nothing (468 T186). One that EDITS a task file that stands waits
for a batch. check-3995 held nine edited task files and nothing else, and compiled three crates whose tests read files of specs/
(l7r_gate_process_checks, l7r_gate_program_checks, l7r_gate_program_measure). Of the 120 batches since 2026-12-24T17Z, 5 held files of specs/ alone.
Filed as a standalone task too, so that it is built without waiting for this feature's strategy.

## 2026-12-25, about 2:00 PM ET: on the five points the session proposed

> I thought `Don't let one bad change hold up the good ones` was already how it worked - is it not?!
>
> Running the checks that take seconds first does seem good, as does re-running failed tests right away to catch flaky tests.
>
> Retesting only what failed also seems good - I think we already do that on validation.
>
> Working on compiling less seems like something not specificto validation though, since wouldn't that help builders too?  That feels like it shouldn't be part of this feature unless it has to do with promotion-specific aspects of building.

## 2026-12-25, about 2:10 PM ET: the strategy signed off

The session answered that promotion already takes the bad change out and tries again without it, and that reruns after a red mostly reuse what
passed, so both leave the strategy; compiling less leaves it too, but for what is specific to promotion. What it proposed instead:

1. Rerun a failed test right away, by itself. If it passes, promote the batch and report the flaky test.
2. Run the checks that take seconds first. Today at least one of them still runs after all the compiling.
3. When no change caused the failure, say so within minutes, and don't blame or hold up anyone's change: what is already on develop is tested, and if it fails there too, the batch isn't at fault.
4. Find out where the time goes after a failure, starting with this morning's 24-minute wait, and fix only what turns up.

The GM:

> sounds good please proceed with that
