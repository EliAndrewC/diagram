// A RESEARCH QUEUE'S OWN TREE (501 T97; the GM 2026-12-22: "we could have, like, several research tasks running"; "Why would we not have
// research sessions just use, like, their own, uh, work tree"): `l7r-gate page-session --take <brief>...` prints the pages tree a queue
// runs in, one of the numbered set `pages`, `pages2`, `pages3` (`l7r_base::builder_pool::pages_nth`), and `--idle` the trees with no
// queue, which `make file-pages` files.
//
// THE HOLD IS THE QUEUE'S OWN MARK (`l7r_gate_core::page_queue`), no second record: a tree is taken while a live runner's mark names it
// and given back as the mark goes, so a runner killed outright frees its tree. Between the choice and the mark
// `scripts/pages/page-session.sh` holds a lock, so two starts at once never choose one tree.
//
// AS MANY AT ONCE AS THE KNOB `research-trees` SAYS, every pages tree on disk counted, one past a lowered count too. The tree chosen: the
// first idle one whose work `staging` holds, brought to `staging`'s tip (a queue that starts from an old page writes over a newer one);
// else the first of the set not made yet, made there; else the first idle one that still holds work its last filing left, as the one
// pages tree was taken before the set. A resumed session's tree is the one it ran in, since its transcript stands under that tree's name.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{pages_nth, pages_role};
use l7r_base::layout::Layout;
use l7r_gate_core::page_queue;
use l7r_gate_core::Reply;

use crate::reply;

// What a take reads of the machine: the processes, and the account's home, whose `.claude/projects` holds the transcripts.
pub struct World<'a> {
    pub cwd: &'a Path,
    pub proc: &'a Path,
    pub home: &'a Path,
}

// The one branch the queues' work is filed on.
const STAGING: &str = "refs/heads/staging";

// git in `tree`: its output, or its words where it failed.
fn git(tree: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    let out = cmd.arg("-C").arg(tree).args(args).output();
    let out = out.map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        let why = String::from_utf8_lossy(&out.stderr);
        Err(format!("git {}: {}", args.join(" "), why.trim()))
    }
}

// The number of the pages tree `role` names, `pages` the first.
fn number(role: &str) -> usize {
    let digits = role.trim_start_matches(|c: char| !c.is_ascii_digit());
    digits.parse().unwrap_or(1)
}

// The pages trees on disk, in their order: each a checkout where the layout makes its role.
fn made(layout: &Layout) -> Vec<PathBuf> {
    let first = layout.role_tree(&pages_nth(1));
    let beside = first.parent().map(std::fs::read_dir);
    let mut out: Vec<(usize, PathBuf)> = beside
        .into_iter()
        .flatten()
        .flatten()
        .flatten()
        .filter_map(|e| Some((pages_role(&e.path())?, e.path())))
        .filter(|(role, at)| layout.role_tree(role) == *at && at.join(".git").exists())
        .map(|(role, at)| (number(&role), at))
        .collect();
    out.sort();
    out.into_iter().map(|(_, at)| at).collect()
}

// Whether `staging` holds every commit of `tree` and no tracked file of it is changed; true of the commits where there is no `staging`.
fn filed(tree: &Path) -> bool {
    let clean = git(tree, &["status", "--porcelain", "--untracked-files=no"]);
    let held = git(tree, &["rev-parse", "-q", "--verify", STAGING]).is_err()
        || git(tree, &["merge-base", "--is-ancestor", "HEAD", STAGING]).is_ok();
    clean.is_ok_and(|s| s.is_empty()) && held
}

// The sessions `briefs` resume (`resume:<session id>:<brief>`).
fn resumed(briefs: &[String]) -> impl Iterator<Item = &str> {
    briefs
        .iter()
        .filter_map(|b| Some(b.strip_prefix("resume:")?.split_once(':')?.0))
}

// The tree of `trees` whose sessions' transcripts hold `sid`'s.
fn home_of<'t>(trees: &'t [PathBuf], home: &Path, sid: &str) -> Option<&'t PathBuf> {
    trees.iter().find(|t| {
        let name = t.to_string_lossy().replace(['/', '.'], "-");
        let project = home.join(".claude/projects").join(name);
        project.join(format!("{sid}.jsonl")).is_file()
    })
}

// How a running queue is named in a refusal.
fn running(tree: &Path, q: &page_queue::Running) -> String {
    format!(
        "{} (pid {}, its run log {})",
        tree.display(),
        q.pid,
        q.run_log
    )
}

