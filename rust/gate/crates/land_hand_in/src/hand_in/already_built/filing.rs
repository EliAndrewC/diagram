// WHAT A BUILDER FILED IN A TREE WHOSE TASK IS ALREADY BUILT. A withdrawal hands in nothing, so no hand-in carries the files
// `make task-add` wrote there. They are committed alone and filed onto `staging` by the door a released tree's filing takes
// (`file_staged::file_from`), before the withdrawal is written: refused later, the withdrawal leaves them filed, and the tree clean.
//
// Taken so are task files alone: one other path, or the held task's own file (its section begun), and nothing is taken.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land_filing::file_staged;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree::every_path;

use super::{git, must, said, STAGING};

// The filings of `tree` on `staging`, said ("" where it carries none, or anything else), or the refusal, the tree as it was.
pub(super) fn first(f: &Found, tree: &Path) -> Result<Result<String, Reply>, String> {
    let ask = |new: &str| git(tree, &["status", "--porcelain", new]);
    let (_, status) = every_path(ask, |said| {
        said.as_ref().map_or(&[][..], |(_, out)| out.as_bytes())
    })?;
    let paths: Vec<&str> = status.lines().filter_map(|l| l.get(3..)).collect();
    let ids: Option<Vec<&str>> = paths.iter().map(|p| filed(p, f.tasks())).collect();
    let Some(ids) = ids.filter(|ids| !ids.is_empty()) else {
        return Ok(Ok(String::new()));
    };
    let ids = ids.join(", ");
    let message = format!(
        "{ids} filed by the builder of {} {}, found already built (S2577)",
        f.feature(),
        f.tasks().join(",")
    );
    let with = |verb: &[&'static str]| -> Vec<&str> {
        verb.iter().copied().chain(paths.iter().copied()).collect()
    };
    must(tree, &with(&["add", "-A", "--"]))?;
    must(tree, &["commit", "-q", "-m", &message])?;
    let own = must(tree, &["rev-parse", "HEAD"])?;
    let door = file_staged::file_from(tree, "HEAD");
    // the door holds back what stands under an unreviewed spec, says so and exits 0
    let on_staging = |p: &&str| git(tree, &["cat-file", "-e", &format!("{STAGING}:{p}")]);
    let lacks = |p: &&str| !matches!(on_staging(p), Ok((0, _)));
    if door.code != 0 || paths.iter().any(lacks) {
        // the filing as it was, uncommitted, for the next run
        must(tree, &["checkout", "-q", "--detach", &own])?;
        must(tree, &["reset", "-q", "HEAD^"])?;
        return Ok(Err(said(
            format!(
                "builder-done: refused - nothing done, {} still held: {ids} not filed onto staging - run this again once what stops it is gone, or put it back and list it in your report as NOT filed:\n{}{}",
                tree.display(),
                door.stdout,
                door.stderr
            ),
            door.code.max(1),
        )));
    }
    Ok(Ok(format!("builder-done: {ids} filed onto staging\n")))
}

// The id of the task whose file `path` is; none for any other path, and for one of the `held` tasks' own.
fn filed<'a>(path: &'a str, held: &[String]) -> Option<&'a str> {
    let (dir, name) = path.strip_prefix("specs/open/")?.rsplit_once('/')?;
    let id = name.strip_suffix(".md")?;
    let own = id.rsplit('.').next().unwrap_or(id);
    let number = own.strip_prefix(['S', 'T'])?;
    let task = dir == "standalone-tasks" || dir.ends_with("/tasks");
    (task && number.starts_with(|c: char| c.is_ascii_digit()) && !held.iter().any(|t| t == own))
        .then_some(id)
}
