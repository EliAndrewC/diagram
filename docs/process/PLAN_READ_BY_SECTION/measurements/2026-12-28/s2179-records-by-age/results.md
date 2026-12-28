# Do a feature's records cost its builders more as it ages, and who opens the old flat ones (S2179), 2026-12-28

Left open by S2167 in the reviewer notes RN-018 and RN-019. Read: every transcript of the project still kept, 16,895 sessions from
2026-12-17T17:48Z to 2026-12-28T21:38Z, by S2167's `extract.py`; none sampled. `growth.py` and `flat_reads.py`, here, print what follows.

## 1. Growth with a feature's age (RN-019)

A feature's builders in the order they started, its first third against its last third. "Read once" is the tokens of feature and task
records a builder took in; "share" adds every later call that read them again, over all its input. Medians of builders.

| feature | days | builders | read once, first to last | share, first to last |
|---|---:|---:|---:|---:|
| 491 | 7 | 170 | 31,428 to 28,962 | 0.131 to 0.136 |
| 503 | 5 | 133 | 53,328 to 43,512 | 0.229 to 0.192 |
| 497 | 6 | 115 | 29,160 to 12,571 | 0.131 to 0.103 |
| 499 | 6 | 107 | 16,383 to 18,716 | 0.090 to 0.132 |
| 494 | 5 | 100 | 28,717 to 27,781 | 0.110 to 0.151 |
| 501 | 5 | 96 | 25,503 to 28,431 | 0.151 to 0.160 |
| 495 | 6 | 91 | 33,526 to 18,119 | 0.145 to 0.159 |
| 498 | 6 | 76 | 33,944 to 38,330 | 0.165 to 0.142 |
| 489 | 7 | 45 | 26,975 to 28,994 | 0.111 to 0.128 |
| 490 | 7 | 44 | 22,758 to 21,577 | 0.136 to 0.204 |

- **No growth shown in what is read**: last over first is 0.97 at the median of the ten, higher in 4 of them and lower in 6.
- **The share is 1.10 at the median**, higher in 7 and lower in 3. With ten features that is within chance, and since what is read did not
  rise, it would be the rest of a builder's input that moved.
- **Which were counted**: the features whose builders started on 5 days or more, with 15 builders or more; 10 of the 37 labels a brief
  carried. All ran under the cap of 100 tasks. It says nothing of a feature as long as 451, whose transcripts are gone.

## 2. Who opened the flat records (RN-018)

96 calls in 64 of the 16,895 sessions named a flat `plan-done.md` or `tasks-done.md` of a feature cut by S2179. They returned 782,315
bytes in all, and 5 of them more than 20,000. A call that named such a file with others counts whole, and so do this task's own, so it is an
upper bound. The old records cost little today; what the cut ends is the chance of a whole read of one, up to 381,651 bytes.
