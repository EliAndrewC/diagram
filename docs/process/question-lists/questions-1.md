# Questions from the process reviewer notes, RN-001 to RN-110

The GM signed the lists off on 2026-12-22 (495 T43), this page with them (written by 495 T38, 2026-12-19). No tool reads it.

These are the questions the first 110 notes ask of our work, sorted by the types in [types.md](types.md). They are raw material: the
short lists for hooks and measurements (T40, T41) choose from them. Notes from RN-111 on are in T39's file.

- Each question is followed by what happened to prompt it, then the notes it comes from. "No incident" means the note gives a worry
  or an example, not something that happened.
- A question stands once, under the type it fits best. "Also" names other types it is worth asking of.
- Where two notes ask the same thing they are joined. The wording is ours; the question is theirs.

| Where | Questions |
|---|---|
| Every type | 10 |
| Hook | 7 |
| Lane | 11 |
| Task handling | 9 |
| Check | 7 |
| Review | 7 |
| Rule text | 7 |
| Research | 0 |
| Map | 2 |
| Measurement | 15 |
| Speed-up | 4 |
| Move | 4 |
| **All** | **83** |

## Every type

These are asked of any change to how we work, so no single type holds them.

- **Is it what was asked for?** The GM agreed that a landing would wait for about six changes. It was built as at most six, and
  batches averaged 2.4. (RN-001, RN-026)
- **Has the GM already ruled on this?** Lint was put back into the builders after he had ruled it out, for the third time. (RN-063)
- **Does it help the work as a whole, or only one task or one number?** The old hourly reviewer saved one task a minute or two even
  where that slowed the rest, so he turned it off. (RN-002, RN-005, RN-015)
- **What does it cost in time, tokens, machine and quality, and is that a fair trade?** No incident; his example is freeing the main
  session by using many agents that cost more and know less. (RN-006, RN-007, RN-082)
- **What will show later whether it worked, and when do we look?** When he went back to check, some safeguards had caught nothing and
  slowed everything. (RN-001, RN-002, RN-013, RN-015, RN-020, RN-029)
- **Do we keep changing this, or keep undoing changes like it?** Most of a week went on constant small changes to the process. He
  wants to be told when that happens, even if the work goes on. (RN-010, RN-029)
- **Was this number ever measured, and has anything around it changed since?** The limit on simultaneous builds came from a run with
  three builders, before the lane's own checks began to share it. (RN-002, RN-011, RN-017, RN-061, RN-088)
- **Do the settings make sense together?** A hook waited 45 seconds for a build that took over 60, then used the old build anyway.
  (RN-025)
- **What do others already do?** Much of what we worked out for the main session and its builders was already known practice.
  (RN-012, RN-027, RN-077)
- **Does it depend on the session remembering?** It was asked not to push to main while a batch was landing, and did it again.
  (RN-028, RN-053, RN-058)

## Hook

- **What does it cost on an ordinary day, in turns, seconds and tokens?** The hook that looks for idle builders was checked only
  against the failure that prompted it. It added 3.8 to 14.5 seconds to each stop with a free tree. (RN-085, RN-086)
- **Does every block need a decision only this session can make?** Of 37 turns forced in one morning, about 14 needed none. (RN-070)
- **Does it fire only now and then, and how often is its way round used?** The same idle-builder hook blocked most of the session's
  turns for two days. His rule: a hook is the safety net, not the normal way the work gets done. (RN-028, RN-091)
- **Can the session do what it asks, and does one answer clear it?** With every builder busy, that hook still refused once for each
  waiting task. (RN-085, RN-086)
- **Would a clearer instruction do, or a tool that does the work itself?** Builders mending a batch spent 47% of their time in their
  own checks. The instruction was changed first, and a hook held back in case that failed. (RN-087, RN-091)
- **Having fixed the source he named, did we look for the others?** He had to point out wasteful hook messages three times. (RN-070)
- **Which copy of the hook do sessions run, and how does a fix reach them?** Hooks ran main's copy, so three fixes waited while main
  stood still for over two hours. (RN-101)

