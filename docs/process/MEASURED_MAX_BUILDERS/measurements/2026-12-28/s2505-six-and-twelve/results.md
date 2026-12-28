# Six builders against twelve, seven compiler places (S2505, 2026-12-28)

Six: 18:20Z to 19:36Z. Twelve: 19:59Z to 20:57Z (from 19:37Z, the first 22 minutes on the laptop's battery and left out). A fixed compile
every two minutes and the machine's counters every minute (`probe.py`); its bands keep only the minutes at a steady 25 W cap, the drive's
trims and a killed process left out (`bands.py`): 109 minutes and 57 compiles at 5 to 7 builders, 17 minutes and 10 compiles at 10 to 13.

| figure | six | twelve |
|---|---|---|
| tasks handed in an hour (24 and 22 tasks) | 18.9 | 22.8 |
| compiled tasks an hour | 13.4 | 19.7 |
| middle minutes of a compiled task | 18.0 | 25.6 |
| the fixed compile, middle seconds | 7.5 | 11.7 |
| builders over that time, the work a minute can carry | 0.81 | 1.00 |
| waited on a processor, the disk, memory, % of the time | 12, 23, 2 | 21, 32, 6 |
| processor idle, % | 26 | 6 |
| ordinary builds' wait for a place, minutes an hour | 18 | 126 |
| builds over 3 minutes, minutes an hour | 56 | 253 |
| of the time that held tasks up, compiling and waiting for a place | 18% | 23% |

- Twelve does some 20 to 25% more by two ways of counting, and is not shown to: `make how-sure` was not asked, and one hour a side is short.
- The same compile by the power cap at 5 to 9 builders: 14.3 s at 18 W (4 compiles), 11.1 at 20 W (3), 7.6 at 25 W (67) (`bycap.txt`).
- Files read again from the disk did not rise with the builders, so memory crowding the kept files out is not shown.
- Changed meanwhile: builders at low effort from 19:23Z, plan reviews on Sonnet from about 19:45Z. Not run: twelve with ten places.

## How many builds waited for a first place at once

From the slot-wait lines' starts and ends (`queue.py`); the share of the time that so many waited. At 6 builders and 7 places two places more
would have left nobody waiting some 90% of the time, at 12 and 7 five more, at 12 and 10 two: least figures, since more compilers at once
are each slower. `compiler-places` went from 7 to 9 at 22:26Z on that; the hours since had few builders at work, so their row shows little.

```
12 builders, 10 slots (300 min) waiting at once 0: 54%, 1: 23%, 2: 13%, 3: 4%, 4: 4%, 5: 1%, 6: 0%, 7: 0%, 8: 0%, 9: 0% | mean 0.94
6, 7 slots (76 min) waiting at once 0: 62%, 1: 22%, 2: 13%, 3: 2% | mean 0.55
12, 7 slots (58 min) waiting at once 0: 29%, 1: 23%, 2: 12%, 3: 8%, 4: 10%, 5: 10%, 6: 4%, 7: 3% | mean 2.08
6, 7 slots, later (86 min) waiting at once 0: 61%, 1: 20%, 2: 9%, 3: 2%, 4: 3%, 5: 5%, 6: 1% | mean 0.86
6, 9 slots (23 min) waiting at once 0: 96%, 1: 4% | mean 0.04
Counter()
```

Waits for a first place in the short line, minutes an hour, all builders together: none at 6 and 7 in 76 minutes; 6 at 12 and 7 (20 waits,
middle 5 s, nine in ten under 48 s); 2 at 12 and 10 (39 waits, 9 s, 43 s) (`builds.py`). Not counted: running builds short of a further place.
