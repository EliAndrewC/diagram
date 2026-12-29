# What we found, for a reader from another project

**Load this file when:** you work with Claude Code on something else and want what this project learned about tokens, time, measuring, reviews
and rules. Nothing here has to be run. A session of this project has no need of it.

This project draws maps with a program, and nearly all its code is written by Claude Code: one session hands out tasks, up to a dozen agents
each build one in a tree of their own, other agents review, and a script merges. The findings below should hold for Claude Code work of
any kind. The last section lists what is only ours. **Take the reasoning and measure again: the figures are this project's, from 2026.**

Words used here: a **builder** is an agent that builds one task; a **hook** is a program Claude Code runs at each tool call, which can refuse
it; **price** is tokens weighed by list price, a fresh input token being 1, one written to the cache 1.25 (kept 5 minutes) or 2 (an hour), one
read from it 0.05 to 0.1 by model, and one written by the model 5.

How sure each finding is:

- **Counted**: from many cases in logs or transcripts.
- **Small**: a trial or sample of few cases, or read by one judge.
- **Unsure**: early, worked out and not measured after, or with something else changing beside it.
- **Judgment**: reasoned from cases, with no figure that proves it.

## Saving tokens

**What enters a context costs more than reading it again.** Of a builder's price 46% was writing new text to the cache, 32% reading it again
and 22% what the model wrote. So fewer words read and printed help more than fewer turns, though both help. *Counted: 409 builders, one day.*
[Where the tokens go](TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/results.md)

**Put what never changes first, and what changes last.** The cache matches from the first byte, so a date, a path or a task's number near
the top makes everything after it a fresh write. Moving fixed text into the system prompt and dropping unused skills and connectors took 53%
off the input cost of a builder's first request, and 23% off a reviewer's. *Small: measured on first requests, not whole runs.*
[Decision](AGENT_SHARED_PROMPT_IN_FILE/why.md)

**Give a job that recurs an agent file of its own.** Sent again within the cache's five minutes, a defined agent wrote 2,300 to 3,100 tokens
fresh; a general-purpose agent given the same work in its prompt wrote 29,000. Text that two launch prompts share is paid for twice, and in the
agent file once. *Counted: one of the two tables holds 42 pairs.* [Decision](AGENT_SHARED_PROMPT_IN_FILE/why.md)

**Look at what a launch carries unasked.** The list of all available agents was a fifth of a builder's opening, about 6,000 tokens, and
builders used nine of them; denying the rest took them off the list. An agent can also be started without the project's `CLAUDE.md`, if its own
file then says what it needs; the cost is that a rule now stands in two places. *The size was measured on real launches; the saving a day is
worked out, so Unsure.* [Measurement](AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s2556-headless-launch/results.md),
[decision](AGENT_OMITS_ROOT_CLAUDE_MD/why.md)

**Keep a cache for an hour only where the agent waits.** Of 253 runs of agents that were not builders, 226 would have cost less at 5
minutes. Builders were the other way about while they waited long on compiles, and changed sides when the waits got short. *Unsure: past
calls priced again, not a trial.* [Measurement](AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/builders-cache-life/results.md)

**Do not start several alike agents in the same second.** None can read what the first has not yet written: 48 of 221 cold first calls wrote an
opening that another was just writing. Start one, wait for its first answer, then the rest. *Counted: one day.*
[Measurement](AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s2676-cold-starts/results.md)

**Send lookups you already need in one message.** In one session 104 short calls did 29 seconds of work and took about 23 minutes, since each
turn is a round trip. Written advice alone was followed in none of 139 calls, so a hook now gives a notice and then refuses. A lookup that
depends on the last one's result still waits for it. *Counted for the cost; the hook's thresholds are guesses.*
[Decision](TOOL_CALLS_BATCHED/why.md), [history](TOOL_CALLS_BATCHED/history.md)

