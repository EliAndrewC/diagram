# HEADLESS_SESSION_RESUMED: a headless session gone quiet is ended and resumed

## The decision

The page-session runner ends and resumes a headless session silent 15 minutes with its process alive, at most eight times, naming the agents' reports it has not taken up, and resumes after 5 quiet minutes a session whose turn ended with reports waiting. The row names no ruling of the GM's, so its label is `CONVENTION`.

## Its guards

| rule | mechanism |
|---|---|
| **FEATURE 295's FIXES TO FOUR GUARDS AND THE RUNNER** (2026-09-30, the misfires feature 291's and 292's sessions hit). `finished-run`: a waiter counts when it names the run's log through a variable (`S=<dir>; ... $S/x.log`) or names the LAST file of the chain the make runs in, existing yet or not. `review-round`: a dispatch's own line beginning `MODE` decides an exception check or a plan review (after `MODE 2/3`). The page-session runner: a headless session silent 15 minutes with its process alive is ended and resumed at once, at most eight times - and (feature 317, 2026-10-03) the resume names a file of the agents' reports its transcript queued and the process never took up (`undelivered`, `returned_file`), so it does not dispatch them again, and a session whose turn has ended with reports waiting is resumed after 5 quiet minutes (`RETURNED_AFTER`, `turn_ended`). `no-poll`: a backgrounded PERIODIC report (a POLL_OK reason naming a period or a report, or a loop ending on elapsed time alone or never) is refused with the exact `CronCreate` call, before the POLL_OK escape (escape `CRON_OK`); an inserted ceiling or proof-of-life clause is escaped for the quoting it lands in; a `sleep` counts as a busy-wait only inside a loop | `finished-run-hooks.sh` `files_named`; `_hm_review_round.classify_mode`; `rust/gate/crates/pages/src/runner/watch.rs`; `l7r_base::wait`'s `periodic`, its quoting fit and `sleep_in_loop`. Cases in `test-finished-run-hooks.sh` 6g, `test-review-round-hooks.sh` 9, `test-no-poll-hooks.sh` (the feature-295 sections) and `tests/tooling/test_page_session.py`; `specs/295-hook-misfires-and-silent-stalls/research.md` R1-R7 |
