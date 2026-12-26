# 468 T116: the owed reminders after 468 T106, against before

Load this file when: weighing what 468 T106 (an owed item named at Stop and at a prompt only once its dated `when` has come)
saved, or reopening the owed reminders' wording.

`python3 -I replay.py <transcript.jsonl> <from> <to> [--list]` reads the coordinating session's transcript
(`/home/agent/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl`, read 2026-12-03 ~13:20Z, its last record
13:16:38Z), main-session records only (`isSidechain` false). PROMPTS: the `l7r-hook UserPromptSubmit` hook outputs (every prompt
and task notification). NOTES: those carrying the owed note (before `OWED, OPEN - ...`; after `owed: N open, none due - ...` or
`OWED, DUE - ...`). HOLDS: Stop summaries whose `l7r-hook Stop` error carries the owed hold (before `OWED, STILL OPEN:`; after
`OWED, DUE:`); ALONE: holds whose Stop text was the owed hold and nothing else, so the hold alone cost the extra turn. Bytes: the
owed block's UTF-8 bytes plus one newline, as the session reads it. `figures.jsonl` holds the four windows' raw rows.

WHEN T106 RAN in the session (from the note's form, `--list` over 06:00-08:00Z): the new form first at 06:41:49Z (93b9c6eb54),
the old again 07:39-07:45Z (the eject e2e8a627b4 at 07:32Z), the new from 07:54Z on (the repair 23fad440e6, 07:41Z); on main from
10:58Z (a6c6af2300). The before window is the two hours of old code ending at the first new note.

| window (UTC, 2026-12-03) | prompts | owed notes | note bytes | Stop holds (alone) | hold bytes | owed bytes in all |
|---|---|---|---|---|---|---|
| BEFORE 04:41:49-06:41:49 (old code) | 42 | 42 | 69,132 | 8 (8) | 9,626 | 78,758 |
| AFTER 11:16:38-13:16:38 (the session's last 2 h) | 24 | 24 | 890 | 0 | 0 | 890 |
| after, 10:58-13:16 (since main) | 30 | 30 | 1,112 | 0 | 0 | 1,112 |
| after, 07:54-13:16 (since the repair) | 54 | 54 | 2,000 | 0 | 0 | 2,000 |

- **Per prompt**: before 1,186 bytes (14 prompts, 3 items named, the module doc's 1,185 plus the newline) or 1,876 (28 prompts,
  once longer items were among the first three); mean 1,646. After 37 or 38 bytes, the one count line. 44x to 51x less.
- **Stop holds**: 8 in 2 h before, every one with nothing else in the Stop's text - 8 turns the owed list alone took, 490 to 2,110
  bytes each (one at 07:40Z, the eject's interval, was 5,269 bytes, the module doc's 5,289 order). After: 0 holds since 07:54Z.
  Before, the 60-minute interval was per ITEM, so nine staggered items held a Stop about every 15 minutes, not hourly.
- **Owed bytes over 2 h**: 78,758 -> 890, -98.9%.

NOT MEASURED, and why: no open item was due at any point after (ten open at 13:16Z, all but two `when`s a trigger in words; the
dated two are 2026-12-04 and 2026-12-23), so the after path that names a due item - a `OWED, DUE` note and a hold at most once an
hour an item - never fired live; its form is pinned by the guard's own suite. The context each saved turn re-read is not counted.
The before window's prompt rate (42 in 2 h) is higher than the after's (24); per prompt the cut is the same.

LEVER PRICED: dropping the count line too, while nothing is due - 890 bytes in 2 h (about 445 an hour, less than half of one
before-prompt's note). Declined: not worth a guard change; it is the one place an undated item stays visible.
