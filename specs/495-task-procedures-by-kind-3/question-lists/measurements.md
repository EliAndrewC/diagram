# The question list for a measurement

A draft for the GM's review (495 T41, 2026-12-19). Nothing reads this file, and nothing is in force until he signs it off.

A measurement is work whose result is a figure someone will rely on, or a change to a tool that produces such figures
([types.md](types.md)). Each of the ten questions is answered with the evidence named under it; "yes" or "no" alone is not an answer.
The first two are asked before the work starts, because the answer may be not to do it.

| # | The question | When | One figure | Two compared | A tool |
|---|---|---|---|---|---|
| 1 | What will be decided from it? | before | yes | yes | yes |
| 2 | Can something already tell us, and is it worth what it ties up? | before | yes | yes | yes |
| 3 | What exactly is being counted, and does the name say so? | after | yes | yes | yes |
| 4 | Which cases were counted, out of how many, and what was left out? | both | yes | yes | yes |
| 5 | Is everything in its right place, and do the parts add up? | after | yes | yes | yes |
| 6 | Are the two things compared alike? | both | no | yes | no |
| 7 | Is every number measured, or is one a guess? | after | yes | yes | no |
| 8 | Could one odd case or chance explain it, and how much of the whole is it? | after | yes | yes | no |
| 9 | Can someone else get the same figure, and has anyone checked it? | after | yes | yes | yes |
| 10 | Is everything that was asked answered, and the rest written down? | after | yes | yes | yes |

# The questions

## 1. What will be decided from it?

- **Evidence**: the decision, and the one figure that will settle it, named before the start. What answer would lead to which choice.
  Any other figure watched is given the limit at which it would stop the work. The tasks that wait for the result, and what it waits
  for itself.
- **What happened**: more builders at once were tried, and taken back over memory. Tasks finished, the thing we wanted more
  of, was not the figure that decided.
- **It would have caught**: those trials, before they began.
- **From**: RN-072; the filing checklist's third item.

## 2. Can something already tell us, and is it worth what it ties up?

- **Evidence**: the tools and records looked at first, and what each could not say. For anything that builds code, how long it will
  run and how many times.
- **What happened**: one measurement was still building the whole project, over and over, more than an hour and a half after it began.
  It probably slowed the other builders too. Done the other way, 9,507 tests were timed from what the test tool already prints.
- **It would have caught**: the repeated builds. The builder was told in the end to finish with one run of each kind.
- **From**: RN-084, RN-143, RN-203.

## 3. What exactly is being counted, and does the name say so?

- **Evidence**: one sentence saying what is counted and what is not. About ten of the things counted, read by hand. The name it has
  wherever it is told to anyone, which must not say more, or less, than that sentence.
- **What happened**: a report's "compiles" left out the code checker's runs and the builds made in advance. The GM noticed, because
  it showed fewer compiles than test runs.
- **It would have caught**: that report, when it was written.
- **From**: RN-009, RN-142; the GM's "what we are measuring".

## 4. Which cases were counted, out of how many, and what was left out?

- **Evidence**: how many there are, how many were read, and how they were chosen. The period, with its start and end. What was left
  out, such as costs that come later and work that was rescued by hand. Whether the count can still change.
- **What happened**: a check was priced by the 3 faults that got past it, and not by the 20 it had caught.
- **It would have caught**: that price.
- **From**: RN-019, RN-062, RN-112, RN-171; conversion 20; the filing checklist's second item.

## 5. Is everything in its right place, and do the parts add up?

- **Evidence**: the parts added together, beside a total found another way. How much could not be placed. No part is larger than it
  could possibly be.
- **What happened**: 648 lines about one tree's runs were filed under no task, so a report on that work missed them.
- **It would have caught**: the missing lines, as runs that belonged to nobody.
- **From**: RN-131, RN-142, RN-144.

## 6. Are the two things compared alike?

- **Evidence**: for each side, what its minutes hold up, the size of the work, how much else was running, and which model did
  it. What else changed between the two. If both ways could have been tried at random, whether they were.
- **What happened**: minutes that held up the next task were set against minutes that held up nothing. A good change was nearly
  dropped.
- **It would have caught**: that comparison.
- **From**: RN-008, RN-013, RN-016, RN-036, RN-037, RN-040, RN-048, RN-075, RN-076, RN-080, RN-106, RN-110, RN-145, RN-147,
  RN-148, RN-150, RN-152, RN-153, RN-159, RN-165; reversed: check-tier-checks, likeness-test-bands.

## 7. Is every number measured, or is one a guess?

- **Evidence**: beside each number, where it was read, or the word "guess". A number told from memory is a guess.
- **What happened**: three repairs were said to have cost 45 to 90 minutes, in the same breath as figures that had been measured. They
  had cost about 25, and the records to show it were on disk.
- **It would have caught**: the 45 to 90 minutes.
- **From**: RN-046, RN-059, RN-060; conversion 6, conversion 10, conversion 18, verdict 4.

## 8. Could one odd case or chance explain it, and how much of the whole is it?

- **Evidence**: the middle value and the largest one beside the total, and the total without its largest. For a difference, how much the
  same thing varies when nothing has changed. The share of the whole.
