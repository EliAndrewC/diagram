The checker before this one, mypy, took 12.7 s from cold, so it was kept running as a daemon that answered in 0.13 s. Each daemon held
415 to 498 MB for as long as it lived and could serve one working tree alone, so several sessions at once held gigabytes.

- `check_one_shot`: pyrefly's cold run was within about half a second of the warm daemon and gave its 234 MB back at exit, so a daemon
  had nothing left to save. The configuration fell short of the whole engine: the run covered only the files `project-includes`
  listed in `pyproject.toml`, at first the same list mypy had checked, because the change of checker was not to shorten it. The
  list held only engine code under `l7r/diagram/`: the
  map-generating packages until they were deleted, the `ci` package, the compound modules, `switches.py`, and named files of
  `tools/` and `pipeline/`. Not on it, and so unchecked, were the rest of the engine's Python, such as the interactive page's
  code and the other tools; the scripts under `scripts/`, the guards' among them; the pool's map generators; and the tests. No source says why any
  of these was left off.
- `planted_error_fails`: the test planted one wrong argument type to show that pyrefly, run under the project's own rules, could fail
  the target. One planted error was enough: the test asked whether the check could fail, not what each of its rules caught. It ran
  under the project's own rules and not the checker's defaults, so that it tested what the gate ran. The ignore was for a fault
  of the checker's own: it misread one form of dictionary lookup, at 15 places on the day it was adopted.
