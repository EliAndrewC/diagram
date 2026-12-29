// The decision a conversion replaced, and its old history, in its process-format bundle: `decision.md` as it stood at the conversion's base commit, found
// in git, for the standards' rule `old_rules_kept`. Without the old text no reader of the bundle could see that a conversion had
// narrowed or lost a rule, since the new files read well on their own. So the bundle always says which it is: the old text, or that no
// commit holds one. Where git cannot tell, the bundle is refused, since silence read as "nothing was replaced".

use std::path::Path;
use std::process::Command;

use super::place;

// What git prints for `args` under `root`, None where it fails.
pub(super) fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&done.stdout).into_owned())
}

// The commit holding the decision the ident `name` was converted from, and its text: HEAD where the conversion stands uncommitted,
// else the parent of the last commit that took `decision.md` out. None for an ident first written in the new layout.
//
// # Errors
//
// Where the history cannot be read, or a commit took the file out and the text before it cannot be read.
fn old(root: &Path, name: &str) -> Result<Option<(String, String)>, String> {
    let path = format!("{}decision.md", place(name));
    let at = |rev: &str| -> Option<(String, String)> {
        let sha = git(root, &["rev-parse", "--short=10", "--verify", "-q", rev])?;
        let text = git(root, &["show", &format!("{rev}:{path}")])?;
        Some((sha.trim().to_owned(), text))
    };
    if let Some(found) = at("HEAD") {
        return Ok(Some(found));
    }
    let args = ["log", "-1", "--diff-filter=D", "--format=%H", "--", &path];
    let unread = |why: &str| {
        format!("the decision {name} replaced cannot be read ({why}), and `old_rules_kept` is judged against it - run `git -C {} log --diff-filter=D -- {path}`, mend what it names and bundle again", root.display())
    };
    let Some(gone) = git(root, &args) else {
        // git log fails in a repository with no commit yet too, where nothing can have been replaced
        let commits = git(root, &["rev-list", "-n", "1", "--all"]);
        return if commits.is_some_and(|c| c.trim().is_empty()) {
            Ok(None)
        } else {
            Err(unread("git log failed"))
        };
    };
    let gone = gone.trim();
    if gone.is_empty() {
        return Ok(None);
    }
    at(&format!("{gone}^")).map(Some).ok_or_else(|| {
        unread(&format!(
            "{gone} took it out, and git has no text before it"
        ))
    })
}

// The bundle's section on the decision `name` was converted from, a later run's where `later`; where there is none, one saying so.
//
// # Errors
//
// [`old`]'s.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept
pub(super) fn section(root: &Path, name: &str, later: bool) -> Result<String, String> {
    let Some((commit, text)) = old(root, name)? else {
        return Ok(format!(
            "\n## No old decision: no commit took out {}decision.md, so this directory replaced none and `old_rules_kept` holds\n",
            place(name)
        ));
    };
    let which = if later {
        "On this later run, rule each old rule the diff touches or the previous verdict rules BROKEN under `old_rules_kept`; the rest are context."
    } else {
        "Rule EVERY old rule in it."
    };
    Ok(format!(
        "\n## The old decision this directory replaced ({}decision.md at {commit}), for `old_rules_kept`\n\n{which} An old rule is each thing it says is refused, let through, reset, counted, escaped or limited, with its condition and its figure: KEPT, CHANGED or LOST in the ident's files below. CHANGED or LOST is `old_rules_kept: BROKEN` unless a history.md entry records the ruling that changed the rule; a task that changed the code is none, unless the entry gives the ruling it carried out, nor is an entry that describes the code or files its fault. Reply under `old_rules_kept` with one line for each old rule ruled, `old rule: \"<its words>\" - KEPT | CHANGED | LOST`, so none is passed over; then, for EACH broken one, a whole block of its own opening `old_rules_kept: BROKEN`, a finding each: the close-out reads one finding a BROKEN line.\n\n{}",
        place(name),
        super::review::fenced(&text)
    ))
}

// The bundle's section on the history the ident `name` held in the old layout, its parts too, at the commit [`old`] finds, for
// `reasons_sourced`: a reason an entry carried over may stand there alone. "" for an ident that replaced no decision.
//
// # Errors
//
// [`old`]'s.
pub(super) fn history(root: &Path, name: &str) -> Result<String, String> {
    let Some((commit, _)) = old(root, name)? else {
        return Ok(String::new());
    };
    let at = place(name);
    let listed = git(root, &["ls-tree", "-r", "--name-only", &commit, "--", &at]);
    let mut md = format!("\n### The old history.md of {name}, at {commit}\n\n");
    let mut held = false;
    for file in listed.unwrap_or_default().lines() {
        let rel = file.strip_prefix(&at).unwrap_or(file);
        if !super::history::holds(Path::new(rel)) {
            continue;
        }
        let text = git(root, &["show", &format!("{commit}:{file}")]).unwrap_or_default();
        md.push_str(&format!(
            "- {file}:\n\n{}",
            super::review::fenced(text.trim_end())
        ));
        held = true;
    }
    if !held {
        md.push_str("- none stood there\n");
    }
    Ok(md)
}
