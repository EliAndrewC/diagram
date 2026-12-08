# PYTHON_TYPECHECK_ONE_SHOT: the type check ran once, so nothing stayed resident

## The decision

The engine's type check was one-shot pyrefly over the whole engine, so no checker stayed resident and nothing needed sweeping. Retired: the Python engine and its type check's test were deleted (feature 449 T78, ad8097a50b), and no file under the citation reader's roots runs a type check of it. Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| the type check is one-shot pyrefly (about 0.6 s cold over the whole engine), so nothing stays resident and nothing needs sweeping | `TYPECHECK` in the skill Makefile; `[tool.pyrefly]` in its `pyproject.toml`; `tests/tooling/test_typecheck.py` (the check can fail a target) |
