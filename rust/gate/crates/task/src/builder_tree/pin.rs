// A FREE TREE'S PARKED WORK PINNED, THEN TAKEN (470 T28): a free tree holding uncommitted work no commit holds - a task released
// with its work left in place, parked - no longer refuses the handout. The work is committed whole through a scratch index
// (`read-tree HEAD`, `add -A`, `write-tree`, `commit-tree` on the tree's HEAD), kept at `refs/l7r/keep/<holder>-parked` (`-2`, `-3`
// ... where that is taken), its holder the pool log's last `release` of the tree, a `pin` line written; the handout then takes
// the tree over it. WHY: t271 held 472 T23's parked work on 2026-12-02 and refused every handout, the lane's fix-up r129's among
// them, until the session pinned it by hand the same way - `git stash create` refused on a newly added file - as
// `refs/l7r/keep/472-T23-parked`. A pin that does not end with the ref written refuses as before, saying why.

use std::path::Path;

use super::{git, note, some, text, tree_git_dir, Env, Pool, LOG};

// Where every pin is kept.
const KEEP: &str = "refs/l7r/keep/";

// `tree`'s uncommitted work, `lost` the paths that hold it, kept under a keep ref: the line saying so, or why it was not.
pub(super) fn pin(p: &Pool, tree: &Path, lost: &[String], env: &Env) -> Result<String, String> {
    let whose = parked_by(&p.common, tree);
    let message = format!("{whose}'s parked work, kept by a handout of its tree (470 T28)");
    let (name, commit) = keep_work(tree, &format!("{whose}-parked"), "HEAD", &message)?;
    let short = commit.get(..10).unwrap_or(&commit);
    note(
        p,
        env,
        "pin",
        tree,
        &format!("{whose} parked work kept at {name} {short}"),
    );
    Ok(format!(
        "builder-tree: {} was free and held by {whose}'s uncommitted work as released ({}): kept at {name} ({short}), `git checkout {name} -- .` brings it back (470 T28)\n",
        tree.display(),
        some(lost)
    ))
}

// `tree` as it stands, its uncommitted and untracked files too, committed on `parent` with `message` and kept at
// `refs/l7r/keep/<label>` (`-2`, `-3` ... where that is taken), the tree's own index untouched: the ref and the commit.
pub(super) fn keep_work(
    tree: &Path,
    label: &str,
    parent: &str,
    message: &str,
) -> Result<(String, String), String> {
    let base = format!("{KEEP}{}", label.replace([' ', ',', ':'], "-"));
    let name = (1..=u32::MAX)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base}-{n}")
            }
        })
        .find(|r| git(tree, &["rev-parse", "-q", "--verify", r]).0 != Some(0))
        .unwrap_or(base);
    let index = tree_git_dir(tree)?.join("l7r-pin.index");
    let run = |args: &[&str]| scratch(tree, &index, args);
    let commit = run(&["read-tree", "HEAD"])
        .and_then(|_| run(&["add", "-A"]))
        .and_then(|_| run(&["write-tree"]))
        .and_then(|t| run(&["commit-tree", &t, "-p", parent, "-m", message]));
    let _ = std::fs::remove_file(&index);
    let commit = commit?;
    run(&["update-ref", &name, &commit, ""])?;
    Ok((name, commit))
}

// `git <args>` in `tree` on the scratch index `index`: its stdout, or what failed.
fn scratch(tree: &Path, index: &Path, args: &[&str]) -> Result<String, String> {
    let asked = l7r_gate_core::spawn::output(
        crate::git_command()
            .arg("-C")
            .arg(tree)
            .env("GIT_INDEX_FILE", index)
            .args(args),
    );
    // a start that still failed after its tries (`spawn`) is said without its error, so no line is one no test can reach
    let unstarted = Err(format!("git {}: it did not start", args[0]));
    asked.map_or(unstarted, |o| {
        o.status.success().then(|| text(&o.stdout)).ok_or_else(|| {
            format!(
                "git {} exited {}: {}",
                args[0],
                o.status,
                String::from_utf8_lossy(&o.stderr).trim()
            )
        })
    })
}

// Who parked `tree`: the holder its last `release` line on the pool's log names, else the tree's own name.
fn parked_by(common: &Path, tree: &Path) -> String {
    let log = std::fs::read_to_string(common.join(LOG)).unwrap_or_default();
    let path = tree.to_string_lossy();
    let own: String = tree
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    log.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|l| l["event"] == "release" && l["tree"] == *path)
        .and_then(|l| l["detail"].as_str().map(str::to_owned))
        .unwrap_or(own)
}
