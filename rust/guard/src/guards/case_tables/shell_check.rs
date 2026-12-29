// `shell_check_hooks`'s cases.
//
// Two directions for every guard: each table carries the cases it must fire on and the cases it must stay quiet on, and the quiet half is
// deliberately the longer one. Every false positive this project has paid for is in these tables as a regression case. **A mention is
// not an invocation.**

use super::{cmd, Case};

pub(super) fn cases() -> Vec<Case> {
    vec![
        // (1) IT DOES NOT PARSE - and the parse uses the options the TOOL's shell can enable
        ("an unfinished construct", cmd("if true; then"), "blocked"),
        ("an unbalanced quote", cmd("echo \"one; echo two"), "blocked"),
        ("extglob enabled on one line and used on the next", cmd("shopt -s extglob\nls !(x)"), "ok"),
        ("an ordinary fold", cmd("cd /diagram && git log --oneline -3 | cat"), "ok"),
        // (2) A BACKTICK THAT WOULD RUN - valid syntax, so the parse cannot see it
        ("a code span in double quotes", cmd("echo \"use `make quick` first\""), "blocked"),
        ("a code span in an UNQUOTED heredoc", cmd("cat > a.md <<EOF\nsee `make done`\nEOF"), "blocked"),
        ("an apostrophe must not hide a later span", cmd("cat > a.md <<EOF\nit's `make done`\nEOF"), "blocked"),
        ("the same text in single quotes", cmd("echo 'use `make quick` first'"), "ok"),
        ("...and in a QUOTED heredoc", cmd("cat > a.md <<'EOF'\nsee `make done`\nEOF"), "ok"),
        ("a deliberate substitution, written the project's way", cmd("echo \"today is $(date)\""), "ok"),
        ("an escaped backtick opens nothing", cmd("echo \"a literal \\` here\""), "ok"),
        ("a backtick after an unquoted # is a comment", cmd("ls -la  # see `make quick`"), "ok"),
        // a $'...' ANSI-C string runs no backtick, as a single-quoted one runs none
        ("a code span in an ANSI-C string", cmd("printf $'see `make quick`\\n'"), "ok"),
        ("...its escaped quote closes nothing", cmd("echo $'it\\'s `make done`'"), "ok"),
        // (3) `-m` FOR A MESSAGE THAT NEEDS A HEREDOC
        ("a nested double quote", cmd("git commit -m \"233: the pond's own \"center\" fixed\""), "blocked"),
        // ...rewritten where the message is unambiguous
        ("two -m flags", cmd("git commit -m \"subject\" -m \"body\""), "rewritten:git commit -F - <<'EOF'\nsubject\n\nbody\nEOF"),
        ("a newline inside -m", cmd("git commit -m \"subject\n\nbody\""), "rewritten:git commit -F - <<'EOF'\nsubject\n\nbody\nEOF"),
        ("a multi-line -am in a chain", cmd("git add -A && git commit -q -am 'subject\n\nbody' && git log -1"), "rewritten:git add -A && git commit -q -a -F - <<'EOF' && git log -1\nsubject\n\nbody\nEOF"),
        ("...but not one the shell would expand", cmd("git commit -m \"costs $5\n\nnow\""), "blocked"),
        ("...nor one beside another heredoc", cmd("git commit -m 'a\nb' && cat > f <<'X'\nx\nX"), "blocked"),
        ("a plain one-line -m", cmd("git commit -m \"236: the walker fix\""), "ok"),
        ("a plain -am", cmd("git commit -am 'a plain message'"), "ok"),
        ("the heredoc form this names", cmd("git commit -F - <<'EOF'\n236: x\n\nbody\nEOF"), "ok"),
        ("another git verb is not judged", cmd("git log --grep \"a \"b\" c\" --oneline -- src"), "ok"),
        // (4) A CO-AUTHOR ADDRESS THAT IS NOT OURS - every route a trailer arrives by
        ("the placeholder that reached main", cmd("git commit -F - <<'EOF'\nx\n\nCo-Authored-By: Claude <duplicate@anthropic.com>\nEOF"), "blocked"),
        ("a lower-case key is the same key", cmd("git commit -F - <<'EOF'\nx\n\nco-authored-by: Someone <other@example.com>\nEOF"), "blocked"),
        ("...and by --trailer", cmd("git commit -m 'x' --trailer 'Co-authored-by: Someone <other@example.com>'"), "blocked"),
        ("the expected address", cmd("git commit -F - <<'EOF'\nx\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\nEOF"), "ok"),
        ("another trailer beside it", cmd("git commit -F - <<'EOF'\nx\n\nClaude-Session: https://claude.ai/code/session_x\nEOF"), "ok"),
        // (5) A MERGE, CHERRY-PICK OR REVERT PIPED INTO A CUTTER, which can cut its CONFLICT lines
        ("a cherry-pick cut by tail", cmd("git -C . cherry-pick a b 2>&1 | tail -2"), "blocked"),
        ("a merge cut by grep", cmd("git merge staging 2>&1 | grep -v Auto"), "blocked"),
        ("a subshell's merge cut by tail", cmd("(cd /t && git merge staging 2>&1) | tail -3"), "blocked"),
        ("...with the check after it", cmd("git merge staging 2>&1 | tail -3; git diff --name-only --diff-filter=U"), "ok"),
        ("an abort beside a cut status", cmd("git cherry-pick --abort; git status --short | head -2"), "ok"),
        ("a fast-forward only", cmd("git merge --ff-only staging 2>&1 | tail -3"), "ok"),
        // (6) A COMMAND HOLDING `$$(`: Claude Code stops it for a permission prompt, denied where nobody answers
        ("a recipe substitution in a quoted heredoc body", cmd("cat > /dev/null <<'E'\na=$$(git rev-parse --show-toplevel)\nE\necho x  # a comment"), "blocked"),
        ("...but `$(` there runs unprompted", cmd("cat > /dev/null <<'E'\na=$(git rev-parse --show-toplevel)\nE\necho x  # a comment"), "ok"),
        ("a search for it in single quotes", cmd("cd /t; grep -rnF '$$(' docs 2>/dev/null | cut -c1-300"), "blocked"),
        ("...split as the message says", cmd("cd /t; grep -rnF '$$''(' docs 2>/dev/null | cut -c1-300"), "ok"),
        ("...and escaped as it says", cmd("cd /t; grep -rn '\\$\\$(' docs 2>/dev/null | cut -c1-300"), "ok"),
        ("the braced form of it", cmd("cd /t; S=x; grep -rnF '$${' docs/$S"), "blocked"),
        ("a brace in a default", cmd("n=; echo \"${n:-{}}\""), "blocked"),
        ("a dollar that ends a continued line", cmd("echo \"see $\\\nx\""), "blocked"),
        // ...nor an `rm` whose target could be a whole folder, stopped by the same prompt
        // Asserts SHELL_COMMAND_CHECKED_FIRST.rm_prompt.
        ("an rm of all under a variable", cmd("O=$(mktemp -d); rm -f $O/*"), "blocked"),
        ("...with the variable guarded", cmd("O=$(mktemp -d); rm -f ${O:?}/*"), "ok"),
        ("an rm of the folder a cd reached", cmd("cd /t/x && rm -rf *"), "blocked"),
        // (7) A `sed -i` SCRIPT OPENING ON A VARIABLE: an empty one leaves no address, so the edit runs on every line
        ("an address that may be empty", cmd("n=$(grep -n x f | cut -d: -f1); sed -i \"${n}s/$/ y/\" f"), "blocked"),
        ("...but `${n:?}` stops on an empty one", cmd("n=$(grep -n x f | cut -d: -f1); sed -i \"${n:?}s/$/ y/\" f"), "ok"),
        // (8) A SEARCH OF THE WHOLE CONTAINER, which pushes the sessions' programs out of memory
        // Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
        ("a find from the root", cmd("cd /tmp && timeout 60 find / -name 'l7r_gate_reviews-*' 2>/dev/null"), "blocked"),
        ("...of plain words alone", cmd("find / -name x"), "blocked"),
        ("a recursive grep of the root", cmd("grep -rn pat / | head"), "blocked"),
        ("a pkill by the name find does not run under", cmd("pkill -f \"find / -name\""), "blocked"),
        ("a find of a folder", cmd("find /diagram/rust -name x"), "ok"),
        ("a shallow find", cmd("find / -maxdepth 2 -name x"), "ok"),
        ("a mention in a message", cmd("git commit -m \"no find / walks\""), "ok"),
        ("the escape on it", cmd("find / -name x  # SHELL_CHECK_OK: the file may be anywhere"), "ok"),
        // (9) A SEARCH OF THE WHOLE HISTORY, minutes of reading from disk that every session waits for
        // Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
        ("a word's origin over no path", cmd("git log --oneline -Sword"), "blocked"),
        ("...with a pattern", cmd("git log -G'wo.d' | tail -1"), "blocked"),
        ("a message's words over no path", cmd("git log --grep=word"), "ok"),
        ("a word's origin in a folder", cmd("git log --oneline -Sword -- src"), "ok"),
        ("the command it names", cmd("make word-origin WORD=\"git log -Sword\""), "ok"),
        ("the escape on it too", cmd("git log -Sword  # SHELL_CHECK_OK: every commit is wanted"), "ok"),
        // the escape, and the reason floor on it
        ("the documented escape", cmd("echo \"a `deliberate` span\"  # SHELL_CHECK_OK: quoting a transcript verbatim"), "ok"),
        ("a bare escape token", cmd("echo \"a `span`\"  # SHELL_CHECK_OK"), "blocked"),
    ]
}
