# Hand-ins stopped on lost swaps with 501 T91 live (501 T81)

Measured 2026-12-24T02:00Z from the hand-ins' `swap` lines of `l7r-events/`, 2026-12-22T18:44Z (T91's landing) to 2026-12-24T02:00Z, by
`../../2026-12-22/501-t75-carry-span/carry.sh` and a count of each tree's and task's swaps lost in a row; builders' ends from the STATE line
of the 307 reports written since T91's landing.

| what | figure |
|---|---|
| swaps of `staging` won, lost | 294, 470 |
| hand-ins that lost 4 swaps or more in a row | 24 |
| of those, on `staging` later | 24 (501 T96 from another tree) |
| of those, whose report says its builder ended on the lost swaps | 1 (505 T03: report 2026-12-23T01:53Z, on `staging` 05:50Z) |
| the last hour with a fourth swap lost in a row | 2026-12-23T10Z |

516 T01 (6436d23e56, 2026-12-23T20:26Z) then took the building out of the span and raised `HAND_IN_TRIES` to 10, so a stop is now 11
swaps lost in a row. The two days this count was to cover had not passed, and what they hold is two different hand-ins.
