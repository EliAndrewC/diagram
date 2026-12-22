---
kind: adopted
title: several research queues at once, one archive search at a time
for: the knobs embed-places (1) and research-trees (3) of make tiers (501 T97) - l7r-embed serve holds the flock of one of the machine's places while its model is loaded (rust/embed/src/places.rs), and make page-session runs each queue in a pages tree of its own (rust/gate/crates/pages/src/trees.rs), refused past the count; and how often a waiting search looks and says so
measured: 2026-12-22
measurement: a loaded model held 1.13 GB for a question and 1.34 GB for a batch of 8 passages of 1,600 characters, on 4 threads (501 T97's task line)
first-audit: once ten queues have run beside another, the run logs' queues at once and the searches' waits
command: make tiers
falsifier: a research queue refused for want of a tree while the machine had memory and CPU free, or a search that waited longer than its holder's own run
threshold: either in 3 of 10 queues (GUESS)
cost: one lock file a place, one worktree a queue, made as first needed and kept
last-audited: never
cadence-days: 30
covers: embed-places
covers: EMBED_PLACES
covers: research-trees
covers: RESEARCH_TREES
covers: POLL
covers: NOTICE
---

The count of 1 is the GM's (2026-12-22: "only one of them can be doing an archive search at any given time"). The three trees are the
GM's "several", unmeasured, a GUESS; so are the half second between a waiting search's looks and the minute between its notices.
