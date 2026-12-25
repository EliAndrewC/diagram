# A tool's or a process's fault named to the GM with nothing that mends it (526 T64)

Measured 2026-12-25 on the messages of `../2026-12-24T20-55-00Z/results.md` (526 T43) and the ones since, found and judged the same way.

**What was read**: the first read is T43's, by Haiku. Each sentence it left with no answer (at most three a message) was put to a model twice
with the prompt `lapse/tooling.txt`, beside the guard. Held: both reads say HOLD. The prompt was written once, with part of the week's first
reads in view, and not changed after.

| messages | read | with a bare sentence | sentences | held by Opus | right | wrong |
|---|---|---|---|---|---|---|
| 2026-12-17 to 12-24, where the models were compared | 494 | 73 | 82 | 2 | 2 | 0 |
| the same, the first read made anew | 494 | 73 | 84 | 2, one new | 2 | 0 |
| 2026-12-12 to 12-17, blind | 255 | 31 | 40 | 2 | 2 | 0 |
| the same, the first read made anew | 255 | 31 | 40 | 2, one new | 2 | 0 |
| 2026-12-24 to 12-25, newer than T43's, blind | 19 | 3 | 4 | 1 | 1 | 0 |

So 7 messages held in five runs, 4 of them blind. The guard makes one run, so expect about 2 holds a week.

**The first read's limit of three**: it listed three problems in 344 of the 768 messages, so there it may have left some out. Those 344 were read again
with the prompt asking for every problem. That gave 118 more sentences with no answer (84, 28 and 6 of the three sets). Opus held 1 of them, right:
the finished tasks not ticked off, which the week's repeat also found. So the guard asks again wherever the first read lists three.

Right means that the builder, reading the message whole, found a fault named and nothing in it that mends it, files it or says why none is
owed. One reader judged them, the one that wrote the prompt.

**Held, the week**: a hand-in "waited an hour behind an earlier hand-in, then went ahead without its turn"; "2 of the 8 places, held for urgent
repairs, were never used" while 6 builds waited; eleven finished tasks not ticked off, "a tooling bug is blocking that".
**Held, blind**: a guard "briefly refused the message, misreading T43 as already landed"; the laptop's sleep "hung three builders for 5 hours,
and the watchdog was down"; "A merge conflict over T488 blocked every handout for an hour"; "My pause of it this evening didn't hold".
The first of the blind is a small aside, and the last is as much the session's own lapse as a tool's.

**The other models, same prompt, the first runs**: Haiku held none twice over in the week and was not tried further. Sonnet held 1 in the
week, 1 in the 255 and 1 in the 19, all right and all held by Opus too, in one run or another.

**Missed**: not counted. A second first read found a new hold in each set, so a run passes some.

**Cost**: a read by Opus 1.9 s at the median, 4.7 s at the 90th percentile, 14.9 s at the longest, about 165 tokens out (504 reads, 10 or more at
a time); at most two for each bare sentence, and one message in seven has any. The full list by Haiku, asked of 344 messages: 11.1 s at the
median, 16.0 s at the 90th percentile, 31.8 s at the longest, about 2,770 tokens out.
