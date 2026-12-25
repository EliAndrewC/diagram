# Every unanswered sentence asked whether it is a lapse, not the first alone (S107)

Measured 2026-12-25 on the 768 messages of `../2026-12-25T10-30-00Z/results.md` (526 T64). The guard put `lapse/second.txt` to the first
sentence the first read left unanswered, and to no other. Here it was put to the others too, as the guard puts it: Haiku, twice, both to hold.

**The sentences after the first, in the first read's own list**

| first read | messages | with 2 or more unanswered | sentences after the first | held | right | wrong |
|---|---|---|---|---|---|---|
| saved, 12-17 to 12-24 | 494 | 7 | 9 | 1 | 1 | 0 |
| saved, the same made anew | 494 | 8 | 11 | 3, one in 1 of 2 tries | 1 | 2 |
| saved, 12-12 to 12-17 | 255 | 8 | 9 | 1 | 1 | 0 |
| saved, the same made anew | 255 | 9 | 9 | 1 | 1 | 0 |
| saved, 12-24 to 12-25 | 19 | 1 | 1 | 0 | 0 | 0 |
| fresh, all | 768 | 17 | 22 | 3 | 3 | 0 |
| fresh, all | 768 | 19 | 22 | 2 | 2 | 0 |

11 holds, 9 right. They are 7 sentences, 5 right:
- **Right**: "Four validation batches ran for nothing"; "It triggered a repair that wasn't needed"; "My hand-in of T515 cost about 4 hours by
  itself" (in all four reads of its message); "My laptop's sleep hung three builders for 5 hours, and the watchdog was down, which was my
  miss"; "My pause of it this evening didn't hold, though I kept telling you it had".
- **Wrong**: an audit that marked trials by another rule than the GM's, which the message says is still to be changed; "we did file more bugs
  than we closed", a figure.

Opus, asked of a tool's fault, holds the last two of the right ones as well, the laptop's not each time. It passed the other five, so **what
the change alone adds is 3 sentences right and 2 wrong**. Mostly it adds a line to a message held already: of the messages nothing else held,
1 was right and 2 wrong.

**The sentences only the full list names** (asked for where the first read lists three): of 118, 16 held in one of two tries or both, 4 right
and 12 wrong, 4 of the wrong arguable. Of the 4 right, 2 tell again a lapse held already. So these still go to the large model alone.

**Ruling**: live for the first read's own list, as most of those holds are right; not for what the full list adds.

**What this does not say**: the sentences are few, and one reader judged them, the one that built the change. Right means what it means in
`../2026-12-24T20-55-00Z/results.md`.

**Cost**: 22 more sentences in 768 messages, one or two asks each: 3.3 s at the median, 6.0 s at the 90th percentile, 7.4 s at the longest (51 asks, up to
32 at a time).
