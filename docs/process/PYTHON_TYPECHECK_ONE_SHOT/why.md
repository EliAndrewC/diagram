The checker before this one, mypy, took 12.7 s from cold, so it was kept running as a daemon that answered in 0.13 s. Each daemon held
415 to 498 MB for as long as it lived and could serve one working tree alone, so several sessions at once held gigabytes.

- `check_one_shot`: pyrefly's cold run was within about half a second of the warm daemon and gave its 234 MB back at exit, so a daemon
  had nothing left to save. It covered the files `project-includes` listed in `pyproject.toml`, the same list mypy had checked. The
  tests were not on it; no source says why.
- `planted_error_fails`: a checker that passes everything is worse than none, and a green run does not show which it is. One planted
  error, a wrong argument type, was enough: the test asked whether the check could fail, not what each of its rules caught. It ran
  under the project's own rules and not the checker's defaults, so that it tested what the gate ran. The ignore was for a fault
  of the checker's own: it misread one form of dictionary lookup, at 15 places on the day it was adopted.
