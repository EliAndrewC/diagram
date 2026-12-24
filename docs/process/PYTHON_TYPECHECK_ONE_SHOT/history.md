## 2026-08-28: one cold run in place of the daemon (142 T09, T10)

- **Weighed**: mypy behind its daemon, against a checker written in Rust and run cold each time: ty or pyrefly. The GM asked for the
  trial and accepted its result; their words are in `specs/142-rust-type-checker/gm-request.md` and that feature's `report.md`, and
  the measurements in its `research.md`, R2, R3 and R6.
- **Taken**: `check_one_shot` and `planted_error_fails`, with pyrefly 1.2.0: 0.64 s cold over 163 files.
- **Rejected**: ty 0.0.75, as fast at 0.46 s: it has no rule against a function with no type annotations, which the project relied on.
  The daemon with a sweep and a session-end hook to stop it: machinery needed only because the daemon was. mypy kept
  installed as a cross-check: the GM had it removed completely.
- **Reopens**: a type check slow enough from cold that a resident one is proposed again.

## 2026-11-10: retired with the Python-only checks (449 T78)

- **Weighed**: keeping the Python tests and the checks whose only subject was Python source until each file was ported, against deleting
  them at once. The GM's words are in `specs/449-rust-codebase/spec.md`, FR-001b.
- **Taken**: retired, both rules (ad8097a50b). Python that still ran before its port was left to `ruff check` for outright errors, the
  guards' suites and each port's comparison with its Python.
- **Rejected**: keeping them to the end of the port: the Python was known to work and was being deleted, not changed. The cost
  accepted was that a fault put into Python still in use would be caught later, or only in use.
- **Reopens**: Python code that the project runs, or a type checker for it, proposed again.
- **Measurements**: how the check did in its life, and whether it is still rightly retired
  - `2026-12-24T15-05-30Z`: of 1,905 recorded `make done` runs, 14 failed the type check, 3 of them on it alone; where its time was kept (265 runs) the
    median was 1 s and the longest 3 s, in whole seconds. No Python is tracked outside `docs/` and `specs/`, and no Makefile names a
    type checker.
