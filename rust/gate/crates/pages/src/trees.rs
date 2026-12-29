// A RESEARCH QUEUE'S OWN TREE, so that several queues can run at once: `karo-gate page-session --take <brief>...` prints the pages tree a
// queue runs in, one of the numbered set `pages`, `pages2`, `pages3` and so on (`karo_text::builder_pool::pages_nth`), and `--idle` the
// trees with no queue, which `make file-pages` files.
//
// THE HOLD IS THE QUEUE'S OWN MARK (`karo_maps_shared::page_queue`), no second record: a tree is taken while a live runner's mark names it
// and given back as the mark goes, so a runner killed outright frees its tree. Between the choice and the mark
// `scripts/pages/page-session.sh` holds a lock, so two starts at once never choose one tree.
//
// AS MANY AT ONCE AS THE KNOB `research-trees` SAYS. A queue counts in whichever pages tree it runs, also in one numbered past the knob
// after the knob was lowered, and a resumed session is held to it as any other. The tree chosen: the first idle
// one whose work `staging` holds, brought to `staging`'s tip (a queue that starts from an old page writes over a newer one); else the first of the set not made yet, made there; else the first idle one that
// still holds work its last filing left. A resumed session's tree is the one it ran in, since its transcript stands under that tree's
// name. A start that names its tree (`make page-session TREE=pages4`, `--tree pages4` ahead of the briefs) gets that one or none.
//
// The tasks a queue works on are claimed for its tree as it is taken ([`taken`]).
//
// A tree in which a session stands that no queue started is at work too (`page_queue::occupied`): never handed out, and counted.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_maps_shared::page_queue;
use karo_text::builder_pool::{pages_nth, pages_role};
use karo_text::layout::Layout;

use crate::reply;
use karo_lane::tasks_taken as taken;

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
    let out = karo_os::spawn::output(cmd.arg("-C").arg(tree).args(args));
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
#[must_use]
pub fn made(layout: &Layout) -> Vec<PathBuf> {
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
#[must_use]
pub fn filed(tree: &Path) -> bool {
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

// How `tree` is at work, for a refusal; none where it is idle.
fn at_work(tree: &Path, proc: &Path) -> Option<String> {
    let queue = page_queue::running(tree, proc).map(|q| running(tree, &q));
    let stands = || {
        let said = format!("{} (a session stands in it)", tree.display());
        page_queue::occupied(tree, proc).then_some(said)
    };
    queue.or_else(stands)
}

// The tree a queue of `briefs` runs in, and a note to say of it; the tree the briefs' leading `--tree <name>` names, or none.
fn take(w: &World, briefs: &[String]) -> Result<(PathBuf, String), String> {
    let named = briefs
        .split_first()
        .filter(|(f, _)| *f == "--tree")
        .and_then(|(_, rest)| rest.first());
    let wanted = |t: &Path| named.is_none_or(|n| pages_role(t).as_ref() == Some(n));
    let layout = Layout::of(w.cwd).ok_or("no git tree holds the working directory")?;
    let count = karo_lane::tiers::research_trees(layout.common());
    let trees = made(&layout);
    let busy = |t: &Path| at_work(t, w.proc);
    let full = || {
        let queues: Vec<String> = trees.iter().filter_map(|t| busy(t)).collect();
        if queues.len() < count {
            return Ok(());
        }
        Err(format!("{count} research queue(s) run at once (make tiers SET=research-trees=<n> REASON=\"<why>\" sets the count) and {} are running: {} - start this one once one has ended (ALL DONE in its run log)", queues.len(), queues.join("; ")))
    };
    for sid in resumed(briefs) {
        if let Some(tree) = home_of(&trees, w.home, sid) {
            return match busy(tree) {
                Some(q) => Err(format!("session {sid} ran in {q}, where a queue is running - resume it once that queue has ended (ALL DONE in its run log)")),
                None => full().map(|()| (tree.clone(), String::new())),
            };
        }
    }
    full()?;
    let idle: Vec<&PathBuf> = trees
        .iter()
        .filter(|t| wanted(t) && busy(t).is_none())
        .collect();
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
    if let Some(tree) = unmade
        .into_iter()
        .find(|t| wanted(t) && !t.join(".git").exists())
    {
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
    // every tree of the set is made and fewer queues run than the count, so one is idle, but for a tree named that is at work
    let tree = idle
        .first()
        .ok_or("the pages tree it names is at work, or is none")?;
    Ok(((*tree).clone(), format!("{} still holds work its last queue left unfiled (make file-pages files its commits); this queue's end files those too", tree.display())))
}

// The tree a queue of no work named would run in, by its place among the `count`: one idle and filed, else the first not made; none
// where each is at work or holds unfiled work.
#[must_use]
pub fn next(layout: &Layout, count: usize, proc: &Path) -> Option<PathBuf> {
    let made = made(layout);
    let free = made.iter().find(|t| at_work(t, proc).is_none() && filed(t));
    let unmade = || {
        (1..=count)
            .map(|n| layout.role_tree(&pages_nth(n)))
            .find(|t| !t.join(".git").exists())
    };
    free.cloned().or_else(unmade)
}

// The trees whose claims stand: at work, or holding work `staging` lacks.
fn live(layout: &Layout, proc: &Path) -> Vec<PathBuf> {
    let mut trees = made(layout);
    trees.retain(|t| at_work(t, proc).is_some() || !filed(t));
    trees
}

// The record of the tasks taken, in the lane's directory (`karo_lane::tasks_taken`).
pub const TAKEN: &str = "research-taken.txt";

// The tree for `args`, `[--tasks <what>] [--tree <name>] <brief>...`, its tasks claimed for it (`taken`).
fn claimed(w: &World, args: &[String]) -> Result<(PathBuf, String), String> {
    let (tasks, rest) = match args {
        [flag, tasks, rest @ ..] if flag == "--tasks" => (tasks.as_str(), rest),
        _ => ("", args),
    };
    let briefs = match rest {
        [flag, _, briefs @ ..] if flag == "--tree" => briefs,
        _ => rest,
    };
    let work = taken::work(tasks, briefs)?;
    let layout = Layout::of(w.cwd).ok_or("no git tree holds the working directory")?;
    let now = karo_os::iso::utc(karo_os::iso::now() as u64);
    taken::claim(
        &layout,
        TAKEN,
        &work,
        &now,
        &|| live(&layout, w.proc),
        &|| take(w, rest),
        &filed,
    )
}

// `karo-gate page-session --take [--tasks <what>] [--tree <name>] <brief>...`: the tree on stdout, a note of it on stderr; exit 2 where none
// can be taken, or a task is another live tree's.
#[must_use]
pub fn take_cli(w: &World, args: &[String]) -> Reply {
    match claimed(w, args) {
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

// `karo-gate page-session --idle`: each pages tree with no queue running, a line each on stdout, the others named on stderr; exit 2 where
// there is none.
#[must_use]
pub fn idle_cli(w: &World) -> Reply {
    let trees = Layout::of(w.cwd).map(|l| made(&l)).unwrap_or_default();
    let (mut out, mut err) = (String::new(), String::new());
    for t in &trees {
        match at_work(t, w.proc) {
            None => {
                out.push_str(&t.to_string_lossy());
                out.push('\n');
            }
            Some(q) => {
                err.push_str("page-session: a queue is running in ");
                err.push_str(&q);
                err.push_str(", whose end files that tree itself\n");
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
