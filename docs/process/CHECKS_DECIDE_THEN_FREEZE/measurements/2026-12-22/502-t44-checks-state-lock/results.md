# 502 T44: where a call's end waits on the check state (2026-12-22)

Taken from a light tree, which compiles nothing, at 21:46Z to 21:53Z, load average 98. Read-only on the live files.

**The slow rows** (`overlap.py`: `~/.claude/guard-log/stop-timing.tsv`, PostToolUse rows of checks-hooks; the file seems to hold slow
calls alone, so the counts are of those rows, not of every call). A call's span is its end second less its seconds; two overlap where
their spans meet.

| window (UTC) | rows | sum s | clock s covered | alone: n, median, max | with 3+ others: n, median, max | rows of 10 s or more: n, sum |
|---|---|---|---|---|---|---|
| 15:30 to 19:08 | 587 | 3506 | 1445 | 159, 1.9, 28.9 | 263, 5.3, 58.8 | 88, 1881 |
| 19:09 to 21:41 | 254 | 1742 | 664 | 86, 1.6, 47.5 | 119, 5.5, 59.3 | 44, 1138 |

Read: rows that overlap three or more others are about three times as slow, which fits a queue on the one lock. It is not proof: a busy
host slows overlapping calls too, and a row that overlaps no other still reached 47.5 s, which this does not explain.

**The state** (`state.py`): 8,848,616 bytes at 21:46Z (the task line had 6.0 MB). As compact JSON: versions 4.49 MB in 86 keys, dispatches
2.59 MB in 3,799, seen 0.60 MB, own_edits 0.29 MB, edits 0.16 MB. One read 38 ms, one parse by Python 254 ms: Python's parser, not the
guard's.

**The lock** (`locks.py`: /proc/locks about every 20 ms for 150 s): held in 1 of 5,065 samples, 0 waiters. No kept text stood in the
state (`plan_snaps` absent when read just after), so no call's end took it then. It says nothing of the time under a hold.

## The split of one call (second half, 01:41Z to 01:46Z on 2026-12-23)

`bench.py`: the guard's own binary, run on one `PostToolUse` of a Bash call in a scratch clone whose state holds one plan review. The state
is a copy of the live one (10 MB by then: versions 6.15 MB, dispatches 3.20 MB, seen 0.80 MB) or an empty one (`tiny`). `other`: the call
changes nothing kept, five rounds; `change`: its end drops a snapshot, so it saves, one round. Load average 84 to 197, so read the
rows against each other, not as a quiet host's.

| state | the call | callers at once | calls | min ms | median ms | max ms |
|---|---|---|---|---|---|---|
| tiny | other | 1 | 5 | 121 | 173 | 185 |
| tiny | other | 8 | 40 | 43 | 141 | 468 |
| tiny | change | 1 | 1 | 302 | 302 | 302 |
| tiny | change | 8 | 8 | 136 | 193 | 236 |
| 10 MB | other | 1 | 5 | 822 | 1238 | 18170 |
| 10 MB | other | 8 | 40 | 296 | 2017 | 4550 |
| 10 MB | change | 1 | 1 | 2344 | 2344 | 2344 |
| 10 MB | change | 8 | 8 | 1740 | 10542 | 18057 |

An earlier run of `change` with one caller, on the live file itself, took 3740 ms.

Read, by taking one row from another (`strace` is not permitted in this container, so no call was split by its own stamps):

- The hook without the state: about 0.2 s.
- Reading and scanning 10 MB: about 1 s more.
- Parsing it whole, serializing and writing it: about 1 to 2.5 s more.
- Waiting for the lock: eight callers that each save wait for one another, 8 s of the median call's 10.5 s and up to 16 s of the
  slowest's 18.1 s. The wait is the largest part, and it grows with the callers, whose trees share nothing.

So the lock is what makes a call slow and the file's size is what makes the lock long. Not explained: the one 18.2 s call that ran alone.

## After: the state split (06:22Z on 2026-12-23)

The same `bench.py` on the same copy of the state, its last argument `split`, on this change's build; then the build before it again and the
new one a second time, so that both stand at one load. Load average 105 to 111 over the last minute, 120 to 138 over the longer ones. One
round for `change`, five for `other`, so a row of one call is one reading.

| build | the call | callers at once | calls | min ms | median ms | max ms |
|---|---|---|---|---|---|---|
| after, first run | other | 1 | 5 | 42 | 67 | 113 |
| after, first run | other | 8 | 40 | 39 | 108 | 296 |
| after, first run | change | 1 | 1 | 59 | 59 | 59 |
| after, first run | change | 8 | 8 | 53 | 70 | 98 |
| before, again | other | 1 | 5 | 290 | 420 | 1952 |
| before, again | other | 8 | 40 | 185 | 1190 | 2763 |
| before, again | change | 1 | 1 | 1787 | 1787 | 1787 |
| before, again | change | 8 | 8 | 1370 | 6366 | 10156 |
| after, second run | other | 1 | 5 | 38 | 44 | 183 |
| after, second run | other | 8 | 40 | 34 | 78 | 113 |
| after, second run | change | 1 | 1 | 85 | 85 | 85 |
| after, second run | change | 8 | 8 | 70 | 77 | 96 |

Read: eight calls that each save took 6.4 s at the median and 10.2 s at the most before, 77 ms and 96 ms after, at one load. A further
`change` run printed what was left: all eight calls' snapshots were gone from `plan-holds.json`, so every save took place and none was lost.

The bench cannot say what a working day gains: its state is a copy, its trees are small, and its call changes no held text. The build before
is another tree's (b15) of the same day without this change, not the very build of the first table.

**The build handed in** (07:23Z, load 86). The after rows above are of the build just before the carry of an earlier build's holds was added.
With it:

| state's layout at the start | the call | callers at once | calls | min ms | median ms | max ms |
|---|---|---|---|---|---|---|
| split | other | 8 | 40 | 27 | 48 | 223 |
| split | change | 1 | 1 | 67 | 67 | 67 |
| split | change | 8 | 8 | 53 | 179 | 192 |
| the earlier build's, so the first calls carry the holds | other | 8 | 40 | 24 | 61 | 546 |

The eight saving calls' median was 179 ms here against 70 and 77 ms above: one round each, so the difference is not explained.
