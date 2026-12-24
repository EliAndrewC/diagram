// PROCESS: HISTORY_NEVER_REWRITTEN.no_escape
// PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused
// `repo-safety-hooks`: THE GIT OPERATIONS THIS PROJECT SAYS MUST NEVER HAPPEN. A force push, which loses somebody else's work; a history
// rewrite, which throws a paid verification away, its record being keyed by the commit tested; a git write against `/host-l7r-repo`, the
// GM's own repository (file edits there are deliberately not blocked). The first two have no escape: "never" stops meaning never the
// moment one exists. The mount guard takes `HOST_GIT_OK` with a reason, because a read-only operation misdetected as a write should not
// strand a session. Heredoc bodies and quoted strings are payload, never commands.

use std::sync::LazyLock;

use fancy_regex::Regex;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::shape::strip_heredocs;
use l7r_base::spelled::{before, names, WRAPPER_WORDS};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};

// PROCESS: HOST_REPO_NO_GIT_WRITES.edits_pass
// The guard: Bash alone, so an edit of a file is never asked about.
pub const GUARD: Guard = Guard {
    name: "repo-safety-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// Where a command starts, and what may stand before its word. The prefix takes in the quoted placeholder too, or `FOO="bar" git push
// --force`, whose quoted value is blanked, would stand at no command position and pass.
const POS: &str = r"(?:^|[\n;|]|&&|\|\|)\s*";
const PREFIX: &str = r"QUOTED\s+|[A-Za-z_][A-Za-z0-9_]*=\S*\s+";
const HOST: &str = "/host-l7r-repo";
const WRITES: &str = r"\b(?:commit|push|add|rm|mv|reset|revert|checkout|switch|restore|merge|rebase|cherry-pick|clean|stash|tag|am|apply)\b";

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn at_pos(tail: &str) -> Regex {
    // PROCESS: HISTORY_NEVER_REWRITTEN.git_however_spelled
    // PROCESS: HOST_REPO_NO_GIT_WRITES.git_read_alike
    // git by its name however spelled, behind any wrapper: `/usr/bin/git rebase`, `\git push -f` and `command git commit --amend`
    // are git commands too
    re(&format!(
        "{POS}(?:{WRAPPER_WORDS}|{PREFIX})*{}{tail}",
        before("git")
    ))
}

static QUOTED: LazyLock<Regex> = LazyLock::new(|| re(r#"'[^']*'|"[^"]*""#));
// PROCESS: HISTORY_NEVER_REWRITTEN.force_push_refused
// PROCESS: UNLANDED_WORK_BACKED_UP.guards_pass_it
static FORCE: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        at_pos(r"git\b[^\n;|&]*\bpush\b[^\n;|&]*(?:--force(?:-with-lease)?|(?<![\w-])-f(?![\w-]))"),
        at_pos(r"git\b[^\n;|&]*(?:--force(?:-with-lease)?)[^\n;|&]*\bpush\b"),
    ]
});
// PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
static REWRITE: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        // PROCESS: HISTORY_NEVER_REWRITTEN.rebase_abort_passes
        // a rebase is refused, but not its `--abort`, which rewrites nothing: it is the one way out of a rebase started outside this
        // guard, and the command the landing's refusal of an unfinished rebase prints
        at_pos(r"git\b(?:\s+-C\s+\S+|\s+-\S+)*\s+rebase\b(?!\s+--abort\s*(?:$|[;&|\n]))"),
        at_pos(r"git\b[^\n;|&]*\bpull\b[^\n;|&]*(?<![\w-])--rebase\b"),
        at_pos(r"git\b[^\n;|&]*\bmerge\b[^\n;|&]*--squash"),
        at_pos(r"git\b[^\n;|&]*\bcommit\b[^\n;|&]*--amend"),
    ]
});
// PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused
// PROCESS: HOST_REPO_NO_GIT_WRITES.read_only_passes
static MOUNT: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        at_pos(&format!(r"git\b[^\n;|&]*-C\s+{HOST}\S*[^\n;|&]*{WRITES}")),
        re(&format!(r"cd\s+{HOST}\S*[^\n]*?\bgit\b[^\n;|&]*{WRITES}")),
    ]
});

