## 2026-10-01: a reminder of sudo at each missing program (301 T14)

- **Weighed**: which results the hook hears, how often it speaks, whether it names the package to install, whether it speaks on the
  host, and whether it lives in this repository's settings or the user's (301 D6; the GM's words in 301's request).
- **Taken**: `sudo_reminder` on successes and failures alike, every time; `forms_read` as the spec lists them; `found_silent`;
  `container_only`; `user_level`, all four containers then running found to mount `~/.claude` (301 research R9); `self_test`.
- **Rejected**: hearing successes alone, since a missing command and an empty `which` arrive as failures; once a session at most, which
  narrows what the GM asked; naming the package that likely provides the program, which nobody asked for (the first review round
  of 301's spec, its Review history).
- **Reopens**: a container that does not mount `~/.claude`, or one without sudo.

## 2026-10-13: text that only looks like a missing program

- **Weighed**: whether a not-found message or a check's name that stands only in text earns a note, or is left out at the risk of
  missing a real one. The evidence was four false notes, each dated in the comments of `~/.claude/hooks/missing-program-hook.sh`, the
  one record of them: a heredoc's prose line opening "which" (2026-10-02); a redirect into a missing folder, and an error message
  quoted in a file being printed (2026-10-03); a quoted argument split at its pipes (2026-10-13).
  Those comments say what misled the hook and what it now leaves out; they record no alternative that was weighed.
- **Taken**: `found_silent` covers all four, for the reason `why.md` gives there.
- **Rejected**: a note wherever such a message or name stands, which gave the four false notes.
- **Reopens**: a missing program that goes unreported because its message was taken for text.

## 2026-12-22: a program installed off the PATH

- **Weighed**: whether a program that the shell cannot find, but that sits in a per-user folder, is missing. No feature, task or ruling
  records this change: its source is the header of `~/.claude/hooks/missing-program-hook.sh`, dated that day.
- **Taken**: `off_path_named`. The same day commit 7b2fb13162 linked `cargo` and `rustc` into `/usr/local/bin`, which mends those two
  programs in this project's container; the rule covers the others.
- **Rejected**: the plain reminder for such a program, since following it installs a second version.
- **Reopens**: a ruling that the reminder is owed for these programs too.

## 2026-12-24: the rules kept where the hook falls short (519 T90)

- **Weighed**: whether the card states what the hook does or what was decided, where a check's answer is redirected, a missing file
  has no slash in its name, or a program reported missing is installed off the PATH.
- **Taken**: the decision, in `sudo_reminder` and `found_silent`; in `off_path_named` too, the reminder is kept, with the
  path beside it. The hook's four faults are filed as 522 T29, the one off the PATH in the note under its box.
- **Rejected**: writing the faults in as limits, since no ruling narrowed any of the three rules.
- **Reopens**: 522 T29 finding that a hidden answer cannot be told from an empty one.
- **Measurements**:
  - `measurements/results/2026-12-24T06-05-00Z`: 244 notes in this project's transcripts from 2026-12-17 to 2026-12-23, 46 of them
    naming a redirect, a text file, a number or a glob; the self-test passed whole.

## 2026-12-26: a check that hides its answer is answered by looking (S1321)

- **Weighed**: a further attempt after 301 T14 and the mends of 2026-10-02 to 2026-10-13, not enough because each was a plain bug mended
  for the one text that misled the hook, which took a check's silence for an answer. How to tell a hidden answer from an empty one, left
  open on 2026-12-24 (519 T90): leave every hidden check alone, go by whether the command failed, or have the hook look for the program.
- **Taken**: looking, for `sudo_reminder` and `found_silent` alike, since the hook runs where the command ran; a redirect, a comment
  and a missing file with no slash in its name are never taken for a program; `off_path_named` gives the reminder beside the path.
- **Rejected**: leaving hidden checks alone, which loses the missing ones; the command's failure, which `|| true` and `&& echo` both
  hide, kept only where the command sets its own `PATH` or calls a `pip` by its path.
- **Reopens**: a program noted as missing that the command's own shell could run, the hook's PATH being the session's and not that shell's.
- **Measurements**:
  - `measurements/results/2026-12-26T22-10-00Z`: over 48,723 calls of 2026-12-17 to 2026-12-23, 24 of the 101 notes given named a
    redirect, a file, a glob or a number; the mended hook names none.

## 2026-12-26: a name an install takes is put back (S1531)

- **Weighed**: a first attempt. `gawk`, installed for a measurement on 2026-12-25, became `awk` for every tree, and `develop`'s check was
  red until r720. A guard that compares the names around a session's own install command, `dpkg` comparing them around each of its
  runs, or each script asking for its tool by one name.
- **Taken**: `names_kept`, by `dpkg`'s own two settings, which `scripts/container/setup-dev-env.sh` writes.
- **Rejected**: the guard, which sees neither an install inside a script nor the end of one in the background, and costs time on every
  call; one name in each script, which mends the scripts one at a time and leaves the name moved.
- **Reopens**: a name found moved by an install, or an install that fails in `keep-commands.sh`.
