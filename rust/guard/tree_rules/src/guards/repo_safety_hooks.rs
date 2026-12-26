// PROCESS: HISTORY_NEVER_REWRITTEN.no_escape
// PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused
// `repo-safety-hooks`: THE GIT OPERATIONS THIS PROJECT SAYS MUST NEVER HAPPEN. A force push, which loses somebody else's work; a history
// rewrite, which throws a paid verification away, its record being keyed by the commit tested; a git write against `/host-l7r-repo`, the
// GM's own repository (file edits there are deliberately not blocked). The first two have no escape: "never" stops meaning never the
// moment one exists. The mount guard takes `HOST_GIT_OK` with a reason, because a read-only operation misdetected as a write should not
// strand a session. Heredoc bodies and quoted strings are payload, never commands, but for those a shell runs. The first two rules read each
// git call's words (`rewrites.rs`), the mount's the repository each lands in (`host.rs`).

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;

mod host;
mod rewrites;

// PROCESS: HOST_REPO_NO_GIT_WRITES.edits_pass
// The guard: Bash alone, so an edit of a file is never asked about.
pub const GUARD: Guard = Guard {
    name: "repo-safety-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// What a command breaks.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Broken {
    // A force push or a rewrite, by its key in the firing log.
    History(&'static str),
    HostWrite(host::Hit),
}

impl Broken {
    // The firing log's detail key.
    fn key(&self) -> &'static str {
        match self {
            Self::History(rule) => rule,
            Self::HostWrite(_) => "host-git-write",
        }
    }
}

// The rule the command breaks, the shell standing in `cwd`, or None; the mount rule only where the escape has not spoken.
pub(crate) fn verdict(cmd: &str, cwd: Option<&str>, escaped: bool) -> Option<Broken> {
    if !cmd.contains("git") {
        return None;
    }
    if let Some(rule) = rewrites::broken(cmd) {
        return Some(Broken::History(rule));
    }
    if escaped {
        return None;
    }
    host::write(cmd, cwd, &l7r_text::env::var("HOME"), host::HOST).map(Broken::HostWrite)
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

// The refusal of a git write in the GM's repository. `/host-l7r-repo/diagram` is `/diagram` by another name, and its git goes by the
// path the guards on this repository know.
fn host_write(hit: &host::Hit) -> String {
    let (sub, place) = (&hit.sub, &hit.place);
    let what = if place.starts_with("/host-l7r-repo/diagram") {
        "that is /diagram under the GM's mount. Run it by its /diagram path."
    } else {
        "the GM does all git there; reading (log, diff, show, status) passes.
A change to gm-assistant: hand the wording over on an issue:
  python3 ~/.claude/hooks/issue_watch.py open EliAndrewC/gm-assistant \"<title>\" < body.md"
    };
    let remote = if sub == "push" {
        "A push naming no remote is judged against every remote: name yours.\n"
    } else {
        ""
    };
    format!(
        "BLOCKED (repo-safety): `git {sub}` writes in {place}: {what}
{remote}Misread, and it writes nothing there? HOST_GIT_OK=\"<what was misread: 2+ words, 8+ characters>\" before the command."
    )
}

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
    let cwd = Some(field(&event.input, "cwd")).filter(|c| !c.is_empty());
    let Some(broken) = verdict(cmd, cwd, escaped) else {
        return Vec::new();
    };
    log::fire(
        "repo-safety",
        "blocked",
        &shown,
        broken.key(),
        &event.input,
        session,
    );
    let text = match broken {
        Broken::History("force-push") => FORCE_PUSH.to_owned(),
        Broken::History(_) => HISTORY.to_owned(),
        Broken::HostWrite(hit) => host_write(&hit),
    };
    vec![Answer::Refuse(text)]
}

#[cfg(test)]
mod tests;
