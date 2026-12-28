# Questions from the reviewer notes RN-111 on, and from the mistakes on record

The GM signed the lists off on 2026-12-22 (495 T43), this page with them (written by 495 T39, 2026-12-19). No tool reads it.

This is the second half of [questions-1.md](questions-1.md), sorted by the same types ([types.md](types.md)). Together they are the
raw material for the short lists for hooks and measurements (T40, T41).

- **New questions** come first, by type. Each is followed by what happened to prompt it, then where it comes from. "No incident" means
  the source gives a worry or an idea, not something that happened.
- **Questions asked again** have their own page, [questions-2-again.md](questions-2-again.md): they stand in questions-1.md, and these
  sources add to them. One that keeps coming back has the better claim to a place on a short list.
- **Sources**: an RN number is a reviewer note. "Declined" and "reversed" name a page of the audit register (`docs/process/audits/`):
  an idea turned down, or something in force that was later taken back. "Conversion", "verdict" and "sites" with a number are the
  pitfalls, counted from the top, of `procedures/process-decision-conversion.md`, `procedures/verdict-apply.md` and
  `conversion-sites.md`, which holds three moved out of the first.

| Where | New questions | Asked again |
|---|---|---|
| Every type | 6 | 9 |
| Hook | 2 | 4 |
| Lane | 2 | 4 |
| Task handling | 8 | 7 |
| Check | 5 | 4 |
| Review | 5 | 5 |
| Rule text | 6 | 0 |
| Research | 0 | 0 |
| Map | 0 | 0 |
| Measurement | 8 | 3 |
| Speed-up | 7 | 3 |
| Move | 2 | 1 |
| **All** | **51** | **40** |

# New questions

## Every type

- **Do we know this costs us anything, before we build a fix for it?** The session filed a task to flag large features; the GM had it
  withdrawn, as nobody knew they were a problem. Asked first elsewhere, it showed that tidying the filing commits would save under
  1% of a stage's time, and that formatting alone had sent back no batch in a week. (RN-179, RN-181, declined: staging-commit-fold,
  format-check-kept)
- **Is the reason it was set up this way still true?** A hook was built to ask for a written handover and a restart. The GM chose another
  way to keep a session going that same week, and in 17 later chances the hook never fired. (RN-140, RN-212, reversed: coordinator-handover)
- **Is a guess called a guess, and kept from becoming a target?** "10,000 to 20,000 lines" for a code package was written from memory
  into a task as its goal. Earlier, research pages lost content to fit a size limit. (RN-126, RN-207)
- **Do his words change an earlier rule, and has he been told we read them so?** A remark about test coverage was taken as a new
  requirement and undid his standing rule. It took 22% of the builders' building and testing time for 18 hours. (RN-211)
- **If a setting may need changing, is it in one place with its reason, and can each change be measured?** No incident; he asks it of
  nearly every part of the lane. (RN-151, RN-160, RN-161, RN-172, RN-173, RN-205)
- **What does it leave behind, and is what we delete still saving us time?** The disk filled up and every coverage run failed. Later
  the cleanup could have freed 27 MB of 190 GB, while other cleaning had thrown away files that saved time. (RN-133, declined:
  build-levers, shallow-clones)

## Hook

- **What would go wrong without it, and does something else already catch that?** The session was asked at dozens of turns in a day
  whether work was scheduled, after three other things had begun to watch for it. Another hook, already worked on three times, was
  about to be made faster when he asked whether it was needed. It was not. (RN-198, RN-217)
- **If the hook itself breaks, can everyone still work, and are they still protected?** No incident; as built, a crash would have let
  commands through unchecked, and one bad line in the script that starts the hooks would have blocked every session. (RN-116, RN-183)

## Lane

- **Can this rule and another wait on each other forever?** Promotion stood still for over an hour on a ring of rules, each sensible
  alone: a fix needed a tree, and the trees were held by work that was waiting for the fix. Also: Hook, Task handling. (RN-200)
- **If it is stopped halfway, what is left broken?** Cutting a background build short broke the next build in 29 of 54 tries. Three
  landings ran over a half-finished copy of a change, and one went out without its code. Also: Check. (RN-127, reversed:
  builder-prewarm, unfinished-carry-over)

## Task handling

- **Does this kind of task need the usual steps, or steps of its own?** Writing one decision took 3.7 of 50.5 minutes. The plan
  reviews and the hand-in took 6.6, though other checks were the ones that judged it. (RN-189, RN-212)
