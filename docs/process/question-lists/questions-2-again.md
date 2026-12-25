# Questions asked again

The second part of [questions-2.md](questions-2.md), which says how its sources are named. The GM signed the lists off
on 2026-12-22 (495 T43), this page with them (written by 495 T39, 2026-12-19). No tool reads it.

Each question stands in [questions-1.md](questions-1.md), in the same words. What follows it is what the later sources add.

## Every type

- **Is it what was asked for?** He asked for a shared limit on compilers and got a fixed share for each build. That met the words and
  made promotion's builds three to five times slower. His standard is the spirit, not the letter. (RN-206)
- **Has the GM already ruled on this?** Lint in the builders, again. (reversed: check-tier-checks)
- **Does it help the work as a whole, or only one task or one number?** The same worry, with the old hourly reviewer again. (RN-121)
- **What does it cost in time, tokens, machine and quality, and is that a fair trade?** A cheaper model read 2.7 times as much, took
  2.7 times as long, and cut a question the GM had answered. (declined: escalation-sonnet)
- **What will show later whether it worked, and when do we look?** On 2026-11-26, 254 of 267 things in force had no record of it. (RN-136)
- **Do we keep changing this, or keep undoing changes like it?** A hook that kept the session busy was retired, and one like it was
  back three days later. (reversed: pool-idle-queue)
- **Was this number ever measured, and has anything around it changed since?** "Two builders at once" had no measurement behind it.
  (RN-125, RN-126)
- **What do others already do?** It was missed twice within a day: for limiting compilers, and for the size of a code package.
  (RN-206, RN-207)
- **Does it depend on the session remembering?** Three promises were dropped or left open in one day. Four faults stood unfiled until
  he asked. (RN-130, RN-155, RN-158, RN-163)

## Hook

- **What does it cost on an ordinary day, in turns, seconds and tokens?** The hook that runs when a session stops went from 0.13 to
  10.2 seconds in a month. It has crept up each time nobody watched. (RN-196)
- **Does it fire only now and then, and how often is its way round used?** One way round was used 158 times against 354 changes. In 7
  of 12 looked at, nothing had been blocking. (reversed: plan-gate-escape)
- **Can the session do what it asks, and does one answer clear it?** A reminder about a pause the session had chosen came more than
  once. A builder was refused twice before it found the form the hook wanted. (reversed: lane-hold, sites 3)
- **Which copy of the hook do sessions run, and how does a fix reach them?** Three fixes waited behind a stall of 2 hours 40 minutes.
  (RN-116, RN-183)

## Lane

- **If this stops moving, what notices?** Work stood still for about 16 hours one day, and stopped again the next. The GM found it both times.
  (RN-188)
- **Is there a quick way through for something urgent, is it really quick, and was it used when it should have been?** The urgent
  route still ran the full 11-minute check. Nobody has judged whether each use was right. (RN-117, RN-156, RN-162)
- **Is it slower than it used to be, and what makes the slow ones slow?** Promotion had grown to 20 to 40 minutes. One set of tests
  went from 9 to 487 seconds. Nothing was watching either. Also: Check. (RN-192, RN-193)
- **Is one repair for several failures better than one each, and should it start at once or wait for the full list?** He settled the
  first half: one. (RN-114)

## Task handling

- **Is the fixed cost larger than the work, and would it go better joined to another task?** Joining small tasks was measured: 1.6 to
  6.4 hours saved of 285, so it was dropped. But whole builders were sent for one comment line, and for a page 240 bytes too long.
  (RN-118, RN-182, reversed: builder-brief-command, verdict 3, verdict 5, verdict 7)
- **Do tasks running side by side touch the same code?** In the first trials two builders filed the same task number, twice. (RN-138)
- **How many builders finish the most work on this machine?** Still open: the records could not say whether a fifth helped. (RN-125,
  RN-154, RN-197)
- **Is a fresh builder better than one that has just finished a task?** Still never measured. (RN-119, RN-170)
- **How large may a feature grow, and who reads its files whole?** One passed 600 tasks. What agents are handed had stayed about the
  same, except for the file of his words. A limit of 100 stands until someone looks. (RN-146, RN-149, RN-176, RN-199)
- **Must the main session do this itself, or could an agent, a saved workflow or a script?** An agent was written to close out one kind
  of task and was replaced by a script the next day. Most of the session's turns still answer routine notices. (RN-135, RN-191,
  reversed: close-out-cycle)
- **In what an agent is given to read, does the part that never changes come first?** Now his standing rule. (RN-111)

## Check

- **How often does it catch a real fault, and is that worth its time?** Running new tests before the code exists surprised 5 of 33
  tasks and changed no design. The GM dropped the early run. (RN-128, RN-215)
- **Which stage should run it: what harm is done if the next stage finds the fault instead?** The question that comes back most. Checks
  were moved earlier again and again because a later stage had found something. His answer: only if the fault breaks others' work.
  Also: Lane, Review. (RN-127, RN-157, RN-164, RN-167, RN-174, RN-175, RN-210, RN-213, declined: first-attempt-lint-cover-reds,
  reversed: review-tier)
- **After a fix, what is run again that the fix could not have broken?** He ruled that only what the fix touched is run again. The
  first version went wrong once, at a cost of 11.8 minutes. (RN-113)
- **Does it hold something shared while not using it?** One kind of build held both of the large build places, and measuring showed
  that it needed one. (reversed: cover-one-wide-slot)

## Review

- **Can the reviewer see the facts that would show the mistake, without their being buried?** Given less to read, the check on what
  reaches the GM missed three things it had caught before. (declined: escalation-narrow-bundle)
- **Would it have caught the mistakes we already know, and others like them?** No review was placed to see the compiler mistake. He
  wants a known mistake planted as a test. (RN-184, RN-206)
- **How deep and how often should it look, given what it finds?** The plan review blocked 40% of large changes and 9% of small ones.
  Where no code landed, it blocked 4 of 73 and changed only text. (RN-212)
- **How many rounds, who makes the edits, and who settles a dispute?** Later rounds do not find fewer: 31, 29, then 17 in one case and
  22, 9, then 16 in another. In the first trial 27 of 31 late findings were on text already read. (conversion 16, conversion 17)
- **Is each point answered with evidence, gathered by someone other than the judge?** Agreed since: one agent measures and another
  judges. (RN-184)

## Measurement

- **Does the figure measure what its name says?** A report showed fewer builds than test runs, which cannot be. Lint and early builds
  had been left out. (RN-142)
- **Are the two figures the same kind of thing?** Minutes of machine time were set against minutes of repair to keep lint in the
  builders. (reversed: check-tier-checks)
- **Was as much going on both times, on the same model?** One session used two models, and the report did not tell them apart. A rule
  for "a like period" was later so strict that no period passed. (RN-145, RN-148, RN-152, RN-159, reversed: likeness-test-bands)

## Speed-up

- **Is this what holds everything up now, and can it be avoided?** The report of where the time goes put 206 of 208 minutes under
  "other". (RN-121)
- **Does anything wait for the minutes it saves?** Research looked like half the day and held up nothing. (RN-122)
- **Did the whole get faster, or did the time move elsewhere?** The compiler change was never checked against promotion's time, and so
  stood while that got worse. (RN-206)

## Move

- **What still uses the old place or the old arrangement?** A search by name alone missed places that follow a rule without naming
  it. (conversion 7)
