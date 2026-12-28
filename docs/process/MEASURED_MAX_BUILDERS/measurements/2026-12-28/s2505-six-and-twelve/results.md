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
