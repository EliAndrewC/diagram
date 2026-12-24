Sessions have sudo in their containers so that they can install what they need. The hook says so at the moment a program is found
missing, in that command's own result, so that the program is installed rather than worked around.

- `sudo_reminder`: it comes every time, because it was asked for every time. It is a note and not a
  refusal: the command has already run. It hears both a success and a failure, since a missing command exits 127 and an empty `which`
  exits 1, which the harness reports as failures, while an empty `whereis` succeeds. It names the missing program, not the package
  that holds it. Only Bash calls are read; no source says why other tools are not. Beside the programs off the
  PATH, below, the hook falls short of the rule in one case, a fault filed for its code: a `dpkg -s`, `type`, `hash` or `ls` whose
  answer is thrown away (`2>/dev/null`) in a command that succeeds gets no note.
- `forms_read`: the request was for all the ways a session checks that something exists, and this is the list its spec drew up. No
  source says why it ends there. `<program> --version` and `python -c "import x"` are read through the error they print. For
  `test`, `[` and `ls`, a program's path is one under `/bin`, `/sbin`, `/usr/bin`, `/usr/sbin`, `/usr/local/bin`, `/opt` or
  `~/.local/bin`: elsewhere they ask about files.
- `found_silent`: words that only look like a check or an error misled the hook, so it leaves out quoted arguments, heredoc bodies,
  and the output of a command that only prints files (`cat`, `sed`, `grep` and the like). `No such file or directory` for a path
  outside the program folders is left out too, being most often a redirect into a missing folder. The hook falls short of the rule
  in two cases, faults filed for its code: a found program whose check hides its answer (`command -v git >/dev/null && echo yes`) is
  called missing, the redirect with it, and so is a missing file named with no slash (`wc -c <t.txt`). Until they are mended, look
  at what the note names before installing it.
- `off_path_named`: an agent told that `cargo` and `rustc` were missing installed other versions from apt over the ones rustup had put
  in `~/.cargo/bin`. The folders looked in are `~/.cargo/bin`, `~/.local/bin`, `~/bin`, `~/go/bin`, `/usr/local/go/bin`,
  `~/.npm-global/bin`, `~/.bun/bin` and `~/.deno/bin`; no source says why these. Only a program named without a path, and
  executable there, counts. Instead of installing, call it by the path given or put its folder on the PATH. The hook
  falls short of the rule, a fault filed for its code: for such a program it leaves the reminder out, and its note gives only the
  path and says to install no second copy.
- `container_only`: every container has sudo and the host is not assumed to. A container is known by `/run/.containerenv` (podman),
  `/.dockerenv` (docker), the `container` environment variable or a container's name in `/proc/1/cgroup`.
- `user_level`: the reminder was wanted in every project and container, and each container mounts the host's `~/.claude`, so one hook
  there reaches them all. It stops at a container started without that mount (gm-assistant's `launch-container.sh --no-claude`), and
  at one with no `python3`, where the hook says nothing rather than fail.
- `self_test`: the hook lies outside the repository, so no suite of the repository's own covers it; a checkout whose home lacks the
  self-test skips it.
