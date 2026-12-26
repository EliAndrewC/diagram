# The fourth wide place judged again (494 T80, 2026-12-20)

Load this file when: you are judging the fourth wide place (`L7R_BUILD_SLOTS_ROOM`) at the policy `places`, or re-running its trial.

**Kept, for the policy `places`.** At the default policy `tokens` (494 T22) no build waits for a place, so there it decides nothing.

THE ALTERNATION THE TASK ASKED FOR WAS NOT RUN. Since 494 T22 landed, three places against four exist only with the whole machine put
back to `places`, which would end T22's live trial before 497 T53 has read it. Two readings of recorded data stand in for it.

## The same matching, four more hours after

489 T81's after window ended at 12-19 13:00Z. It runs to 17:00Z here, the last whole hour before the express lane (489 T47, on `develop`
at 17:05Z). The before hours are the same 18, and `before.json` came out byte for byte as T81 saved it.

    D=docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-18/489-t74-fourth-place
    python3 -I $D/raw.py 2026-12-18T19:00:00Z 2026-12-19T17:00:00Z > after.json
    python3 -I $D/match.py $D/before.json after.json                 # matched.txt

| hours with mean rustc at least | pairs | slot and token waits a build | without the hour 12-18 16:00Z |
|---|---|---|---|
| 4.0 | 12 of 22 | 34.9 to 18.0 s (-48%), lower in 12 | 6 pairs, 25.8 to 13.0 s (-50%), lower in 6 |
| 5.3 | 10 of 20 | 38.8 to 19.8 s (-49%), lower in 10 | 4 pairs, 30.0 to 14.5 s (-52%), lower in 4 |

- The doubt this task was filed on is answered: T81 had 3 pairs (-31%) and 1 (no change) without that hour.
- Memory over the 22 hours: 7.3 GiB anonymous at the most, with four wide builds running, and no OOM kill.
- Test builds' median in the paired hours: 17.1 to 26.4 s, the mean 39.6 to 44.3 s, as T81 found. From 5.0 up it fell.
- An hour, not a build, the waits did not fall (-1% at 4.0, +5% at 5.3): more builds were asked for.
- It is still a before and an after. 489 T61, T79 and T80 landed as the after window opened and 495 T36 in its last hour, each to save builds.

## Both widths over the same arrivals

`replay.py` runs 494 T22's model over the 22 hours' 7,883 builds with the compiler tokens as they stood then: two critical, six shared,
none lent. Only the places differ, which is what an alternation would hold still. Output: `replay.txt`.

| most rustc a build uses (a GUESS) | long builds' wait, three to four places | asked to done |
|---|---|---|
| 2 | 2,573 to 927 min (-64%) | 5,824 to 4,552 min (-22%) |
| 4 | 2,879 to 1,127 min (-61%) | 6,021 to 4,630 min (-23%) |
| 6 | 2,347 to 1,031 min (-56%) | 5,349 to 4,409 min (-18%) |

- THE MINUTES ARE NO FORECAST: the long builds waited 3,405 min in truth, three times the model's 927 to 1,127 at four places. The sign is what it shows.
- It charges nothing for builds slowed by sharing the cores, so it favors the fourth place.
- The script's two-place rows are no finding: they swing from 9,152 to 621,741 min with the guess.

## What would reopen it

Nothing while `tokens` stands. If `places` is brought back for good: an OOM kill, or over 8 GiB anonymous with four wide builds running,
at a 10 GiB limit; or the alternation then run and the waits a build no lower at two room slots than at one.
