# What sends a hand-in back at its last step (501 T91)

Measured 2026-12-22 over 2026-12-20T14:00Z to 2026-12-22T14:30Z, before the change. No hand-in of the window ran on 501 T75's code: the
coordinator's tool did not hold 5de183ec84 yet, so what T75 alone leaves was not measured; its shorter carry removes no lost swap by itself.

| what | figure | how |
|---|---|---|
| swaps of `staging` won, lost | 273, 238 | `../501-t75-carry-span/carry.sh` |
| hand-ins stopped after 4 lost swaps | 19 | the same |
| 2026-12-22 08:00Z to 14:10Z alone: won, lost, stopped | 9, 47, 6 | the same |
| a hand-in's last try: median, 90th, 99th percentile, longest | 58 s, 217 s, 610 s, 1,187 s; 448 min in all | `spans.sh` |
| a whole hand-in, its carries with it: the same | 107 s, 681 s, 1,968 s, 11,520 s; 1,386 min in all | `spans.sh` |

The last tries alone fill 448 of the window's 2,910 minutes, so hand-ins that take turns have room: about 15% of the clock.

What moved `staging`, its 922 first-parent moves by the paths each changed (`movers.sh`; a hand-in is told by its subject, `<n> T<n>`):

| the move | `specs/` alone | `docs/` too | code |
|---|---|---|---|
| a hand-in | 49 | 86 | 211 |
| a filing | 429 | 6 | 0 |
| another | 53 | 54 | 34 |

So 531 moves (58%) changed `specs/` alone, and 346 (38%) were hand-ins; the turns answer the second, the cheap carry past a filing most of
the first (not those in a feature the hand-in's work touches, whose share was not counted). The rest is about 10%.

After: run the same three scripts over two days once the coordinator's tool holds this change.
