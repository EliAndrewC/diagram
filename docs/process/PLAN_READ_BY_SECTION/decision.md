# PLAN_READ_BY_SECTION: a feature's finished records are read in parts, never whole

## The decision

A feature's finished records (`plan-done.md`, `tasks-done.md`) are cut, whole task by whole task, into parts of a bounded size under the feature's `archive/` with an index, and a feature's report's large sections into parts beside it, so a reader or a tool reads the part it needs, under the Read tool's one-call cap, never the whole file (451 T537, on the request of 462's `request.md`, 2026-11-27; 462 T555).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `BOUND` (shared `features/archive.rs`) | 64 KiB | GUESS (451 T537) | the Read tool's one-call cap and its 2,000-line default |
