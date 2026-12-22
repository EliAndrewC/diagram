// A PAPERWORK DISPATCH'S OWN TREE (477 T656; the GM 2026-12-16 ~18:4xZ: "shouldn't the orchestrator's work be able to always move
// forward immediately if what we're doing is just, like, filing stuff ... Is this a procedural change that we should make?"):
// `make paperwork-tree FOR=<dispatch>` (`l7r-gate paperwork-tree make <dispatch>`) makes `<main checkout>/.worktrees/paperwork-<dispatch>`,
// a worktree detached at `staging`'s tip, for ONE paperwork dispatch - a spec-cycle, a spec-amend, the close-out workflow, a
// verdict-apply - whose brief names it as its TREE; the dispatch commits there and files with `make file-staged` from there (the
// land crate's `file_staged.rs` admits a tree this module marks), and `make paperwork-tree-drop FOR=<dispatch>` removes it when the
// dispatch has reported. WHY: those dispatches ran in the coordinator's own tree by design, so the session kept out of it while they
// committed - on 2026-12-16 a git lock collision and commits lost to a tree move - and its filings, the GM's words and reviewer
// notes waited.
//
// - NO BUILD CACHE (the task line: "no cargo target, seconds to make"): no pre-warm, no pool registry entry; the gate's launcher
//   (`scripts/gates/l7r-gate.sh`) runs the coordinator's tree's own build in a marked tree, never a build of its own (a cold
//   `l7r-gate` build is minutes).
// - THE MARK (`MARK` in the tree's own git directory, `.git/worktrees/<id>/`): `{"dispatch": ..., "since": ...}`, written here and
//   nowhere else, so a tree is paperwork by the tool's word and never by its name - a hand worktree named `paperwork-x` files
//   nothing. It goes with the tree's own git directory when the tree is removed.
// - Refused, nothing made: outside the develop branch layout (no `.worktrees/` home), with no `staging`, for a dispatch name that is
//   not one path segment of letters, digits, `-`, `_` or `.`, or where the tree stands already.
// - The drop is refused while the tree holds work `staging` lacks - an uncommitted change, a commit `staging` lacks by content
//   ([`crate::lacked`]), or a held filing's kept ref (`refs/worktree/l7r-file-staged-kept`, which goes with the tree) - naming
//   `make file-staged` there; `REASON="<two words or more>"` drops it anyway, the reason said.
// PROCESS: GUESS - the tree's name, `paperwork-<dispatch>`: unresearched, the pool's own `b<n>` naming read for a role's tree.

use std::path::{Path, PathBuf};

use l7r_base::layout::{own_git_dir, Layout, Shape};
use serde_json::json;

use crate::{reply, Reply};

// The mark's name in a paperwork tree's own git directory.
pub const MARK: &str = "l7r-paperwork";

// The tree's name under `.worktrees/`: this prefix and the dispatch's name.
pub const PREFIX: &str = l7r_base::names::PAPERWORK_PREFIX;

// A paperwork tree's mark: the dispatch it was made for and when.
#[derive(Debug, PartialEq, Eq)]
pub struct Paperwork {
    pub dispatch: String,
    pub since: String,
}

// Writes the mark in `tree`'s own git directory.
//
// # Errors
//
// Where the file cannot be written: its own words.
pub fn mark(tree: &Path, dispatch: &str, since: &str) -> Result<(), String> {
    let at = own_git_dir(tree).join(MARK);
    let text = json!({"dispatch": dispatch, "since": since}).to_string();
    std::fs::write(&at, format!("{text}\n")).map_err(|e| format!("{}: {e}", at.display()))
}

// The mark of the tree whose root is `tree`, None where it is no paperwork tree (no mark, or one that does not read).
#[must_use]
pub fn of(tree: &Path) -> Option<Paperwork> {
    let text = std::fs::read_to_string(own_git_dir(tree).join(MARK)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let field = |k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    Some(Paperwork {
        dispatch: field("dispatch")?,
        since: field("since").unwrap_or_default(),
    })
}

// A held filing's place beside `staging`'s tip (the land crate's `file_staged/kept_ref.rs`, 477 T355): a ref of the tree's own, which
// goes with it.
const KEPT: &str = "refs/worktree/l7r-file-staged-kept";

const USAGE: &str =
    "usage: l7r-gate paperwork-tree make <dispatch> | drop <dispatch> [<reason>] | list\n";

// `l7r-gate paperwork-tree <args>` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    run(args, cwd, &crate::utc_text(secs))
}

fn run(args: &[String], cwd: &Path, now: &str) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let at = match home(cwd) {
        Ok(at) => at,
        Err(why) => return refused(&why),
    };
    let done = match (arg(0), arg(1)) {
        ("list", _) => Ok(list(&at)),
        ("make" | "drop", name) if !named(name) => Ok(refused(&format!(
            "the dispatch's name {name:?} is not one path segment of letters, digits, '-', '_' or '.' - FOR=<dispatch>, e.g. FOR=spec-cycle-481"
        ))),
        ("make", name) => made(&at, name, now),
        ("drop", name) => dropped(&at, name, &args.get(2..).unwrap_or_default().join(" ")),
        _ => Ok(refused(USAGE.trim_end())),
    };
    done.unwrap_or_else(|why| reply(String::new(), format!("paperwork-tree: {why}\n"), 1))
}

