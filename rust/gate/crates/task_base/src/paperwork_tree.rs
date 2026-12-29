// A PAPERWORK DISPATCH'S OWN TREE. An agent that only writes documents - a spec-cycle, a spec-amend, the close-out workflow, a
// verdict-apply - gets a worktree to commit in, so that the coordinator's tree is never shared. In a shared tree the two collide on git's
// lock and can lose commits when the tree moves, or the session has to hold back its own filings until the dispatch is done.
//
// `make paperwork-tree FOR=<dispatch>` makes `<main checkout>/.worktrees/paperwork-<dispatch>`, detached at `staging`'s tip, for that one
// dispatch, whose brief names it as its TREE. The dispatch commits there and files with `make file-staged` from there, which admits a
// tree that carries this module's mark. `make paperwork-tree-drop FOR=<dispatch>` removes it once the dispatch has reported.
//
// - NO BUILD CACHE, so that a tree is made in seconds: no entry in the pool's registry. In a marked tree the gate's
//   launcher (`scripts/gates/karo-gate.sh`) runs the kept shared build, as a light tree's does, since a cold build of its own would take
//   minutes. The coordinator's tree's runs only where none is kept: nothing rebuilds that one when develop moves, so it can lack a rule
//   that has landed. Where both are missing, the tree builds its own.
// - THE MARK is a file, [`MARK`], in the tree's own git directory: `{"dispatch": ..., "since": ...}`. Only this module writes it, so a
//   tree is paperwork by the tool's word and never by its name, and a worktree made by hand as `paperwork-x` files nothing. It goes when
//   the tree is removed.
// - Making is refused, and nothing made, outside the develop branch layout (no `.worktrees/` home), with no `staging`, for a dispatch
//   name that is not one path segment of letters, digits, `-`, `_` or `.`, or where the tree stands already.
// - The drop is refused while the tree holds work that `staging` lacks: an uncommitted change, a commit that `staging` lacks by content
//   ([`crate::lacked`]), or a held filing's kept ref, which would go with the tree. The refusal names `make file-staged`; `REASON="<why>"`,
//   held to the reason floor (`escape::enough`), drops the tree anyway and is printed.
// PROCESS: GUESS - the tree's name, `paperwork-<dispatch>`: unresearched, the pool's own `b<n>` naming read for a role's tree.

use std::path::{Path, PathBuf};

use karo_text::layout::{own_git_dir, Layout, Shape};
use serde_json::json;

use crate::{reply, Reply};

// The mark's name in a paperwork tree's own git directory.
pub const MARK: &str = "karo-paperwork";

// The tree's name under `.worktrees/`: this prefix and the dispatch's name.
pub const PREFIX: &str = karo_text::names::PAPERWORK_PREFIX;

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

// The ref at which a held filing keeps its place beside `staging`'s tip (`rust/gate/crates/land_filing/src/file_staged/kept_ref.rs`). It
// is the worktree's own and goes with it.
const KEPT: &str = "refs/worktree/karo-file-staged-kept";

const USAGE: &str =
    "usage: karo-gate paperwork-tree make <dispatch> | drop <dispatch> [<reason>] | list\n";

// `karo-gate paperwork-tree <args>` from `cwd`.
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

// PROCESS: WHO_MAY_WRITE_WHERE.paperwork_own_tree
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

// PROCESS: WHO_MAY_WRITE_WHERE.paperwork_own_tree
fn dropped(at: &Home, name: &str, reason: &str) -> Result<Reply, String> {
    let tree = tree_of(at, name);
    if of(&tree).is_none_or(|p| p.dispatch != name) {
        return Ok(refused(&format!(
            "{} is no paperwork tree made for {name} (make paperwork-trees lists them)",
            tree.display()
        )));
    }
    let forced = karo_base::escape::enough(reason.trim());
    let held = if forced { Vec::new() } else { unfiled(&tree)? };
    if !held.is_empty() {
        return Ok(refused(&format!(
            "{} holds work staging lacks: {} - file it there by make file-staged (COMMITTED=1 for its own commits), or REASON=\"<two words and eight characters or more>\" drops it anyway",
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
