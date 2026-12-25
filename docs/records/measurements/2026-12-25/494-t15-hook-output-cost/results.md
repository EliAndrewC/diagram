# What the hooks' output costs the sessions (494 T15, 2026-12-25)

Load this file when: you are cutting, quieting or retiring a hook's message, or judging what 494 T15's follow-ups (S137, S139 to S143) saved.

**The answer.** The hooks cost about 3.2% of all the tokens the sessions use, and most of that is not their words. In weighted tokens (below) a
day: all usage 456.5M; the turn after a refusal or Stop block 11.2M (2.5%); the messages' own words, read once and carried in the context
after, 3.3M (0.7%). Terse rewrites of the fifteen costliest messages cut them 13% to 71% and save 0.2M a day, 0.04% of usage. The larger levers are
the notices nobody acts on, and refusals that need not have fired. The pool-idle Stop hold, the likeliest subject of the GM's
complaint of 2026-12-17, has not fired since 2026-12-21.

## What was read

- Every session and builder transcript under `~/.claude/projects` (`extract.py`): each refusal, Stop block and notice as the model read it, once an entry id. None sampled.
- The task asks for 2026-12-10 on. No transcript from before 2026-12-12 is left, and those to 2026-12-14 are partly gone (52 to 248 refusals a
  day against 346 to 641 in the guard log), so the rates are of the ten days 2026-12-15 to 2026-12-24.
- The guard log (`make guard-log SINCE=2026-12-10`, 137,199 lines) checked the coverage: on the last three days the transcripts hold 1,507,
  2,876 and 3,218 refusals, the log 1,548, 3,026 and 3,390 blocked rows with a session named. Its other blocked rows, 11,308, name the session
  `unknown`; plan-gate's 7,659 are of test fixtures (features 461-x and 900-flow). No model read them, so they are left out (S142).
- The load rose: 7,408 firings a day over the last three days, 3,199 over the ten.

## The units

- **Tokens of a message**: its characters / 2.18, the median over 683 refusals of the last four days, each read from the growth of the
  context over a turn whose one call was refused (quartiles 2.09 to 2.23).
- **Forced turn**: the turn after a Stop block, or after a refusal that was its turn's only call. Beside other calls a refusal forces none.
  Its tokens are the whole context read again plus its output.
- **Raw**: every token counted as one, which is what the ranking the task asks for uses. **Weighted**: a cache read 0.1, a cache write 1.25, output 5, an assumed price ratio.
  A message's words are weighted 1.25 once and 0.1 for each later turn up to the next compaction.
- No time was measured here.

## The fifteen costliest messages still firing

Ranked by raw tokens a day, message and forced turn together. Two pool-idle blocks would have
placed (4,575k and 2,248k); none has fired since 2026-12-21. A message's guard and words: `ranking.txt`; the new texts: `rewrites.txt`.

"After it" is the next turn, in percent of the cases: the call changed / the same call sent with an escape / no change (sent again as it was, or no call).

| # | message | a day (last 3 days) | forced turns a day | forced k raw a day | total k raw a day | after it | characters, rewrite | words saved, k weighted a day |
|---|---|---|---|---|---|---|---|---|
| 1 | context-cap: past the cap, wrap-up only | 66.2 (145) | 27.8 | 8680 | 8710 | 83/12/4 | 1156 to 693 (40%) | 23.4 |
| 2 | builder-confine: read plan sections by `make plan-section` | 153.8 (191) | 73.7 | 8338 | 8364 | 84/14/0 | 341 to 251 (26%) | 30.1 |
| 3 | make-only: a guard file written from a shell | 64.6 (104) | 44.4 | 6973 | 6989 | 66/28/4 | 560 to 427 (24%) | 20.4 |
| 4 | builder-confine: a builder writes only in its tree | 86.8 (8) | 46.9 | 5255 | 5277 | 95/3/0 | 756 to 452 (40%) | 43.2 |
| 5 | no-poll: a busy-wait loop | 52.9 (156) | 33.6 | 5252 | 5260 | 89/6/3 | 331 to 213 (36%) | 10.5 |
| 6 | coordinator: a script over the lane's logs | 30.8 (30) | 16.6 | 3520 | 3527 | 92/4/2 | 532 to 436 (18%) | 15.9 |
| 7 | pair: a refused dispatch not sent again (Stop) | 10.5 (27) | 10.5 | 2915 | 2918 | 100/0/0 | 454 to 379 (17%) | 1.3 |
| 8 | no-poll: a make job behind a lone `&` | 24.5 (27) | 18.7 | 2752 | 2759 | 95/1/3 | 648 to 397 (39%) | 13.5 |
| 9 | finished-run: a make run still running (Stop) | 9.5 (21) | 9.0 | 2452 | 2454 | 41/0/58 | 444 to 388 (13%) | 1.2 |
| 10 | shell-check: a newline inside `-m` | 14.3 (39) | 10.0 | 1930 | 1936 | 97/0/2 | 905 to 259 (71%) | 16.1 |
| 11 | discard: uncommitted work thrown away | 14.3 (18) | 11.2 | 1757 | 1760 | 38/61/0 | 474 to 278 (41%) | 6.9 |
| 12 | main-tree: a write inside the mirror | 13.1 (18) | 9.9 | 1584 | 1589 | 89/7/2 | 841 to 363 (57%) | 11.6 |
| 13 | conflict-marker: a file with a merge conflict | 11.9 (36) | 7.7 | 1573 | 1576 | 95/1/2 | 538 to 433 (20%) | 2.2 |
| 14 | builder-stop: background work still runs (Stop) | 9.3 (29) | 9.3 | 1427 | 1429 | 100/0/0 | 558 to 424 (24%) | 1.5 |
| 15 | escalation: QUESTION UNFILTERED (Stop) | 4.6 (3) | 4.6 | 1415 | 1417 | 50/0/50 | 743 to 598 (20%) | 5.6 |

