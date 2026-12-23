# Staging's shared tool builds that ran on after staging had moved (516 T54)

2026-12-23. Question: how often does staging's shared build compile on for a tip staging has already left, how long does it then run, and how
many of those builds does a builder's tree still need? The window is 516 T51's, 2026-12-21T17:00Z to 2026-12-23T17:00Z.

**Answer.** Of 70 staging builds that compiled (266 minutes), 15 were overtaken by a tip with other tool sources. In 12 no builder's tree stood at
the left tip: 43 minutes were left to run, the most a cut could have freed. In 3 one did: 37 minutes, which a cut would have taken from that tree.

| overtaken while compiling | builds | minutes left to run |
|---|---|---|
| no builder's tree at the left tip | 12 | 43 |
| a builder's tree standing there | 3 | 37 |

## Method and limits

    python3 -I cuts.py /diagram/.git ~/.cache/l7r-tools/build.log scripts/hooks/lib/tool-source.sh 2026-12-21T17:00:00Z 2026-12-23T17:00:00Z

- Builds are matched to their `Phase` lines by start time alone, as in 516 T51. That record counts 69 staging builds, 251 minutes, for the same
  window: the difference, one build and 15 minutes, was not traced.
- The minutes are an upper bound: a cut waits for the crates under way.
- A second overtaken build in a row is not counted, since the rule lets it run. Trees that waited for a left tip are not seen in the logs and not
  taken out.
- What the freed tokens would have sped up is not measured.