## Lane

- **If this stops moving, what notices?** The lane waited about twelve hours for a repair nobody was making. The GM found it. Another
  time a hung test held it for almost five. Also: Task handling. (RN-021, RN-064)
- **Can the fix for a broken gate get past that gate?** One waited behind the very check it mended, and main stood still for about two
  and a half hours. Also: Hook, Check. (RN-066)
- **Is there a quick way through for something urgent, is it really quick, and was it used when it should have been?** The fix for the
  day's worst delay took over two hours to land after it was written. Another was left to wait its turn while it broke the session's
  own controls. Also: Task handling. (RN-033, RN-034, RN-035, RN-057, RN-058, RN-097, RN-109)
- **Does urgent work stay first in every queue it passes through?** That same fix got a builder at once, then waited behind four
  others at the lane. Also: Task handling. (RN-030)
- **When one change is stopped, do the others still land?** One finding and one refused tick held back 9 and 24 changes. (RN-073,
  RN-074)
- **Must this be fixed before anything lands, or can it be a task of its own?** The finding that held the 9 was a minor one. Filing
  everything instead would pile up tasks, and he prefers that a failure already on main is mended first. (RN-073, RN-097)
- **Can new work keep arriving so that it never finishes?** No incident; his worry about adding changes to a landing already under way.
  (RN-026)
- **How often is work sent back or blocked here, and is the cause built in?** In half a day 15 changes landed and 20 were sent back.
  Twice in one evening a clash between main and develop stopped every new builder. (RN-021, RN-083)
- **Is it slower than it used to be, and what makes the slow ones slow?** Landings went from a few minutes to as many as 36 and nobody
  noticed. Also: Check. (RN-022, RN-023, RN-024, RN-074, RN-090)
- **When several changes go in together and one fails, how is it found?** No incident; he asked whether our search is the usual one.
  (RN-077)
- **Is one repair for several failures better than one each, and should it start at once or wait for the full list?** Two failures
  from one promotion had two builders; he had it changed to one. The rest is open. (RN-078, RN-079, RN-080, RN-089)

## Task handling

- **Is the fixed cost larger than the work, and would it go better joined to another task?** Cleanups of about three minutes each cost
  80,000 to 120,000 tokens. (RN-042, RN-046, RN-094)
- **Do tasks running side by side touch the same code?** Eight ran at once in one part of the code, and 5 of that night's 8 new
  faults came from there. (RN-067)
- **Are fewer tasks open because less breaks, or because less is filed?** One night 94 were filed and 175 closed. He calls the ratio
  important and easy to game, and wants it lower by 2026-12-23. (RN-067, RN-068)
- **How many builders finish the most work on this machine?** An idle container's readings cut the count from 5 to 2. (RN-017,
  RN-088, RN-102)
- **Is a fresh builder better than one that has just finished a task?** No incident; never measured. (RN-047, RN-103)
- **How large may a feature grow, and who reads its files whole?** One feature's records added about 50,000 characters to each
  builder's reading. Whether size itself does harm is open. Also: Rule text. (RN-018, RN-052, RN-092, RN-107)
- **Does filing a feature earn its time?** Two took about 10 minutes each to draft, then stopped on points the session settled in one
  message. Also: Review. (RN-093)
- **Must the main session do this itself, or could an agent, a saved workflow or a script?** It made 1,237 calls in one night, most to
  answer routine notices, and his own messages waited up to 71 seconds. (RN-004, RN-069, RN-081)
- **In what an agent is given to read, does the part that never changes come first?** Builders started by the lane had their folder
  and the date near the top, which can stop the rest being reused cheaply. Also: Review. (RN-071)

## Check

- **How often does it catch a real fault, and is that worth its time?** Some safeguards caught nothing, others only small points of
  wording. One that has never caught anything is judged on what it costs. Also: Hook, Lane, Review. (RN-001, RN-009, RN-032)