Together: 8.26M weighted a day, of which words 0.64M; the rewrites save 0.20M. Number 4 fell from about 170 a day to 10 or fewer on 2026-12-21;
why was not traced, so its saving is mostly past. Numbers 1 and 5 rose about the same time.

Each rewrite keeps every command and escape and puts the process ident where the explanation stood. They are proposals: no
message-check has read them. Each "characters" pair is one real instance, the newest, written both ways.

## Turns that changed nothing

- Of 856 Stop blocks, 402 (47%) were answered with no tool call. Without pool-idle, 187 of 516 (36%).
- Of 11,114 refusals, 1,683 (15%) were answered with an escape, 448 sent again as they were and 135 by no call. 350 of the 448 are
  archive-first's, whose second fetch is allowed by design.
- Refusals most often escaped: discard 87 of 142 (61%), builder-confine's 8,000-byte read 670 of 1,570 (43%). The second seldom forces a turn (6 a day of 157).

## The words alone

What a message costs to read and carry, notices included, is where wording matters. The largest, k weighted a day:

| message | a day | k weighted a day | acted on in the next turn |
|---|---|---|---|
| memwatch notice (the laptop's own hook, not this repository's) | 348 | 313 | asks for nothing; all 2,709 MEMGUARD notices say "Nothing of yours was killed" |
| ledger-owed, with the open tasks' line | 109 | 231 | 1.4% (`make ledger-owed`) |
| builder-confine, the 8,000-byte read | 157 | 188 | a refusal: 43% escaped |
| blocked-fetch, a page's earlier attempts | 367 | 180 | not measurable: it informs |
| last-run, the last output given | 179 | 106 | 7.6% opened the output or ran again; the rest used what they had |
| owed, with ARBITER OWED | 118 | 101 | 4.2% |
| wake-calls | 68 | 79 | 18.6% sent two or more calls |
| batching | 88 | 49 | 51.7% sent two or more calls |

After any other PreToolUse notice 35.7% of turns sent two or more calls. That is a rough base: wake-calls reaches the coordinator, the
others mostly builders. By it batching earns its words and wake-calls does not show that it does.

## What follows, as filed

- **S139**, first by worth: quiet the low-yield notices (ledger-owed, ARBITER OWED, wake-calls), as 477 T633 did pool-idle's hold.
- **S141**: let through what discard and the 8,000-byte read refuse and is always right. A refusal not made saves its turn; a shorter one does not.
- **S137**: the fifteen rewrites.
- **S140**: message-check's brevity rule first, then a wave. The fifteen carry a recorded PASS or BASELINE already, so the same rule run again
  finds little. 67 of the 503 other living messages are worth a review: each costs over 1,920 weighted tokens a day, where a quarter cut
  pays back a 14.4k-token review in 30 days.
- **S142**: the guard log's rows with no session. **S143**: this ranking as a `make hook-output` form, for the after.
- Not this repository's, so not filed: the memwatch hook (`~/.claude/hooks/memwatch-hook.sh`), the costliest notice.

## Limits

- "Changed" is any other next call. Whether that call was better was not judged.
- A forced turn is counted whole, though a refusal that stops a wrong write has earned it. These are costs, not a verdict on the guards.
- Messages are told apart by their first 52 characters, masked. Several notices in one hook reply count under the first.
- A turn's tokens are the transcript's own usage figures.

## Run again

    for s in 0 1 2; do python3 extract.py $s 3 /tmp/494-t15-ev$s.jsonl & done; wait    # its FROM and UNTIL are constants
    python3 rank.py 2026-12-15 2026-12-25 60     # ranking.txt
    python3 usage.py                             # usage.txt, all turns' tokens

`saving.py` and `yield.py` read the same extract; `saving.py` wants `rewrites.txt` and `rank.py` as `/tmp/494-t15-*`.
