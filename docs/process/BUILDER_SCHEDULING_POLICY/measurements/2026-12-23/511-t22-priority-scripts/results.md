# Whether prioritized tasks' builds need a compile class of their own (511 T22, 2026-12-23)

Load this file when: you are judging or re-measuring why a prioritized tree's build takes the gate-first mark (`slot/first.rs`) and has no
class of its own.

**The answer.** No class of its own. While `let-first.py` ran, prioritized trees waited 494 times for a compiler place, 10,750 s in all,
in the starts to 14:00Z. In 30 of those waits (3,965 s) the script found another builder's build in line to hold back. The other waits were
on builds already running, which no order among waiters moves. The 30 are served by the mark a builder's gate build already uses.

Over the script's whole run the counts are 530 waits, 12,686 s, and 36 with a build held back, 5,465 s: the same reading.

**Method.** `python3 count.py 14:00`, and `python3 count.py` for the whole run, over the script's five kept outputs (`let-first-1.txt` to
`let-first-5.txt`, times in UTC). A wait runs from `priorities waiting` to `no priority waits`, and counts as holding a build back where a
`paused` line stands between.

**Its limit.** The script looks every few seconds, so a shorter wait is missed, and a build it had just let rest is not logged.

**The other outputs kept here**, for the scripts are retired once 511 T22 is live: `prio-line.txt` and `repair-first.txt` (prioritized
hand-ins let on without a turn) and `clear-stand.txt` (hand-ins paused beside one). The line they worked round is gone (516 T01).
