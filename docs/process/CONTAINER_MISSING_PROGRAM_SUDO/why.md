Sessions have sudo in their containers so that they can install what they need. The hook says so at the moment a program is found
missing, in that command's own result, so that the program is installed rather than worked around.

- `sudo_reminder`: it comes every time, because it was asked for every time. It is a note and not a refusal: the command has already run.
  It hears both a success and a failure, since a missing command exits 127 and an empty `which` exits 1, which the harness reports as
  failures, while an empty `whereis` succeeds. It names the missing program, not the package that holds it. Only Bash calls are read; no
  source says why other tools are not. Where a check's output says neither yes nor no (its answer redirected, piped on or thrown away),
  the hook looks for the program itself, since it runs where the command ran: a `dpkg -s x 2>/dev/null` that finds none is noted too.
  Where it cannot know what the command's shell saw (the command sets a `PATH`, or calls a `pip` by its path), it goes by whether the
  command failed.
- `forms_read`: the request was for all the ways a session checks that something exists, and this is the list its spec drew up. No
  source says why it ends there. `<program> --version` and `python -c "import x"` are read through the error they print. For
  `test`, `[` and `ls`, a program's path is one under `/bin`, `/sbin`, `/usr/bin`, `/usr/sbin`, `/usr/local/bin`, `/opt` or
  `~/.local/bin`: elsewhere they ask about files.
- `found_silent`: words that only look like a check or an error misled the hook, so it leaves out quoted arguments, heredoc bodies, and
  the output of a command that only prints files (`cat`, `sed`, `git diff` and the like), and the words "No module named" inside a printed
  line. `No such file or directory` for a path outside the program folders is left out too, with a slash in it or none: the shell says
  that of a file it was to read or write (`wc -c <t.txt`), and of a program only when it was called by its path. A redirect or a comment
  after a check is no name it asked for. A check that hides its answer is no sign of a missing program, so the hook looks for it:
  `command -v git >/dev/null` gets no note where `git` is there.
- `off_path_named`: an agent told that `cargo` and `rustc` were missing installed other versions from apt over the ones rustup had put in
  `~/.cargo/bin`. The folders looked in are `~/.cargo/bin`, `~/.local/bin`, `~/bin`, `~/go/bin`, `/usr/local/go/bin`, `~/.npm-global/bin`,
  `~/.bun/bin` and `~/.deno/bin`; no source says why these. Only a program named without a path, and executable there, counts. Instead of
  installing, call it by the path given or put its folder on the PATH: the note says so, and says that the sudo is for a program not
  installed at all.
- `container_only`: every container has sudo and the host is not assumed to. A container is known by `/run/.containerenv` (podman),
  `/.dockerenv` (docker), the `container` environment variable or a container's name in `/proc/1/cgroup`.
- `names_kept`: one container serves every tree, so a name one builder's package takes is changed for all of them, and the red it causes
  shows in work that installed nothing. `dpkg` itself runs the check, before and after each of its runs, so an install by a script or in
  the background is covered with one typed by hand. A program that is no longer registered cannot be put back, so its name is left.
- `user_level`: the reminder was wanted in every project and container, and each container mounts the host's `~/.claude`, so one hook
  there reaches them all. It stops at a container started without that mount (gm-assistant's `launch-container.sh --no-claude`), and
  at one with no `python3`, where the hook says nothing rather than fail.
- `self_test`: the hook lies outside the repository, so no suite of the repository's own covers it; a checkout whose home lacks the
  self-test skips it.
