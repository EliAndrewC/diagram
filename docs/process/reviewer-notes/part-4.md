# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 4 of 15

Part 4 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His twelfth message (2026-11-27, the afternoon after): REVIEW ROUNDS AND THE ARBITER as tunable process; each review leaves a RECORD found again; attribution across many changes; checklists that prompt the step back

<!-- item: RN-013 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-2.md`, "RN-013: His twelfth message (2026-11-27, the afternoon after): REVIEW ROUNDS AND THE ARBITER as tunable process; each review leaves a RECORD found again; attribution across many changes; checklists that prompt the step back", from "Other examples of things that I would want the".

What the session found (2026-11-27): no earlier message in this file states the review RECORD as he describes it here - what was
reviewed, when, the reasoning and measurements, any best-practice research, and how a later look would know it worked - so this
message is where that requirement is first written down (his eleventh message's research index is the nearest). The audit
register (`docs/process/audits/`) already holds several of its fields for an adopted optimization: a measurement, a falsifier, a threshold,
a cadence and a last-audited date. The review rounds and arbiter he names today: a check's third round on one subject is a tripwire
owing the `round-arbiter`'s ruling (root CLAUDE.md, "Development workflow"; features 375 and 432); who edits is today the writer, the
reviewer only judging.

## His thirteenth message (2026-11-27, the afternoon after): a LABEL for each process decision, named where it applies, its record in one place

<!-- item: RN-014 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-2.md`, "RN-014: His thirteenth message (2026-11-27, the afternoon after): a LABEL for each process decision, named where it applies, its record in one place", from "One thing that probably is worth adapting from our".

What exists today that is close (2026-11-27; a starting point, not a design): the audit register names each knob it covers by its
constant (`covers: STALE_HOURS`), and the push refuses a new knob no entry covers, so a constant already leads to its record, one
way only - the code's comment does not name the entry; the round arbiter's rulings are cited in code and plans by key
(`ask:449-phase4-slices`); a measured figure in a spec cites `m:<key>` into `measurements.json`. Much of the code still re-explains
a decision in its doc comment (the measurement, the GM's words, the alternatives) in place of naming one record - the duplication
he describes.

## His fourteenth message (2026-11-27, the afternoon after): HOW OFTEN TO COMPILE AND TEST - turns cost time and tokens, but the naive cut makes things worse; a change judged on every metric, at once and days and weeks later, automatically

<!-- item: RN-015 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-3.md`, "RN-015: His fourteenth message (2026-11-27, the afternoon after): HOW OFTEN TO COMPILE AND TEST - turns cost time and tokens, but the naive cut makes things worse; a change judged on every metric, at once and days and weeks later, automatically", from "Now getting back to the actual numbers, We ran".

Caveats on the figures he used, as the session knows them (2026-11-27, after 451 T522): of T417's 40 compiles, 12 are the pool's
prewarm builds, run in the background before or beside the builder's turns, and 9 are clippy's lint passes inside `make
builder-checks`, so the builder asked for about 19 builds; T417 was built in one handout with T352, its lines shared with it
(T514); and T522's split of a compile that did work from a no-op rests on a 1.0 s GUESS until T528 reads cargo's own answer. A
scheduled re-measure of a change - right after, days after, weeks after - does not exist yet; the audit register's `cadence-days`
and `last-audited` are its nearest piece.

## His fifteenth message (2026-11-27, the afternoon after): TOKENS, never dollars - and a model switch must not read as a process change

<!-- item: RN-016 -->
The GM's words: `specs/451-time-retro-and-efficiency/request.md`, "2026-11-27: the tokens split by model (451 T532)", from "Great. Quick question about tokens. First, we are storing".

What the session found (2026-11-27): every token figure the tooling keeps is a raw count read from the transcripts' `usage` fields
(output, fresh input, cache read, cache write), never dollars and never weighted by a model's cost against the weekly quota, so a
day on another model does not multiply the counts. But the counts are not split by model either, and this session alone holds both
(its own transcript: 16,248 calls on `claude-opus-5-5`, 2,583 on `claude-fable-5-2`, each call's `message.model`): a different model
may do the same work in more or fewer tokens, or more or fewer turns, which is a real difference that would read as a process
change if windows are compared without it. So the model in use is one more dimension of a like window (his seventh message), beside
concurrency; any quota or dollar view is computed at read time from a rate table, never stored. Filed as 451 T532: the tokens split
by model in `make task-time`.

## His sixteenth message (2026-11-27, the afternoon after): THE NUMBER OF BUILDERS - a knob the reviewer watches, but settled sooner, in feature 461

<!-- item: RN-017 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-27 (afternoon): the number of builders - measure it and settle on something for now", from "Yeah, what did our measurements show about the number".

What the session measured (2026-11-27, `make sampler-report` over 02:00Z to 15:00Z): `L7R_BUILDERS` is still 3 (a GUESS knob),
but four trees were held about 420 of the 780 minutes and three about 220; memory peaked at 59% of 10 GiB with four held (31% with
three) and no OOM kill; median load 14.3 against 12.5 on 22 cores; CPU stall about 1.04 s a sample with four against 0.69 with
three. Whether four landed more work is not measurable from that night: integration was the bottleneck. Filed as feature 461's
task to measure three against four over like windows once the lane runs, and settle the knob there.