- **What happened**: one test that hung was 273.5 of 317 minutes, and the wrong cause was named. Another time repairs were said to
  take more builder time than new work. They took 3%.
- **It would have caught**: both.
- **From**: RN-021, RN-022, RN-046; declined: rust-compile-levers, build-levers.

## 9. Can someone else get the same figure, and has anyone checked it?

- **Evidence**: the one command that gives it again, and where it is explained. For a figure someone is about to act on, who went
  back to its source, other than whoever made it, and what they found.
- **What happened**: three figures from one report were relied on and had to be corrected by later builders. And in one month 249
  scripts were saved, and no later measurement ran one as a tool.
- **It would have caught**: the three figures, when they were first relied on.
- **From**: RN-055, RN-056, RN-062, RN-063, RN-099, RN-100, RN-185.

## 10. Is everything that was asked answered, and the rest written down?

- **Evidence**: each part of the request, with where its answer is. Anything not answered, with its own task. What was decided,
  including what was turned down and what would change our mind.
- **What happened**: two tasks were marked done by measurements that had finished neither. Three ideas were measured and
  dropped, with no record until the GM asked.
- **It would have caught**: all five.
- **From**: 461 T83 and T148 (`scripts/container/builder/measurement.md`); RN-136; the filing checklist's first and fourth items.

# What becomes of the filing checklist

Since 2026-12-18 a measurement has answered four short questions in place of a review of its plan. Three are answered when the task
is filed and the last when it is done. A tool checks that each is filled in. This list holds all four, so nobody should be asked both:

| The filing checklist's item | Here |
|---|---|
| Every figure the line names | 10 |
| The population and the share sampled | 4 |
| What it must run before | 1 |
| What is left and where filed | 10 |

If the GM signs this off:

- **For a measurement**, this list takes the checklist's place, once the tool checks these answers as it now checks those. Until that
  day the checklist stays as it is.
- **For other work that changes no code**, such as a written rule, the checklist stays. Most of this list would make no sense there.
- **A measurement that changes code**, as a new reporting tool does, keeps its plan review and answers this list as well.

# Tried on five past cases

This was done on paper, from the records. All five are figures that were wrong or said the wrong thing. The first two were named in the
task, and question 3 was partly written from the second, which proves little. The other three were chosen because no question was
written from them, and each went wrong in a different way.

| Case | What went wrong | Caught by |
|---|---|---|
| **The "lint" row that was compiling** (2026-12-19) | The GM was told builders had spent 214 minutes on "Lint and format". He asked about lint in the builders. It was nearly all a check that other code still compiles. | **3**, but only if it is asked of the message to him |
| **The "compiles" that were not all of them** (451 T522) | A report showed 19 compiles and 28 test runs for one task. Two kinds of compile were missing from the 19. | **3** |
| **The reviewers who seemed too harsh** (479 T13) | Three reviewers looked much too harsh. Each time a dispute ended with the work accepted, it was counted as the reviewer being wrong. Of 8 read in full, 7 had said the reviewer was right. | **3** |
| **The wait that was always there** (494 T89) | A report's largest wait was 5,760 minutes. That is 8 builders' trees waiting for every minute of 12 hours. It counted minutes when nothing was waiting. | **5** |
| **The date that moved** (472 T24) | A tool's starting point was called exact, and its count came within 0.1% of an earlier one. The start was a date with no time, which was read as a different moment depending on when the tool was run. | **none** |

What the trial shows:

- **Four of the five were caught, but only two of the three that count.**
- **The lint row went wrong after the measuring was over.** The agent that measured it had called the row "lint, format, cargo
  check". The session shortened that when it passed the figure on. It was never a task, so a list attached to tasks would not have
  been asked. This is put to the GM below.
- **The harsh reviewers** were found before anyone acted on them, by reading the 8. Question 3 asks for that reading every time.
- **The moving date shows a gap.** Nothing here asks whether the tool itself is right, and close agreement looked like proof. It did
  little harm: the count moved by about 0.1%. But the reviewer who found it had counted again his own way, and put the tool as much
  as 11% out. That did not hold up either. This is put to the GM below.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long ten answers take. That needs real use.

# What was left out, and where it went

The two collections hold 23 questions under Measurement and 4 under other types that name it as well. Of these 27, 25 are in the list,
joined where they ask nearly the same thing. Two are not:

- **Are time, turns and tokens recorded as the work runs?** This asks for a tool to be built, not for care with a figure.
- **Is the limit on the thing that really runs out?** This is about setting a limit, and stands under Task handling.

Question 10 also carries one asked of every type, "is it what was asked for?", because the filing checklist already asks it here. The
others of that kind are not repeated.

# What the GM is asked

1. **Should question 3 also be asked of figures the session tells you in a message?** Those belong to no task. It would be one
   question, not ten: does the name still say what was counted? We suggest yes.
2. **Should question 9 also ask for the tool to be run on a small case whose answer is already known?** It might have caught the
   moving date. It is more work each time, so we suggest it only for a new or changed tool.
3. **Is ten too many for a quick count?** One could answer 1, 3, 4 and 10 alone, which already hold the filing checklist's four items.
4. **Is any question here wrong, missing, or one you no longer care about?**