**Stop a long context and hand over in writing.** Past 300,000 tokens a fresh agent working from a handoff file used about a third fewer
tokens than one that ran on; the time was a wash. Better still, brief less: of builders given four jobs or more 52% had to hand over, against 16
to 22% of those given one to three. *Counted: 61,271 turns; the second figure is from 97 builders.* [Audit](audits/builders-context-cap.md)

**Try lower effort before a cheaper model.** At low effort a finished task cost 23.7% less than at medium at the same sizes (95% range 15 to
31%), with no more second builders, failed merges or early bugs shown. *Unsure: 78 tasks in one evening, and bugs that take days to be found
had not had their days.* [First look](CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2560-low-first-look/results.md)

**Move a check to a cheaper model one check at a time, on cases whose answer you know.** On Sonnet the review of a plan was right in 9 of 9 runs
for 37% less; two other checks failed the same test, one by refusing a sound page in 5 of 6 runs. That one later gave a steady verdict, as Opus did, once a
program did its sums and its question was narrower. *Small: three plans, one of them sound; the 9 runs still leave room for misses.*
[Trial](CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6/results.md),
[what was made of it](CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2647-model-effort-sheet/results.md)

**Name the model when you send an agent.** One that names none runs on the session's, and nothing says so: 72 general agents had gone out that
way, 62 on the dearest model. For reading and extracting, Sonnet copied a table exactly as Opus had; Haiku mixed up two columns. *Small: the model
comparison is one table.* [Decision](AGENT_MODEL_BY_WORK_KIND/why.md)

**Three savings that were not worth it.** Each looked sound until it was counted:

- *Shorter hook messages.* Their words were 0.7% of the price; the extra turns that refusals force were over three times that. Stop the
  needless refusal first. *Counted: ten days.* [Audit](audits/hook-output-cost.md)
- *One short page of rules for small changes.* Reading the rules took 9 of the 228 seconds to the first edit. *Counted: 41 builders.*
  [Audit](audits/declined-short-builder-page.md)
- *A terser main session.* It wrote about 8% of the day's output, most of it not replies. *Counted: one day.*
  [Audit](audits/declined-terse-output-style.md)

## Where a task's time goes

**Count the minutes something waited, apart from the minutes something ran.** With agents side by side, summed minutes pass the clock and say
nothing of what held a task up. A minute blocks if the task's next step needs its result; report both, and never add them. *Judgment; the
defaults that decide it are guesses at about 90%.* [How we do it](measurement/part-1.md)

**The bottleneck moves, so measure again before each speed-up.** An early profile put 78% of the time in the model's turns. Months later, for
builders, those were 8%, and waiting for a compiler and compiling were 59%. Faster compiles had not made builders faster: the middle one took 25.6
minutes the day before them and 40.5 the day after; what else changed between the two days was not held still. *Counted: 113 builders for the later
split; the profile and the two days are Unsure.*
[Audit](audits/builder-wall-split.md)

**A step added for every agent is paid for at every run, so its author should not be the judge of it.** One small step cost about 55 hours of
waiting in a day, which its author had not named. Five steps taken out of the builders had cost some 800 minutes a day, waits included; each
fault they looked for is now caught later or by a tool. *Counted: one day.* [Decision](BUILDER_STEP_WEIGHED/why.md),
[the five steps](audits/builder-steps-taken-out.md)

**Run a check at the latest stage that can hold it.** Early, it runs once an agent and others wait; late, once a batch. Move it earlier only when
what slips past keeps breaking the shared branch: we did so for direct callers of changed code, after three changes in a day broke four packages they had not
touched. *Judgment, with that one case.* [Decision](CHECK_RUN_AT_LATEST_STAGE/why.md)

**Do not poll.** A loop that sleeps and looks spends a turn on each look, learns late, and can wait on something that never comes. Run the
work in the background and act on its notice. *Judgment.* [Decision](NO_POLLING/why.md)

