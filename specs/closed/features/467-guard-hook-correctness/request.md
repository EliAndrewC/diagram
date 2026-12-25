# The GM's request

Filed 2026-12-01: one of eight features that split feature 462's open tasks (the efficiency backlog, 124 open of 204) by
category, so that no feature grows too large before the process reviewer measures what feature size costs. This one holds
guard and hook correctness: false refusals and misses in the guards (the shell walk, make-only, the Python-program reader, shared::tree, gate-write), each costing a session turn. 466 (the single container first drafted for them) is superseded by 467 to 474.

The GM, 2026-12-01 (verbatim):

> Looking over the tasks moved to 466 I want those done as well. However, I worry that that is too many tasks for a single feature. because I think that we can run into issues when features grow too large. So why don't you actually split the feature into many features with each of the categories you mentioned getting its own feature. That will hopefully prevent any of the features from growing too large until our process reviewer has a chance to measure the effect that feature size has on token consumption. So are you able to split out 466 into 8 different features, one for each of those categories that you listed, and then work all 8 of those features alongside what you are already doing? You can interleave and prioritize them according to the order in which it makes sense to do them. So for example, I would expect that you might need to give priority to the develop branch refactor just because there might be challenges to having literally anything else worked while that is in progress. And I do think that that one is a higher priority than the rest, but other than that, you can work things in whatever priority order the scheduler and existing prioritization mechanisms indicate.

Feature 463 (the develop branch layout) comes first; this feature's tasks are interleaved beside it as the scheduler ranks
them, and held wherever 463's step in progress would make them unsafe.
