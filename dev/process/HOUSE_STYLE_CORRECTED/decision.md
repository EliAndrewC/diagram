# HOUSE_STYLE_CORRECTED: house style is corrected where the fix is exact

## The decision

Prose, tests, comments and identifiers use hyphens only and American spellings. Where the fix is an exact substitution, the text is corrected and the session told, never refused; the GM's own writing and the files that must quote the rule keep their own.

## Its guards

| rule | mechanism |
|---|---|
| hyphens only; American spellings | [`rust/guard/shared/src/guards/house_style_hooks.rs`](../../../rust/guard/shared/src/guards/house_style_hooks.rs) CORRECTS the text rather than refusing the edit: both rules are exact substitutions from CLAUDE.md's own table, so the fix is applied and the session is told. It never corrects a word inside a backtick span (a token being NAMED, not used) and never corrects the GM's verbatim `specs/*/request.md`, which stays on the refusal path so a person decides (Principle V); it exempts the GM's writing and the files that must quote the rule |
