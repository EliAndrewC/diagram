# HISTORY_NEVER_REWRITTEN: git history is never rewritten

## The decision

No session rewrites git history or force-pushes: no rebase, `pull --rebase`, `merge --squash`, `commit --amend` or `git push --force`. The guard has no escape, since a "never" with an escape stops meaning never.

## Its guards

| rule | mechanism |
|---|---|
| never `git push --force`; never rewrite history (rebase, pull --rebase, merge --squash, commit --amend) | [`rust/guard/tree_rules/src/guards/repo_safety_hooks.rs`](../../../rust/guard/tree_rules/src/guards/repo_safety_hooks.rs) - no escape; "never" stops meaning never the moment one exists |
