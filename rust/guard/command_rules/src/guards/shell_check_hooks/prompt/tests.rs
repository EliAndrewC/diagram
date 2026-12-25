// The heredoc-body rule's readings: the commands it refuses, and what it must pass.

use super::harness_prompt;

// Asserts SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt.
#[test]
fn a_quoted_heredoc_body_holding_a_recipe_substitution_is_refused() {
    // a comment beside the body, a variable in the body, a program's text, and an escaped delimiter
    for cmd in [
        "cat > /dev/null <<'E'\na=$$(git rev-parse --show-toplevel)\nE\necho x  # a comment",
        "cd /t && cat >> r.rs <<'E'\n    r#\"@c=$$(git rev-parse --git-common-dir); rm \"$$c/next\"\"#,\nE\ngrep -n x r.rs",
        "python3 - <<\"PY\"\ns='\\t@\"$$(git rev-parse --show-toplevel)/x\"'\nPY",
        "cat <<-\\EOF > f\n\tb=$$(basename $$h)\n\tEOF",
        // a delimiter that is no plain word
        "cat > f <<'END-PY'\na=$$(true)\nEND-PY",
        "cat > f <<\\EOF.1\na=$$(true)\nEOF.1",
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
        // `$$(` outside any heredoc, and on the opener's own line
        "echo '$$(git rev-parse)' | head -1",
        "cat <<'E' > /dev/null; echo $$(true)\nplain\nE",
        // an unquoted heredoc expands its body: no quoted body to judge
        "cat <<E\n$$(true)\nE",
        // a body that never closes is no heredoc
        "cat <<'E'\n$$(true)",
    ] {
        assert_eq!(harness_prompt(cmd), None, "{cmd}");
    }
}
