# A builder's cache kept an hour against 5 minutes (2026-12-28)

`python3 -I life.py` reprices each builder's calls: a write 2 (an hour) or 1.25 (5 minutes), a read 0.05, and at 5 minutes the whole context
written again after a gap of more than 270 s between two calls. The price of the cache alone, output left out.

| builders started (UTC) | builders | an hour | 5 minutes | builders with no such gap |
|---|---|---|---|---|
| 12-27 16:00 to 12-28 04:00 | 131 | 75.1 M | 62.0 M | 122 |
| 12-28 04:00 to 15:00, up to 12 at once | 254 | 158.7 M | 168.4 M | 170 |
| 12-28 15:00 to 19:30, 6 or fewer | 120 | 67.9 M | 54.7 M | 111 |
| 12-28 19:30 on, up to 12 | 48 | 22.0 M | 17.5 M | 45 |

Since 15:00, 20% less of the cache's price, some 15% of all a builder's. In the slow hours, when compiles took long, 6% more. The gap is read
from call to call, so a wait on a compile or a review is in it. Not known: what a builder does otherwise once its cache is short. It is worked
out from past calls, not measured after; run `life.py` again after 40 builders on 5 minutes.

Read again at 21:22Z, by the count of builders allowed (`life.py` with these windows; tasks not alike):

| builders started (UTC) | builders | with such a gap | cache at 5 minutes, a builder |
|---|---|---|---|
| 6 allowed, 7 places, 16:15 to 19:20 | 91 | 2 | 414 k |
| 12 allowed, 7 places, 19:37 to 20:57 | 48 | 8 | 483 k |
| up to 12, 10 places, 04:00 to 15:00, often at 17.5 W | 254 | 84 | 663 k |
