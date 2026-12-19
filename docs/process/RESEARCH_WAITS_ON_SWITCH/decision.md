# RESEARCH_WAITS_ON_SWITCH: research starts only while the research switch is open

## The decision

While `docs/settings/switches.json`'s `research` is `deferred`, no search pass and no page session starts unasked; `make research-open` reopens it, and `RESEARCH_OK` with a reason is the escape.

Label `RULED`: the GM's words stand in `specs/451-time-retro-and-efficiency/request.md` (2026-11-25).

## Its guards

| rule | mechanism |
|---|---|
| research waits while the GM defers it (feature 451 T244, the GM 2026-11-25: *"I would like to essentially defer all of it until at least tomorrow"*): while `docs/settings/switches.json`'s `research` is `deferred`, no search pass and no page session starts unasked | [`rust/guard/tree_rules/src/guards/research_switch_hooks.rs`](../../../rust/guard/tree_rules/src/guards/research_switch_hooks.rs) refuses an Agent dispatch of `research-pass` (a `check-wave` unit too) and a Bash call invoking `make page-session`, naming the switch, its reason and `make research-open`; silent while `open` (a missing or malformed entry reads `open`). Escape `RESEARCH_OK="<reason>"` in the prompt or the command, recorded. `tests/hooks/test-research-switch-hooks.sh` on a fixture tree |
