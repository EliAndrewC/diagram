---
kind: adopted
title: staging and develop pushed to origin as backups only once they have stood ahead of main an hour or 20 commits
for: the two branches of the tools stand only in the clone's repository; work stuck on them is lost with the disk unless backed up, and a push on every move would push while work flows
measured: unmeasured
first-audit: the backup-push lines of the lane's log once hand-in-base is staged (461 T142's switch) - how many, their seconds, how many failed
measurement: none yet - no tool moves staging or develop past the bound until the hand-in onto staging (461 T133) and the tiers (T135) run
command: grep '"event":"backup-push"' "$(git rev-parse --git-common-dir)/l7r-lane/lane.jsonl"
falsifier: work lost from staging or develop that had stood ahead of main past the bound with no push; or pushes while hand-ins were landing normally
threshold: 1 such loss, or a push an hour while main moved within the hour (GUESS)
cost: one detached `git push` of a branch's new commits at most once a bound a branch; no tool waits on it
last-audited: never
cadence-days: 30
covers: STAGE_BACKUP_S
covers: STAGE_BACKUP_COMMITS
---
The backup push (`rust/gate/crates/land/src/land/backup.rs`, feature 461 T145, plan D16's "The backup push"): after each swap of
`staging` or `develop`, the branch is pushed to origin by a detached `l7r-gate backup-push <branch>` only where it has stood ahead
of `origin/main` past a bound - its oldest commit main lacks older than `STAGE_BACKUP_S`, or more than `STAGE_BACKUP_COMMITS`
commits main lacks - and again only after another bound's worth since that push.

`STAGE_BACKUP_S` = 3600 is a GUESS seeded from the GM's "once every hour or something" (2026-11-28, request.md). `STAGE_BACKUP_COMMITS`
= 20 is a GUESS: about three hours of hand-ins at the 126 in 21.5 hours the pool's log showed on 2026-11-28, so the time fires as a
rule and the count only in a burst. Weighed: a push on every move (pushes while work flows, against the GM's "only when work is
stuck"), and a timer (a process to keep alive for a check the moves already give).
