// A NEW AGENT TYPE NEEDS A SESSION RESTART (483 T21): Claude Code reads `.claude/agents/` once, at a session's start, so a type a
// hand-in adds cannot be dispatched by type in the coordinating session that is running. WHY: 483 T14's `process-format`
// (a2da7004e0) went out on its first run as general-purpose reading its definition (2026-12-12), and 483 T18's three history-quiz
// types meet the same case. A notice only, never a mechanism (the session's brief, 2026-12-12): said by the hand-in, where the
// builder carries it to the session in its report's FOR THE SESSION line.

// Where the project's agent definitions stand.
const DIR: &str = ".claude/agents/";

// The git words asking which paths under [`DIR`] the commit `sha` adds.
pub(super) fn ask(sha: &str) -> [&str; 8] {
    [
        "diff-tree",
        "--no-commit-id",
        "--name-only",
        "--diff-filter=A",
        "-r",
        sha,
        "--",
        DIR,
    ]
}

// The agent types among the paths a commit adds (`paths`, [`ask`]'s answer) - each `.claude/agents/<name>.md` - sorted.
fn added(paths: &str) -> Vec<String> {
    let mut names: Vec<String> = paths
        .lines()
        .filter_map(|p| p.strip_prefix(DIR)?.strip_suffix(".md"))
        .filter(|n| !n.contains('/'))
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

// The notice for the agent types among a commit's added `paths`, "" where it adds none.
pub(super) fn notice(paths: &str) -> String {
    let names = added(paths);
    if names.is_empty() {
        return String::new();
    }
    format!("builder-done: NEW AGENT TYPE(S) {} - the running session loaded its agent types at its start and cannot dispatch these by type until it restarts; until then dispatch each as general-purpose, its prompt opening \"Read {DIR}<name>.md and act as that agent.\" - name this in your report's FOR THE SESSION line (483 T21)\n", names.join(", "))
}
