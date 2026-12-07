# GUARD_ESCAPE_STATES_REASON: a guard's escape states its reason, and every use is recorded

## The decision

A guard escaped by its token must give a reason of at least two words and eight characters, a bare token being refused, and every permitting branch records the escape and its reason so `make audit` can show later why each workaround was taken. The GM, 2026-08-30. The record of his words: `specs/170-escapes-with-reasons/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| an ESCAPE MUST SAY WHY, and every permitting branch records it (GM 2026-08-30: *"we have no way to audit later when this workaround was taken and whether the stated reasons were valid use cases"*). A bare token is REFUSED - the missing thing is the session's reasoning, which no tool can supply - and the floor is two words and eight characters, which excludes `GATE_OK: ok` and admits `CI is down`. `make audit` shows the reasons | [`rust/guard/shared/src/escape.rs`](../../../rust/guard/shared/src/escape.rs) `escape_reason`/`reason_is_enough` + `escape_or_refuse` in [`scripts/hooks/lib/guardlog.sh`](../../../scripts/hooks/lib/guardlog.sh); `tests/tooling/test_guard_firing_log.py` derives the completeness over **(token, permitting site)** pairs, because two tokens have two sites each and a per-token check passes green while the target branch stays silent |
