# GUARD_ESCAPE_STATES_REASON: a guard's escape states its reason, and every use is recorded

## The decision

A guard escaped by its token must give a reason of at least two words and eight characters, a bare token being refused, and every permitting branch records the escape and its reason so `make audit` can show later why each workaround was taken. The GM, 2026-08-30. The record of his words: `specs/170-escapes-with-reasons/request.md`.

Feature 481 T09 added to it: a token escapes a guard only where it is used as an escape, never where it is mentioned (a grep, a commit message, a heredoc), and a mention resets no counter and deletes no state file; an agent prompt, prose with no command grammar, is the one stated exclusion.

**The record is read.** Every diagram feature, at its close, reads the bypasses logged while it ran (`make audit`, what each outcome means: `rust/guard/shared/records/src/records.rs`) and states in its own files whether each was justified in retrospect (the GM, 2026-08-24). Justified: the reference map is itself being worked on; a tree known to be red is being bisected; the check in question fires only on another map. Not justified: wanting to see everything, or impatience. No check asks for it.

## Its guards

| rule | mechanism |
|---|---|
| an ESCAPE MUST SAY WHY, and every permitting branch records it (GM 2026-08-30: *"we have no way to audit later when this workaround was taken and whether the stated reasons were valid use cases"*). A bare token is REFUSED - the missing thing is the session's reasoning, which no tool can supply - and the floor is two words and eight characters, which excludes `GATE_OK: ok` and admits `CI is down`. `make audit` shows the reasons | [`rust/guard/shared/base/src/escape.rs`](../../../rust/guard/shared/base/src/escape.rs) `escape_reason`/`reason_is_enough` + `escape_or_refuse` in [`scripts/hooks/lib/guardlog.sh`](../../../scripts/hooks/lib/guardlog.sh); `tests/tooling/test_guard_firing_log.py` derives the completeness over **(token, permitting site)** pairs, because two tokens have two sites each and a per-token check passes green while the target branch stays silent |
| an ESCAPE token is an invocation, not a mention: every token goes through `hookmatch.py escape`, so a grep, a commit message or a heredoc does not escape a guard - and does not reset `measure`'s counter or delete `gate`'s state file, which a mention used to do. `pair`'s agent-prompt branch is the one stated exclusion, because a prompt is prose with no command grammar | [`rust/guard/shared/base/src/escape.rs`](../../../rust/guard/shared/base/src/escape.rs) `escape_used`; `tests/tooling/test_guard_firing_log.py` derives both the slug rule and the log-isolation rule over the whole guard tree, because a hand-list of tokens is short by one within a day |