- **Does the task's line already settle the design, so that nobody weighs it?** The session wrote a fix into a task with no other way
  considered. The GM saw a better one at once. Also: Review. (RN-186)
- **Is it too much for one builder?** 27 of 97 builders ran out of room. Letting them run longer was measured and turned down; smaller
  briefs were the answer. Later one read for five minutes, ran out and had written nothing. (RN-137, conversion 4, declined:
  context-cap-600k)
- **Does a rule that keeps tasks apart hold back work that would not have clashed?** One task that changed only comments made 90
  others wait, with five of nine trees empty. (RN-209)
- **Is the limit on the thing that really runs out?** New builders were refused 105 times in a week for lack of memory, and builds
  were still killed 7 times in one day. It was the compilers that used it, not the builders. Also: Lane, Measurement. (RN-125,
  reversed: builder-count-auto)
- **Is this the right order: will it make later work faster, or save a lot for a little?** After a first night of work on speed, none
  of the six improvements had landed. (RN-139, RN-204)
- **Under what result do we stop, and when does that rule itself end?** Work stopped on a limit the GM thought had been
  relaxed. He later said such a limit should not stand all the time. (RN-115, RN-177)
- **Was the starting point sound before we built on it?** Twice a task was judged on old text it had not written, because nobody had
  checked that text first. Also: Review. (conversion 1, conversion 2)

## Check

- **Does anyone act on what it reports?** Lint ran at promotion and only reported. It took 11.5% of the time and found 8 things, and
  nothing used the reports. Also: Hook. (reversed: check-tier-checks)
- **Does the quick check run before the slow one?** A long check failed three times on small points of text after about 100 seconds
  each. Those checks take seconds and now run first. (RN-127, conversion 5, verdict 6)
- **Could the tool put it right where it is written, instead of refusing it later?** A file size limit stopped the lane at least seven
  times in three days, for 20 to 60 minutes each. Most were files that only grow, and a tool can already split them. Also: Hook.
  (RN-190)
- **When it finds nothing, is nothing there, or could it not see?** Two references were written in a way no check reads, and so went
  unnoticed. A review of changed text never showed 18 new ones. Also: Review, Move. (conversion 19, sites 1, sites 2)
- **Does this test need the real thing, and if not, does the quick one still prove anything?** 2,969 of 9,507 tests took 96% of the
  time, mostly by working with real copies of the project. He wants it asked when a test is written. (RN-194, RN-195, RN-201)

## Review

- **Does it give the same answer twice?** The check on what reaches the GM, run again on the same drafts, agreed with its own earlier
  rulings 53% of the time. (RN-128, declined: escalation-sonnet)
- **How many of its findings were caused by fixing the last ones?** In one third round, 9 of 13 fell on text the earlier fixes had
  written. (conversion 8, verdict 2)
- **How much does each round read again from the start?** Four rounds took about 45 minutes. Each used two new agents, and each agent
  read everything again. One fix spent 6 of 14.7 minutes reading what had been read before. (RN-187, conversion 3)
- **Does one change set off checks on things it could not have affected?** One document written out again by a tool sent 147 claims
  back to be checked. Also: Research. (RN-129)
- **What happens to a finding that nobody settled?** No incident; left open, it is simply found again in the next round. (verdict 1,
  verdict 8)

## Rule text

- **Was each reason and figure taken from its source, or from memory?** 59 findings in ten decisions were for this. A reader once
  answered confidently and wrongly from a reason written from memory. Also: Research, Measurement. (conversion 6, conversion 10,
  conversion 18, verdict 4)
- **When the way we work changes, does the decision that records it change too?** In ten decisions, 64 changes made in the code were
  missing from the record. One missing line took a builder 13.64 minutes. Also: Every type. (RN-204, conversion 9, conversion 15)
- **Does each rule say where it stops, why there, and how to get past it when it is wrong?** 92 findings in the same ten decisions:
  limits with no reason, ways round with no command, and settings with no value. Also: Hook. (conversion 12, conversion 13,
  conversion 14)
- **Does it record what was chosen and why, and not only what was done?** 54 findings, most of them a record that a check had been
  run. (conversion 11)
- **Was what we turned down written down too, with what would change our mind?** Three ideas had been measured and dropped with no
  record until the GM asked. Also: Measurement. (RN-136)
- **Is it read often enough for its length to matter?** One hook message appeared about 550 times in a session. But shorter replies
  would have touched only 8% of the day's output, and the GM likes them as they are. Also: Hook. (RN-134, RN-146, declined:
  terse-output-style)

## Research

None of these sources comes from research work.

## Map

None of these sources comes from map work.

