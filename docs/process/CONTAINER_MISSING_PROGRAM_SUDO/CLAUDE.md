In a container, a command that finds a program missing gets a note that the session has passwordless sudo to install it

- `sudo_reminder`: every time a Bash command reports a program or a Python module missing, or a check for one finds none, a note names
  it and says to install it (`sudo apt-get install -y <package>`, `pip install <package>`), never to work around it. It refuses
  nothing, so it has no escape.
- `forms_read`: the shell's and `env`'s not-found errors, `No module named`, and an empty `which`, `command -v`, `type`, `hash`,
  `whereis`, `dpkg -s` or `-l`, `apt list --installed`, `apt-cache policy`, `pip show`, `pip list | grep`, and `test -x`, `[ -x ]` or
  `ls` on a program's path.
- `found_silent`: a program found, an unrelated failure, and a missing-program message that is only text being printed or passed
  along get no note.
- `off_path_named`: a program reported missing that is installed in a per-user folder off the shell's PATH gets the reminder too, and
  its note also gives the path where it was found.
- `container_only`: on the host, nothing is said.
- `user_level`: it holds in every project, from `~/.claude`, not from this repository's settings.
- `self_test`: the self-test beside the hook runs in `make hooks-test` where it is present, and its failure fails that run. It has
  no escape: on a failure, mend the hook or its self-test in `~/.claude/hooks`.

Kept by the hook in `~/.claude/hooks`, outside this repository, so cited nowhere here: `forms_read`, `found_silent`, `off_path_named`,
`container_only` and `user_level`.