- **Which stage should run it: what harm is done if the next stage finds the fault instead?** Retesting everything built on one change
  took 12.6 minutes, and none of that night's seven failures was of the kind it looks for. Also: Lane, Review. (RN-047, RN-048, RN-051, RN-104, RN-105, RN-106)
- **After a fix, what is run again that the fix could not have broken?** He had asked why mending lint should mean running the tests
  again. Also: Lane. (RN-065, RN-080)
- **Does one run show every failure, and are they all mended before the next run?** A lint failure hid two other checks, which then
  never ran. Also: Lane. (RN-065, RN-087)
- **Is the limit loose enough for normal variation and tight enough to stop slow growth?** An old limit sent work back over chance
  differences; a 20% allowance then let the time grow anyway. (RN-023, RN-024)
- **Do we build and test as often as we should, and no more?** One task of about 1,200 lines ran the tests 19 times and showed 40
  builds, some of them not its own. Also: Task handling, Speed-up. (RN-002, RN-015)
- **Does it hold something shared while not using it?** Tests kept a build place for 133 minutes while building nothing. Also: Lane.
  (RN-061, RN-084)

## Review

- **Can the reviewer see the facts that would show the mistake, without their being buried?** A faulty trial passed review twice. The
  reviewer could not open its figures and never asked if they could be compared. (RN-037, RN-040, RN-041)
- **Would it have caught the mistakes we already know, and others like them?** No incident; he suggests trying it on past failures and
  warns against fitting it to those alone. Also: Check. (RN-041)
- **Does it pass everything, or fault everything?** No incident; he would distrust a rejection rate of exactly zero as much as a high
  one. (RN-028, RN-100)
- **Does it ask for changes that fix nothing?** Small wording points led to dozens or hundreds more. Also: Rule text. (RN-001, RN-005)
- **How deep and how often should it look, given what it finds?** No incident; checking everything closely could double the work.
  (RN-009, RN-010)
- **How many rounds, who makes the edits, and who settles a dispute?** The limit and the arbiter were added by trial and error when
  reviews ran on. (RN-013, RN-100)
- **Is each point answered with evidence, gathered by someone other than the judge?** No incident; he fears "yeah that's fine".
  Also: Measurement. (RN-099, RN-100)

## Rule text

- **Does the decision have a name and one home that everything else points to?** The same reasons were being retold in many comments.
  (RN-014, RN-095)
- **Does the name say what is decided, not today's answer?** No incident; his example is naming how the builder limit is set, not
  "the limit is 5". (RN-095)
- **Does the record say why, what was measured, what was looked up and what would show it worked, without being read every time?**
  No incident; he found no single place that asked for all of it. (RN-012, RN-013)
- **Is this a new decision, part of an old one, or one to be split?** No incident; he asked that it be worked out. (RN-096)
- **What will make it hold: a tool, a checklist step or a reviewer?** The idle-builder hook's cost was missed because no step asked
  for it. Also: Hook. (RN-086, RN-098)
- **Does each checklist step earn its cost, and does the list still make people stop and think?** No incident; he fears boxes being
  ticked without thought. (RN-009, RN-013)
- **Has everything the GM said been dealt with?** No incident; he fears weeks of notes being forgotten. (RN-096)

## Research

None of these notes asks a question of research work. RN-012 says only that looking up how others work needs less rigor than it.

## Map

- **Does the map still agree with the research where no test looks?** Maps drifted from it while every test passed. (RN-001)
- **Does it look right to a person?** Village lanes zigzagged for no reason, and waterways nearly met but did not. (RN-001, RN-005)

## Measurement

- **Does the figure measure what its name says?** A count of "compiles" left out the lint runs and the builds made in advance. (RN-009)
- **Are the two figures the same kind of thing?** Minutes that hold up the next task were set against minutes that hold up nothing,
  and a good change was nearly dropped. Also: Speed-up, Review. (RN-036, RN-037, RN-040)
- **Is each side measured, or is one a guess?** Three repairs were said to be worth 45 to 90 minutes. They took about 25. Another time
  the session agreed to stop other work before the measurement was back. (RN-046, RN-059)
