---
kind: adopted
title: a complaint of the GM's is closed by a number that counts what they see and a reader who could not prove it undone
for: the GM says a thing once
measured: 2026-12-26
measurement: before - one complaint said some five times and called done ten; the number tried answers not done on all ten
command: make complaints
falsifier: a row closed and then raised again, or a record that closes nothing
threshold: 1 of the first 5 closed raised again, or none closed by the first look (each a GUESS)
cost: at each message of the GM's one background read, two where it holds (1.4 s at the median, about $0.01 each); some four Opus agents a complaint, not yet timed
last-audited: 2026-12-26
cadence-days: 13
covers: .claude/agents/complaint-count.md
covers: .claude/agents/complaint-read.md
covers: TICK_S
covers: NEAR_S
covers: READ_CHARS
covers: KEPT_CHARS
---

`GM_ESCALATIONS_FILTERED.complaint_proved` (S1842). The figures are the trial's,
`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T06-00-00Z/results.md`.

At each look, by `make complaints`, take both figures: the rows closed and raised again, and the rows closed at all. What each shortfall changes:

- One raised again: its number was wrong. Read which step of `complaint-read` let it by, and mend that step.
- None closed: see where they stand. Rows that wait for work or for tasks are the lane's; rows sent back again and again have a bar nobody can reach, or
  a complaint nothing of ours can end, which is the GM's to hear.
- Rows of things they said once, or did not mind: put their words to the prompt, `complaint/complained.txt`, and measure it again.

Its bounds, each a GUESS (S2255). `TICK_S`, 3600 s: the lane's runner takes the numbers once an hour; too long where a row met its number and
stood unread for most of a day. `NEAR_S`, 60 s: how far a message may lie from the time a row gives, which is to the minute; too short
where a time given rightly finds no message. `READ_CHARS`, 3,000, and `KEPT_CHARS`, 300 (`complaint/heard.rs`): how much of each side a
read is given, and how much of a message a row keeps where the read's words are not in it; too few where a row does not say what they complained of.
