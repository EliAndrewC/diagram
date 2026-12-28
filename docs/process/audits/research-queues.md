---
kind: adopted
title: several research queues at once, one archive search at a time
for: the knobs embed-places (1) and research-trees (3 built in, 9 on the record) of make tiers (501 T97) - the one l7r-embed server that the searches of trees on the same code share (502 T27, rust/embed/src/host.rs) holds the flock of one of the machine's places while its model is loaded (rust/embed/src/places.rs), and make page-session runs each queue in a pages tree of its own (rust/gate/crates/pages/src/trees.rs), refused past the count; and how often a waiting server looks and says so, how long the server waits for a caller before it ends (120 s idle, 2 s where another waits, 10 s for a request half sent), how long a search waits for a server it started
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
covers: FRESH
covers: IDLE
covers: YIELD
covers: QUIET
covers: START
covers: LOOK
covers: STALL_PCT
---

The count of 1 is the GM's (`F501/request.md`, "2026-12-22: several research sessions at once, the archive search one at a time").
The three trees are the GM's "several", unmeasured, a GUESS; so are the half second between a waiting search's looks and the minute
between its notices.

Since 502 T27 the count is of MODELS, not of searches: any number of searches run at once on one server's model, and a second place would
serve only a tree whose embedder code differs. The server's own times are GUESSes, unmeasured; 502 T41 measures two and three searches at
once.

Nine research sessions at once are the GM's (2026-12-24), on the record in `docs/settings/switches.json`.

WHAT RESEARCH COST IN BLOCKING, 2026-12-25 (S1602; `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1602-research-blocking/results.md`):
not known. `make task-time` books 0.0 blocking minutes to research both on 2026-11-24, in the build's own tree, and on 2026-12-23, in 11
trees of its own, but by default: no page session's brief said what it blocks. The session stood idle beside a page session alone for 0
and 40.2 minutes. The trees stay as they are; S1720 makes each brief say it.

`STALL_PCT`, 10% (`rust/embed/src/room.rs`, S2255), a GUESS: past this share of the last minute with every process stalled on memory no model is loaded. It
repeats `START_STALL_PCT`, a builder's start (`builder-count-auto.md`), since that crate is built from its own sources alone. Too high where the server is
killed for memory just after a load, too low where searches wait while memory stands free.
