# CONTAINER_MISSING_PROGRAM_SUDO: in a container, a missing program is a reminder of sudo

## The decision

In a container, every time a command reports a program missing, or a check for a program finds none, the session is reminded that it has sudo; outside a container, and on a found program, nothing is said. A user-level rule for every project, not this repository's alone. The GM, 2026-10-01. The record of his words: `specs/301-record-site/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **IN A CONTAINER, A MISSING PROGRAM IS A REMINDER OF SUDO** - USER-LEVEL, every project (GM 2026-10-01: *"every time you run a command and then get a message about that command not being found ... a hook that reminds you that you have"* sudo, covering *"both which and really just all of the different ways that you would check to see whether something exists"*, and *"ideally the hook would check and see whether or not we are in a container"*) | `~/.claude/hooks/missing-program-hook.sh`, registered in `~/.claude/settings.json` (the host's own, which every container mounts) on `PostToolUse` AND `PostToolUseFailure` (a missing command exits non-zero): `command not found` / `not found` / a missing `env` target, `No module named`, and an empty `which`, `command -v`, `type`, `hash`, `whereis`, `dpkg -s/-l`, `apt list --installed`, `apt-cache policy`, `pip show`, `pip list \| grep`, `test -x` / `[ -x ]` / `ls` on a program path add a note naming the program; silent outside a container (`/run/.containerenv`, `/.dockerenv`, `$container`, a container cgroup) and on a found program; every time. Its self-test `~/.claude/hooks/test-missing-program-hook.sh` (both payloads, every form, the host) runs in `make hooks-test` when present |