**The least to record**, to answer such questions later: one line for each hook event, the transcripts Claude Code already writes, start and
end of each phase of long commands, and when each merge request opened and merged. *A proposal: we have not built it elsewhere.*
[Section 9, for merge requests](measurement/part-3.md)

## Measuring a change before keeping it

**Say first what should get better, and one thing that must not get worse.** A loss is seen only where someone looks for it. Tasks finished
and lines of code are evidence, never the aim: tasks cut in half would double the count. *Judgment.*
[Decision](NO_SINGLE_MEASURE_IS_THE_AIM/why.md)

**Split a trial by something settled beforehand, and compare the halves before it starts.** We split by a digit of the task's number and first checked
that the halves cost the same when nothing differed: -4.3%, range -18 to +12%. That also tells how many tasks are needed: about 340 a side
to see a saving of 15%. One day against the next was turned down, since days differ in their work and in how full the machine is.
*Counted: 375 past tasks.* [Audit](audits/builder-effort.md)

**Read the cases behind a bad count.** Of 40 tasks that a later bug named, 33 were only mentioned in it and 7 were at fault. Four second builders
on low effort looked like its price; none was shown to be. *Small: one reader.*
[Measurement](CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2560-low-first-look/results.md)

**A replay of the past is not a trial.** We tuned a limit on how much an agent may read in one call by replaying old refusals. The replay promised 0.87
refused turns a builder and 1.70 came; agents behave otherwise under a new limit. The next setting was again chosen by replay, so its
gain is not shown either. *Unsure, and told as such.*
[Measurement](BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2538-read-bar/results.md)

**Try every measure and check on a case whose answer you know, and count what it looked at.** One check had for two weeks judged only files that no
longer mattered, and passed. A check that never ran looks just like one that passed. *Judgment, from cases.*
[Decision](CHECK_PROVEN_TO_FIRE/why.md)

**Write down what you turned down, and what would reopen it.** Each decision carries its figure, the command that gave it, and what makes it due to be
measured again. Without that the same idea returns as new. *Judgment.* [The register](audits/audit-register.md),
[decision](DECISION_REMEASURED_AT_TRIGGER/why.md)

## Reviews, by kind and size

**A review of a small change seldom finds anything.** Reviews of the plan behind a change, by the lines of code it came to:

| lines | reviews | a serious fault | an edge case |
|---|---|---|---|
| under 50 | 360 | 2% | 5% |
| 50 to 99 | 216 | 3% | 10% |
| 100 and more | 620 | 8% | 16% |

We set the bar first, 5% serious or 20% edge cases, and now review from 100 lines on. The price is one or two serious faults a day found later or not at
all. *Counted: 1,196 reviews in 8 days, classed by one reader; what the reviews missed is not seen.*
[Measurement](PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-26/s1836-review-by-size/results.md)

**Build while the plan is reviewed.** Of 301 tasks 74% passed at the first round, and of 69 blocked ones that could be read, 5 had built work
undone. Waiting would have cost more. *Counted.* [Audit](audits/building-before-review-clears.md)

**Another round is earned by harm, not by findings.** Of 20 third rounds 2 found something serious, both after a second round that had. A finding
that names no harm is fixed without a new review, and past a cap a separate agent rules whether to go on. *Small: 20 read by one reader.*
[Measurement](PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-28/s2633-third-rounds/results.md),
[the arbiter](ROUND_ARBITER_RULES_AT_TRIPWIRE/why.md)

**A later round reads what changed.** Told to read the diff and the passages that share its terms, two rounds took 109 and 102 seconds, against
229 and 160 for full ones. *Small: four runs.* [Decision](LATER_ROUND_READS_DIFF/why.md)

**Let a script find what a script can**, before the review: a quotation that is not in its source, a figure with no method. A review sent
back for those has judged nothing. *Judgment.* [Decision](PLAN_LINTED_BEFORE_REVIEW/why.md)

