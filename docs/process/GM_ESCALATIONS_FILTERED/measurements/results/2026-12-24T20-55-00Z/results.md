# A small model reading each message that answers the GM (526 T43)

Measured 2026-12-24, on the coordinating session's own transcripts. A message is the final message of a turn in which the GM had written
(typed or queued); the notices' one-line replies are left out, and so are the `..._OK:` lines, which are written for other checks.

**What was read**: Haiku reads the message and the GM's words and lists each problem with the words that answer it. Where one has
none, Haiku is asked twice more whether that sentence stands and whose fault it names. Held: both say it stands and that the
fault is the session's own lapse. The prompts are the ones in `lapse/first.txt` and `lapse/second.txt` beside the guard.

| messages | read | held by the first read | held at the end | right | wrong |
|---|---|---|---|---|---|
| 2026-12-17 to 12-24, the prompts tuned on them | 488 | 70 | 11 | 7 | 4 |
| 2026-12-12 to 12-17, read once with the prompts frozen | 255 | 30 | 5 | 4 | 1 |
| 2026-12-17 to 12-24, turns the GM did not start: 300 drawn at random of the 1,298 longer than a line | 300 | 50 | 5 | 2 at most | 3 |
| the same, 300 drawn at random of the 553 of one line | 300 | 17 | 2 | 0 | 2 |

Right means that the builder, reading the message, found a fault admitted and nothing in it that mends it, files it or says why none is
owed. One reader judged them, the one that wrote the prompts.

**Right, last week**: "A bad line in a file I wrote failed four validation batches in a row"; "the biggest wait was my fault"; "Four
validation batches ran for nothing"; "I haven't traced the cause of this one"; "a script I wrote kept ordinary builds from starting for about
170 minutes"; "I should have left it alone"; "That was too slow on my part" (the message the GM named).
**Wrong, last week**: steps of the session's own held on purpose; a command cut off, with its reviewer's note being filed; a malformed
note, over, with its error message's fix filed; a failure of priorities the message went on to settle.
**Right, the week before**: two tasks left far down the list for two hours (told twice, in two messages); "landing was much too slow, and some of that was
my fault"; "my own missed T646 resume left a tree idle for hours". **Wrong**: a finding of a reviewer's note, whose questions were its fix.

**Turns the GM did not start are not read.** Of the 5 held there, 2 were lapses of the session's own, each a small aside ("a side effect of my
putting that line back by hand"; "when I freed those two slots"), and 3 were no lapse of its own or were dealt with. The 2 held of
one line told of no lapse. Filed as 526 T81.

**Tooling's faults are not held.** The same two reads agreed on 3 last week, all wrong, and on none the week before. With Sonnet
as the second reader, 4 last week, 2 right at most. Filed as 526 T64.

**Missed**: not counted. The messages the first read passed were not read by hand, so nothing here says how many lapses go by.

**Cost of a message**, 8 messages read at a time on a machine at load 50:

| read | calls | median | 90th percentile | longest | tokens in | tokens out |
|---|---|---|---|---|---|---|
| first | 1 | 7.5 s | 10.3 s | 15.7 s | 1,840 | 1,277 |
| second, where the first found one (1 message in 7) | 2 (the guard asks them in turn, and stops at a no) | 5.7 s | - | 14.9 s | 2,242 each | 711 each |

One alone took 3.2 to 5.1 s. Without `--strict-mcp-config` the same call sometimes carried 68,000 tokens of the account's own tools.
What came before it: one read that ruled for itself held 5 of 244 and passed the GM's own case five times in five; one that listed problems
alone held 30 of 244, about a third right.

**The guard as built**, one live run the same day on the message the GM named, with the real model: held, exit 2, 15.7 s for its three reads.