// The tree a queue of `briefs` runs in, and a note to say of it.
fn take(w: &World, briefs: &[String]) -> Result<(PathBuf, String), String> {
    let layout = Layout::of(w.cwd).ok_or("no git tree holds the working directory")?;
    let count = l7r_lane::tiers::research_trees(layout.common());
    let trees = made(&layout);
    let busy = |t: &Path| page_queue::running(t, w.proc);
    for sid in resumed(briefs) {
        if let Some(tree) = home_of(&trees, w.home, sid) {
            return match busy(tree) {
                Some(q) => Err(format!("session {sid} ran in {}, where a queue is running - resume it once that queue has ended (ALL DONE in its run log)", running(tree, &q))),
                None => Ok((tree.clone(), String::new())),
            };
        }
    }
    let queues: Vec<String> = trees
        .iter()
        .filter_map(|t| busy(t).map(|q| running(t, &q)))
        .collect();
    if queues.len() >= count {
        return Err(format!("{count} research queue(s) run at once (make tiers SET=research-trees=<n> REASON=\"<why>\" sets the count) and {} are running: {} - start this one once one has ended (ALL DONE in its run log)", queues.len(), queues.join("; ")));
    }
    let idle: Vec<&PathBuf> = trees.iter().filter(|t| busy(t).is_none()).collect();
    if let Some(tree) = idle.iter().find(|t| filed(t)) {
        // brought to `staging`'s tip; a checkout git refuses (an untracked file in its way) leaves the tree as it stands, said
        let note = match git(tree, &["checkout", "-q", "--detach", STAGING]) {
            Err(why) if git(tree, &["rev-parse", "-q", "--verify", STAGING]).is_ok() => {
                format!(
                    "{} stays at its own commit, behind staging: {why}",
                    tree.display()
                )
            }
            _ => String::new(),
        };
        return Ok(((*tree).clone(), note));
    }
    let unmade = (1..=count).map(|n| layout.role_tree(&pages_nth(n)));
    if let Some(tree) = unmade.into_iter().find(|t| !t.join(".git").exists()) {
        let owner = layout.main_checkout();
        let at = git(&owner, &["rev-parse", "-q", "--verify", STAGING]);
        let at = at.unwrap_or_else(|_| "HEAD".to_owned());
        let path = tree.to_string_lossy();
        // a tree whose directory was deleted by hand is still on git's list
        let _ = git(&owner, &["worktree", "prune"]);
        git(&owner, &["worktree", "add", "-q", "--detach", &path, &at])?;
        return Ok((
            tree.clone(),
            format!("made {path}, a further research tree"),
        ));
    }
    // every tree of the set is made and fewer queues run than the count, so one is idle
    let tree = idle.first().ok_or("no pages tree is idle")?;
    Ok(((*tree).clone(), format!("{} still holds work its last queue left unfiled (make file-pages files its commits); this queue's end files those too", tree.display())))
}

// `l7r-gate page-session --take <brief>...`: the tree on stdout, a note of it on stderr; exit 2 where none can be taken.
pub fn take_cli(w: &World, briefs: &[String]) -> Reply {
    match take(w, briefs) {
        Ok((tree, note)) => {
            let note = if note.is_empty() {
                note
            } else {
                format!("page-session: {note}\n")
            };
            reply(format!("{}\n", tree.display()), note, 0)
        }
        Err(why) => reply(
            String::new(),
            format!("page-session: REFUSED, nothing started - {why}\n"),
            2,
        ),
    }
}

// `l7r-gate page-session --idle`: each pages tree with no queue running, a line each on stdout, the others named on stderr; exit 2 where
// there is none.
pub fn idle_cli(w: &World) -> Reply {
    let trees = Layout::of(w.cwd).map(|l| made(&l)).unwrap_or_default();
    let (mut out, mut err) = (String::new(), String::new());
    for t in &trees {
        match page_queue::running(t, w.proc) {
            None => out += &format!("{}\n", t.display()),
            Some(q) => {
                err += &format!(
                    "page-session: a queue is running in {}, whose end files that tree itself\n",
                    running(t, &q)
                );
            }
        }
    }
    if out.is_empty() {
        err += "page-session: no pages tree is idle\n";
        return reply(out, err, 2);
    }
    reply(out, err, 0)
}

#[cfg(test)]
mod tests;
