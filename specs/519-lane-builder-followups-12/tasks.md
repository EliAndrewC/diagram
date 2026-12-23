# Tasks - feature 519, 516's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [kind: local/tooling] a source archived with a page and no text.txt is named in the archive's .ignore as it is saved: since 2026-12-23 a search of the source archive reads text.txt, capture.json and the pages .ignore names, 133 that day, never the 19.8 GB of pages, PDFs and images (43 GB read in 50 s, the GM's desktop frozen); a new source with a page alone would not be found until the list is made again
      research: rendering
- [ ] T02 [perf] [kind: speed/tooling] [benefit: unknown, GUESS] the lane's watchdog keeps no log whole in memory: it held 0.4 GB and memguard killed it at 1:50 PM ET on 2026-12-23, its files 16 to 18 MB; measured first, then read by their tails; it is stopped by the coordinator until then
      research: rendering
- [ ] T03 [kind: mechanism/tooling] a process that no live session, builder or runner stands above, and that takes processor time or memory, is noticed and said (the GM, 2026-12-23: 'there was something that no one was watching'): the watch goes through every process group with no live owner, sums the processor time and memory of each kind, and past a bar for some minutes names it once with its command, its age and the session that started it, and where that session is gone and its kind is known to hold no work, ends it; what stands alone by design (the lane's runners, a hand-in's detached run, the page queues) is on a named list. It lives in a runner that always runs, never in one that can be switched off (RN-247). Seen that day: 42 orphans of one form took 3.3 cores for up to an hour and Host found them, not we. A working reader of it: /home/agent/.claude/jobs/dee7e504/tmp/nobody.py, copied to /diagram/.git/l7r-handoffs/nobody.py
      research: rendering
- [ ] T04 [bugfix] [kind: local/tooling] make file-staged refuses a commit that leaves a .rs file over the line bar, by the file-scale check on the changed files alone, in milliseconds and compiling nothing: a hand fix that took tool.rs to 1,032 lines turned promotion check-3729 red after 14.8 minutes (2026-12-23)
      research: rendering
- [ ] T08 [bugfix] [kind: local/tooling] make plan-delta leaves a feature's plan/decisions-*.md parts out of its bundle and its digest, so a plan review is not shown the decisions (521's reviewer had to be given the file by hand, 2026-12-23) and a later edit there owes no review; found by the agents that filed 520 and 521
      research: rendering
- [ ] T09 [bugfix] [kind: local/tooling] make page-session has no count and no stop: (1) a start past the GM's nine research sessions is refused, the count a recorded setting beside builders and builders-light; (2) STOP=<tree> ends a queue's runner and writes a STOPPED line in its run log, with the reason. On 2026-12-23 at 3:44 PM ET a tenth session was started by hand, its runner ended with no such line, and the GM's status line counted it and read DEAD for nine minutes. Until then the coordinator's start-queue.sh and stop-queue.sh do both.
      research: rendering
- [ ] T10 [bugfix] [kind: local/tooling] the Stop's READY FOR THE GM notice reads the tree the session stands in, so where that is /diagram (main, behind while validation is held) it asks the GM again for what they already gave: 495 T43 stood ticked and its gm-review row reviewed on staging and the notice still named it, twice on 2026-12-23 (rust/guard/questions/src/guards/escalation_hooks/gm_ready.rs). It reads the task lists and gm-review.jsonl of refs/heads/staging, and names no ticked task; pinned by a test with main behind staging
      research: rendering
