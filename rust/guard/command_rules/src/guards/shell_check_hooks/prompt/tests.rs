// The `$$(` rule's readings: the commands it refuses, and what it must pass.

use super::harness_prompt;

// Would catch the rule reading one place alone, as it read a quoted heredoc's body alone until S2007.
// Asserts SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt.
#[test]
fn a_recipe_substitution_is_refused_wherever_it_stands() {
    for cmd in [
        // a quoted heredoc's body: a comment beside it, a program's text, an escaped delimiter, one that is no plain word
        "cat > /dev/null <<'E'\na=$$(git rev-parse --show-toplevel)\nE\necho x  # a comment",
        "python3 - <<\"PY\"\ns='\\t@\"$$(git rev-parse --show-toplevel)/x\"'\nPY",
        "cat <<-\\EOF > f\n\tb=$$(basename $$h)\n\tEOF",
        "cat > f <<'END-PY'\na=$$(true)\nEND-PY",
        // an unquoted one's
        "S=/tmp; cat <<E\n$S $$(true)\nE",
        // single quotes: the trial agent's search, and a task's title
        "cd /t; grep -rnF '$$(' docs/process CLAUDE.md 2>/dev/null | grep -v 'claims-' | cut -c1-300",
        "make task-add TITLE='a command that holds `$$(` in single quotes' 2>&1 | tail -c 900",
        // double quotes, a literal dollar before a real substitution, and a comment
        "S=/tmp; echo \"a $$(x)\" $S",
        "S=/tmp; echo \"a \\$$(echo b)\" $S",
        "S=/tmp; echo $S  # writes $$(x)",
    ] {
        let said = harness_prompt(cmd).unwrap_or_default();
        assert!(said.contains("Write tool"), "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt.
#[test]
fn what_runs_without_a_prompt_passes() {
    for cmd in [
        // `$(` and a bare `$$` in a body, each with a comment beside it: Claude Code runs both
        "cat > /dev/null <<'E'\na=$(git rev-parse --show-toplevel)\nE\necho x  # a comment",
        "cat > /dev/null <<'E'\na=$$x\nE\necho x  # a comment",
        // the ways out the message names, each run beside an assignment, a `cut` and a comment
        "S=/tmp; grep -c '\\$\\$(' Makefile | cut -c1-30; echo $S  # a comment",
        "S=/tmp; grep -cE '\\$\\$\\(' Makefile | cut -c1-30; echo $S  # a comment",
        "S=/tmp; echo \"a \\$\\$(x) b\" $S | cut -c1-30  # a comment",
        "S=/tmp; echo '$$''(x)' $S | cut -c1-30  # a comment",
        // apart, they are no substitution
        "echo '$$ (x)' 'a$$' '(b)'; S=/tmp; echo $S  # a comment",
    ] {
        assert_eq!(harness_prompt(cmd), None, "{cmd}");
    }
}