- **Is it counted over the right cases?** A check was priced by the 3 faults that got past it, not the 20 it had caught. (RN-062)
- **Was as much going on both times, on the same model?** No incident; his examples are one builder against four, and a day on a
  different model. (RN-008, RN-016)
- **Are the things counted alike, or must they be sorted first?** Of 26 reviews that blocked, 12 were about edge cases and only 3
  would have changed anyone else's work. He wants new tasks sorted too. Also: Review, Task handling. (RN-048, RN-075, RN-076, RN-106,
  RN-110)
- **Is the total made by one odd case?** One hung run was 273.5 of 317 minutes, and a fix was proposed for the wrong cause. (RN-022)
- **What share of the whole is it?** Repairs were said to take more builder time than new work. They took 3%. Also: Speed-up.
  (RN-021, RN-046)
- **What was left out?** He asked several times whether large files were costing us. Only the first reading was counted, not its cost
  on every later turn. (RN-019)
- **Was the deciding figure named before the start?** Trials of more builders were ended over memory, not over tasks finished. (RN-072)
- **Can one change's effect be told from the others made with it?** No incident; he expects it to be hard. (RN-013)
- **Would trying it both ways at random settle it, and does the answer differ by kind of work?** No incident; he proposes it.
  Also: Lane. (RN-080)
- **Is it worth what it ties up?** One held a builder for over an hour and a half with repeated full builds, and probably slowed
  the others. (RN-084)
- **Can one command produce the figure again?** A month left 249 saved scripts, and no later measurement ran one as a tool.
  (RN-055, RN-056)
- **Has whoever relies on it checked it at its source?** Three figures from one report had to be corrected by later builders. (RN-062,
  RN-063)

## Speed-up

- **Is this what holds everything up now, and can it be avoided?** The session called a 22-minute typical task normal until he asked,
  then called its fixed cost the main problem. It was 11 to 16% of the time. (RN-023, RN-042, RN-044, RN-046)
- **Does anything wait for the minutes it saves?** Lint in a builder delays the next task; lint at the last stage delays none.
  Also: Check, Lane. (RN-036, RN-090)
- **Did the whole get faster, or did the time move elsewhere?** After several fixes a batch still took 48 minutes, because the repair
  builder was the slow part and the fixes were to the re-run. (RN-009, RN-090, RN-108)
- **Does it save now by causing more work later?** No incident; his example is writing all the code in one go and then mending it.
  (RN-015)

## Move

- **What still uses the old place or the old arrangement?** When develop became the shared branch, filing a task still went to main.
  Two batches failed over it, at an hour and a new review each. Also: Lane, Rule text. (RN-053)
- **Did the search for leftovers include the tests and the comments?** One did not, and found about two thirds of the work. (RN-094)
- **Who reads this, and is this the right home for it?** About a third of the project's files were run records, and every search of
  the files had to pass over them. (RN-049)
- **When something is switched off, do we delete it or is part of it worth keeping?** The old hourly reviewer was still in the code,
  switched off. (RN-002, RN-003)

## Notes that ask no question of their own

- **Only ask that something be recorded**: RN-031, RN-043, RN-050, RN-054, RN-060. Each belongs to the note or notes beside it.
- **Only tell what happened**: RN-038, RN-039 and RN-045. The first two are incidents under Measurement, the third is how the urgent
  route first failed.

## How this was done

- Read: all 110, and the GM's words each points to. RN-001 to RN-101 are his messages and the session's entries. RN-102 to RN-110 are
  nine older records that mention the process reviewer, read at the passage the notes name.
- 83 questions from 102 notes; 8 notes ask none. 17 questions have no incident behind them.
- Where a later note corrects a figure, the corrected one is used.
- The notes are mostly about the lane, measuring and the session itself, because that was the work of those weeks. Few questions under
  Map, and none under Research, says little about what those types need.

## What the GM is asked

1. **May a list hold questions that apply to every type?** Ten do. Repeating them in each list makes every list longer; one short
   shared list would have to be asked each time.
2. **Is any question here wrong, or one you no longer care about?**
