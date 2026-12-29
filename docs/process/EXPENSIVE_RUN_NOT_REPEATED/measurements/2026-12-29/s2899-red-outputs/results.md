# Red outputs asked for again, and what handing them over would have done (S2899, 2026-12-29)

Method: the session transcripts written in the 17 hours before 2026-12-29 18:00Z were searched for the guard's notice "not run again -
nothing changed", each run counted once by the time it says it ran, from 00:00Z on. Each red output still kept in a pool tree
(`<tree's git directory>/last-run/<key>.log`, its `.rc` not 0) and written since 2026-12-28 18:30Z was joined to the first call in the
transcripts that asked such a check in that tree and was open when the output was written. The output was then compared with what that call
printed, line by line, as `last_run_hooks/red.rs` does.

| what | count |
|---|---|
| answers told to builders | 184 |
| of them a red kept from an earlier call, so asked again on unmoved code | 32 |
| of those, outputs still kept, their first call found | 4 |
| of those 4, handed over by the new rule at the first call | 4 |
| reds not asked again, their first call found | 66 |
| of those 66, handed over though nobody asked for more | 31 |
| kept reds whose first call was not found | 12 |

A tree keeps 20 outputs, so 25 of the 32 were gone, and 3 more had no first call found. The sizes of the 189 reds then kept: 1,145 bytes at
the middle, 1,672 at the mean, 3,582 at nine in ten, 8,934 the longest. So some 35 of 70 reds are handed over, about 420 tokens each.