// Where the paperwork trees stand: the main checkout (git's own commands run there) and the common directory, refused outside the
// develop branch layout.
struct Home {
    main: PathBuf,
    common: PathBuf,
    layout: Layout,
}

fn home(cwd: &Path) -> Result<Home, String> {
    let layout = Layout::of(cwd).ok_or_else(|| format!("{} is in no repository", cwd.display()))?;
    if layout.shape() != Shape::Layout {
        return Err("not the develop branch layout - a paperwork tree stands under the main checkout's .worktrees/, which the pool's registry names only there".to_owned());
    }
    Ok(Home {
        main: layout.main_checkout(),
        common: layout.common().to_path_buf(),
        layout,
    })
}

// The dispatch's name: one path segment of letters, digits, `-`, `_` and `.`, not starting with `.` or `-`.
fn named(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(['.', '-'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn tree_of(at: &Home, name: &str) -> PathBuf {
    at.layout.role_tree(&format!("{PREFIX}{name}"))
}

fn refused(why: &str) -> Reply {
    reply(
        String::new(),
        format!("paperwork-tree: refused - nothing done: {why}\n"),
        2,
    )
}

// `git -C <dir> <args>` (the crate's [`crate::git_out`], its start retried): its stdout trimmed, or its stderr, or why it did not
// start, as the error.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = crate::git_out(dir, args)
        .map_err(|e| format!("git {} did not start: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn made(at: &Home, name: &str, now: &str) -> Result<Reply, String> {
    let tree = tree_of(at, name);
    if tree.exists() {
        return Ok(refused(&format!(
            "{} stands already - one tree a dispatch; make paperwork-tree-drop FOR={name} once its dispatch has reported",
            tree.display()
        )));
    }
    let Ok(tip) = git(
        &at.main,
        &["rev-parse", "--verify", "-q", "refs/heads/staging^{commit}"],
    ) else {
        return Ok(refused("staging does not exist - make tiers-init makes it"));
    };
    let place = tree.to_string_lossy();
    git(
        &at.main,
        &["worktree", "add", "-q", "--detach", &place, &tip],
    )?;
    mark(&tree, name, now)?;
    Ok(reply(
        format!("{place}\n"),
        format!(
            "paperwork-tree: {place} made at staging's {}, for {name} alone - name it as the dispatch's TREE; it commits there and files by make file-staged from there; make paperwork-tree-drop FOR={name} once it has reported\n",
            &tip[..10]
        ),
        0,
    ))
}

// What the tree at `tree` holds that `staging` lacks: each kind said, none where it holds nothing.
fn unfiled(tree: &Path) -> Result<Vec<String>, String> {
    let mut held = Vec::new();
    let changed = git(tree, &["status", "--porcelain"])?;
    if !changed.is_empty() {
        held.push(format!("{} uncommitted path(s)", changed.lines().count()));
    }
    let lacked = crate::lacked::lacked(tree, "HEAD")?;
    if lacked > 0 {
        held.push(format!("{lacked} commit(s) staging lacks"));
    }
    if git(tree, &["rev-parse", "--verify", "-q", KEPT]).is_ok() {
        held.push(format!("a held filing's kept ref ({KEPT})"));
    }
    Ok(held)
}

fn dropped(at: &Home, name: &str, reason: &str) -> Result<Reply, String> {
    let tree = tree_of(at, name);
    if of(&tree).is_none_or(|p| p.dispatch != name) {
        return Ok(refused(&format!(
            "{} is no paperwork tree made for {name} (make paperwork-trees lists them)",
            tree.display()
        )));
    }
    let forced = reason.split_whitespace().count() >= 2;
    let held = if forced { Vec::new() } else { unfiled(&tree)? };
    if !held.is_empty() {
        return Ok(refused(&format!(
            "{} holds work staging lacks: {} - file it there by make file-staged (COMMITTED=1 for its own commits), or REASON=\"<two words or more>\" drops it anyway",
            tree.display(),
            held.join("; ")
        )));
    }
    let place = tree.to_string_lossy();
    git(&at.main, &["worktree", "remove", "--force", &place])?;
    let why = if forced {
        format!(" (REASON: {reason})")
    } else {
        String::new()
    };
    Ok(reply(
        format!("paperwork-tree: {place} dropped{why}\n"),
        String::new(),
        0,
    ))
}

// Each paperwork tree of the repository: its dispatch, path and since, from the marks in the common directory's `worktrees/`.
fn list(at: &Home) -> Reply {
    let mut rows = Vec::new();
    if let Ok(dirs) = std::fs::read_dir(at.common.join("worktrees")) {
        for d in dirs.flatten() {
            let Ok(gitdir) = std::fs::read_to_string(d.path().join("gitdir")) else {
                continue;
            };
            let tree = Path::new(gitdir.trim())
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default();
            if let Some(p) = of(&tree) {
                rows.push(format!(
                    "{}\t{}\tsince {}",
                    p.dispatch,
                    tree.display(),
                    p.since
                ));
            }
        }
    }
    rows.sort();
    if rows.is_empty() {
        return reply("paperwork-tree: none\n".to_owned(), String::new(), 0);
    }
    reply(format!("{}\n", rows.join("\n")), String::new(), 0)
}

#[cfg(test)]
mod tests;
