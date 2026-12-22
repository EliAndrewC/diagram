# RECIPE_COMMENT_NEVER_RUNS: a Makefile recipe comment never runs

## The decision

A `: "..."` recipe comment in any Makefile holds no unescaped backtick or `$$(`, so it can never run what it names; an edit adding one is refused before the marker escape, with no escape of its own, since it is a shell fact and not a policy.

Label `RULED`: the GM's words stand in `specs/212-guards-that-do-the-right-thing/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **a recipe comment must not RUN**: an Edit or Write to ANY Makefile whose `: "..."` recipe comment holds an unescaped backtick or `$$(` is refused BEFORE the marker escape and has no escape token - a shell fact, not a policy; `\`` and `\$$(` pass. The why: a `: "... \`make test-full\` ..."` comment once ran `make test-full` from inside test-full and recursed 914 levels to the container's 2,048-process limit, and the GM ruled that a note saying not to do it again *"is not a good way to reliably make sure that the problem does not recur"* | the same script, `recipe-comment-substitution`; the detector is `recipe_hazards` in `rust/guard/command_rules/src/guards/guard_file_hooks.rs`, and its own tests (`guard_file_hooks/tests.rs` beside it) scan every Makefile in the tree and prove the detector fires; `tests/hooks/test-guard-file-hooks.sh` section 5 |