// PROCESS: HISTORY_NEVER_REWRITTEN.mention_passes
// PROCESS: HOST_REPO_NO_GIT_WRITES.git_read_alike
// The command with its payload blanked: heredoc bodies, then quoted strings - but a quoted git (`"git" push -f`), which is the command
// word wherever the bare one would be.
fn sanitized(cmd: &str) -> String {
    let body = strip_heredocs(cmd);
    let (mut out, mut from) = (String::new(), 0);
    for m in QUOTED.find_iter(&body).map_while(Result::ok) {
        out.push_str(&body[from..m.start()]);
        let git = !m.as_str().contains(char::is_whitespace) && names(m.as_str(), "git");
        out.push_str(if git {
            m.as_str().trim_matches(['"', '\''])
        } else {
            " QUOTED "
        });
        from = m.end();
    }
    out + &body[from..]
}

fn any(patterns: &[Regex], text: &str) -> bool {
    patterns.iter().any(|r| r.is_match(text).unwrap_or(false))
}

// The rule the command breaks, or None; the mount rule only where the escape has not spoken.
pub(crate) fn verdict(cmd: &str, escaped: bool) -> Option<&'static str> {
    // each rule names a word the command must hold; without one its patterns are not compiled, since compiling
    // them costs milliseconds on every Bash call
    let force = cmd.contains("push") && (cmd.contains("force") || cmd.contains("-f"));
    let rewrite = ["rebase", "--squash", "--amend"]
        .iter()
        .any(|w| cmd.contains(w));
    let mount = cmd.contains(HOST);
    if !cmd.contains("git") || !(force || rewrite || mount) {
        return None;
    }
    let c = sanitized(cmd);
    if any(&*FORCE, &c) {
        return Some("force-push");
    }
    if any(&*REWRITE, &c) {
        return Some("history-rewrite");
    }
    (!escaped && any(&*MOUNT, &c)).then_some("host-git-write")
}

const FORCE_PUSH: &str = "BLOCKED: git push --force.

CLAUDE.md calls this \"the one thing that overwrites other sessions' work\", and that is literal. The
GM runs several sessions at once, each in its own worktree, all pushing to one main. A force push does
not lose YOUR work - it loses SOMEBODY ELSE'S, silently, and the person who discovers it is not the
person who did it.

There is no legitimate force push in this workflow. What you want instead:

  scripts/sync-with-main.sh done     locked pull-then-push, then render-sync
  git pull origin main               if the push was rejected, MERGE and push again

If a push is being refused and merging looks wrong, that is worth raising with the GM rather than
overwriting. There is deliberately no escape hatch here: \"never\" stops meaning never the moment one
exists.

(rust/guard/tree_rules/src/guards/repo_safety_hooks.rs; CLAUDE.md \"Worktrees\")";

const HISTORY: &str =
    "BLOCKED: a history rewrite (rebase, pull --rebase, merge --squash, or commit --amend).

Never rewrite history: verification records are keyed by the commits that were tested.

What to do instead:
  - to bring main in:   scripts/sync-with-main.sh sync-in   (a merge, never a rebase)
  - to fix a commit:    make another commit that fixes it
  - to combine work:    a merge commit (git merge --no-edit <ref>)

No escape hatch.";

const HOST_WRITE: &str = "BLOCKED: a git write against /host-l7r-repo.

That is the GM's own repo, bind-mounted from their laptop. CLAUDE.md: \"From inside the container,
never run `git commit` or `git push` against the mount.\" They do their own git there - a commit made
from here appears on their machine as work they did not do.

What IS allowed, and is not blocked:

  - EDITING files there. The Note Intake Workflow exists to append to setting/l7r.md.
  - READ-ONLY git: `git -C /host-l7r-repo log`, `diff`, `show`, `status`.

If a read-only command was misread as a write, put HOST_GIT_OK in it with a note - and say what it
false-positived on, because that is a bug in this hook.

(rust/guard/tree_rules/src/guards/repo_safety_hooks.rs; CLAUDE.md \"Worktrees\")";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let shown: String = cmd.chars().take(200).collect();
    // PROCESS: HOST_REPO_NO_GIT_WRITES.misread_escape
    let escaped = match escape_or_refuse(cmd, "HOST_GIT_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "repo-safety",
                "escaped",
                &why,
                "host-git-ok",
                &event.input,
                session,
            );
            true
        }
        Escape::Refused(text) => {
            log::fire(
                "repo-safety",
                "blocked",
                &shown,
                "HOST_GIT_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => false,
    };
    let Some(rule) = verdict(cmd, escaped) else {
        return Vec::new();
    };
    log::fire(
        "repo-safety",
        "blocked",
        &shown,
        rule,
        &event.input,
        session,
    );
    let text = match rule {
        "force-push" => FORCE_PUSH,
        "history-rewrite" => HISTORY,
        _ => HOST_WRITE,
    };
    vec![Answer::Refuse(text.to_owned())]
}

#[cfg(test)]
mod tests;