**One thing to a reviewer, the reviewers side by side, and the text left alone meanwhile.** One agent given four maps was the longest wait of its feature,
11 of 36 minutes. One page went through four rounds of five to seven checks because it was edited while they ran. *Two cases.*
[One each](REVIEW_ONE_UNIT_PER_DISPATCH/why.md), [frozen text](CHECKS_DECIDE_THEN_FREEZE/why.md)

**A reviewer disagrees with itself.** Four runs of Opus on eight cases split on five. So one run proves little, and a cheaper check is
judged by its ruling on every case, not by finding the same things. *Small.*
[Trial](CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6/results.md), [decision](CHEAPER_CHECK_PROVED/why.md)

**Reviews grow dear unseen.** A middle plan review went from 40,000 to 249,000 of price in three days, as it was asked to read more history; reviews
were then 16% of a day. *Counted.* [Where the tokens go](TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/results.md)

## Rules kept with their reasons

**Keep the rule, its reasons and its history in three files.** The rule is short, since it is read often; the reasons tell when it does not fit; the
history holds what was weighed. Readers given only a decision's files were quizzed: without the history they could not answer 46 of 114
questions, with it 38 of 297. *Counted, on questions of our own writing.* [Decision](DECISION_TESTED_BY_BLIND_QUIZ/why.md)

**Before mending, look for the earlier attempts at the same trouble.** The same trouble was mended several times, each time as if it were the first. A
change now names its rule, and the tool prints what was tried there. *Judgment; it also made reviews dearer, see above.*
[Decision](PROCESS_CHANGE_NAMES_ITS_RULE/why.md)

**Log each refusal, and each time it is escaped, with the reason.** One rule was escaped 64% of the times it acted, another 90%. Such a rule
refuses sound work or is being dodged: change it, or drop it. *Counted; whether each escape was right was not read.*
[Audit](audits/often-escaped-rules.md)

**Ask of a rule what it catches.** Running new tests before the code took 207 of 4,382 builder minutes; in 33 tasks it surprised 5 and changed no design. We kept
it only for a bug nobody has seen happen. It had shown one test that tested nothing, and how many such now slip by is not
known. *Small.* [Audit](audits/red-first-dropped.md)

**Make a folder's `CLAUDE.md` an index.** It is loaded whole when any file under it is read, so it says what is there and when to open it. For a file that only
grows, give agents a command that answers from it: reading one 170 KB list by hand had carried about 16 million tokens. *Counted for the list;
the rest is judgment.* [Index](FOLDER_GUIDE_IS_AN_INDEX/why.md), [large files](LARGE_FILE_EDITED_BY_TOOL/why.md)

**Fix the cause wherever it reaches, not the case that was reported.** An agent left to a task mends the input it was shown, and the next input brings
the fault back. Ask for the cause and its other sites in writing, before the fix. *Judgment.* [Decision](FAULT_FIXED_AT_ITS_CAUSE/why.md)

## Ours alone: do not copy

- **The laptop's**: how many builders and compilers run at once, the limits on memory, disk and power, every time in seconds. The
  same work ran at half speed on some of its cores. [Known limits](measurement/part-3.md)
- **Rust's**: build and lint settings, shared build caches, trees compiled ahead, how packages are split.
  [Settings](RUST_BUILD_SETTINGS/CLAUDE.md)
- **The maps'**: every decision on drawing, on historical sources and on the pages about them. [Example](MAPS_DRAWN_TRUE_SIZE/)
- **Our lane's**: the two branches before `main`, the batches, how a failing change is found and taken out, the runner that starts builders. It
  answers a dozen agents handing in at once; with one or two, an ordinary merge queue should do (a guess). [Trees and branches](worktrees.md)
- **The numbers in the rules**: thresholds marked GUESS were never measured, and those marked MEASURED were measured here.
- **The amount of process**: some 300 decisions, reached by one project in months of heavy use. Start with a log of where time and tokens go,
  and add a rule when something has gone wrong.

Written 2026-12-28 from the decisions' own files; a figure that differs from its link is wrong here, and the link is right.
