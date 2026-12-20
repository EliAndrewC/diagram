---
kind: adopted
title: a move of staging or develop waits up to 10 s for another git process to let go of the ref's lock
for: a hand-in, a taking of main or a tier's move does not fail because another git process held the ref's lock for a moment (496 T06's hand-in, 2026-12-18, mended by hand)
measured: unmeasured
first-audit: the hand-ins' swap steps that ended refused, and the longest that moved the ref, from the event logs
measurement: none yet - the one lock observed was gone when looked at, its holder and its length not known
command: jq -c 'select(.src=="hand-in" and .step=="swap")' "$(git rev-parse --git-common-dir)"/l7r-events/*.jsonl
falsifier: a move refused on a lock that a live git process held and then let go
threshold: 1 such refusal (GUESS)
cost: nothing where no lock is held; up to 10 s before a lock left by a dead process is said
last-audited: never
cadence-days: 30
covers: REF_LOCK_WAIT_MS
covers: WAITED_MS
---
The one function that moves either ref (`rust/gate/crates/land_base/src/branches.rs`, `advance`) gives its `git update-ref` this
wait as `core.filesRefLockTimeout`, git's own bounded retry, 0.1 s where unset. `REF_LOCK_WAIT_MS` = 10,000 is a GUESS: a ref's
lock is held for one write, so ten seconds outlasts a writer slowed by a busy disk. Past it the hand-in leaves its work as a stop
that the same command resumes, and git's words name the lock file to remove where a process died holding it.