## Measurement

- **Can a tool already tell us this, so that nothing need be guessed or read?** Whether a build had done any work was guessed from its
  length, until the build tool's own answer was recorded. Done well, 9,507 tests were timed from the test tool's output and code was
  read for only 30. Also: Every type. (RN-143, RN-203)
- **Is everything counted under the right task, and do the parts add up?** 648 lines about one tree's runs were filed under no task,
  and another builder's time was counted into seven tasks. (RN-131, RN-142, RN-144)
- **Is it shown beside the size of the work?** Tasks in one period were twice the size of those in another, so their minutes could not
  be compared. A figure also looks better if tasks are only cut smaller. Also: Speed-up. (RN-147, RN-150, RN-153, RN-165)
- **Is the gain larger than the difference chance makes?** A newer compiler was slower at one thing and faster at another, with both
  differences within what a busy machine makes by itself. Also: Speed-up. (declined: rust-compile-levers, build-levers)
- **Is every rescue by hand counted beside the result?** Past runs of a dozen tasks had looked like progress while work got stuck or
  was fixed by hand. Also: Lane. (RN-112, RN-171)
- **Are time, turns and tokens recorded as the work runs?** Turns and tokens had to be read out of old transcripts for each question.
  He weighs tokens above time since 2026-12-28, and neither alone; turns only as far as they move either. (RN-214)
- **Is there one place that says what our figures mean and where they come from?** No incident; he asked whether someone new could
  follow them. Also: Rule text. (RN-185)
- **Can the count still change after it is written down?** No incident; places a search missed come to light only in later checks.
  (conversion 20)

## Speed-up

- **Has the slow step been taken apart, and run alone, before a cause is named?** Tests were blamed. Alone they took one to three
  seconds; the rest was mostly a build waiting up to 57 seconds for its turn. (RN-132, RN-169)
- **Has this already been done, and can the result be used again?** The full check compiled everything three times and ran the tests
  twice. (RN-123)
- **Could it start sooner, or beside something else, and how often would that work be wasted?** Building before the review came back
  was worth it: 5 of 69 blocked reviews undid any work. Starting a fix before the fault was shown was not, as the first idea of the
  fault was wrong in 8 of 42. (RN-124, declined: split-reproduction)
- **How often would the saving apply, and how much each time?** One idea would have helped 3 more of 258 cases. Five others saved
  under a second a run. (declined: pool-idle-ranking-parts, test-run-levers)
- **Is a small saving kept on a list even when it is not taken?** No incident; he says 3% here and 3% there add up, and a report that
  ranks by size drops them. (RN-216)
- **Do quick jobs wait behind slow ones?** No incident measured; two of the build places were taken in no order at all. Also: Lane.
  (RN-208)
- **When one part changes, how much else must be built again?** Any change to the hooks' code rebuilt 27 other parts. Also: Move.
  (RN-123, RN-202, RN-207)

## Move

- **Before something is deleted, is anything in it unsaved, and would it be cheaper to do again than to look up?** The old copies of
  the project held changes saved nowhere else. The GM chose to delete them all the same, as redoing that work would cost less.
  (RN-171)
- **If this machine were lost, could we start again from what is saved?** No incident; he asked it once. (RN-141)

# Sources that ask no question of their own

- **RN-120** is a summary of one night for the GM. **RN-166, RN-168 and RN-180** say what a feature leaves out. **RN-178** is one
  decision, what to do with 26 tasks.

# How this was done

- **Read: all of them, none sampled.**
  - The 107 notes, RN-111 to RN-217 (the last). RN-111 to RN-185 are passages in older records, read where the notes point. RN-186
    on are the GM's messages with the session's entries.
  - The 13 declined entries of the audit register.
  - 13 cases of something taken back. The register has no mark for these. Its 179 entries were searched for words such as "retired",
    "reversed" and "removed", and the hits read; a reversal told in other words would be missed. One of the 13, close-out-cycle, was
    itself deleted and was read from the project's history.
  - The 31 pitfalls: 20, 8 and 3.
- 51 new questions, 8 of them with no incident, and 40 asked again. 102 of the notes ask
  something and 5 do not.
- The sources are again mostly about the lane, checks and measuring. The pitfalls all come from rewriting process decisions, which is
  why Rule text has more here than in the first list.

# What the GM is asked

1. **How small a saving is too small?** He said on 2026-12-19 that small savings add up. Ideas worth under a second, or about 3%, had
   been turned down before that. Should any of them be looked at again?
2. **Is any question here wrong, or one you no longer care about?**
