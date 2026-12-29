// The delta: what this clone's own commits changed since the merge base with main, whether any of it is engine code, and the engine
// key a green run vouches for. [`is_engine`] is the one list of paths whose change requires the gate. It decides whether the gate
// runs, and never narrows what `stamp` hashes. Everything here runs in the repository the command was started in.

use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_base::sha256;
use serde_json::json;

use crate::codeid::{self, stated, Cache};

// PROCESS: PAID_CI_RUN_CONDITIONS.engine_listed
// Each directory that holds engine code, with the endings that are engine in it. A change to an engine path left out here would land
// with no sweep of the pool having judged it. Of the entries that are not Rust:
//
// - A pool map's `.json` (its `.spec.json` or `.compound.json` among them) and `.svg` are its source. The pool sweep
//   (`rust/building_maps/src/pool_sweep.rs`) judges the hand-drawn sheets. A rendered `.svg` is ignored by git and so never reaches a delta,
//   which is why the ending alone is enough to name the tracked sheets.
// - A pool map's `.notes.md` counts, although documentation as a rule needs no gate, because the pool sweep reads it: a hand sheet's
//   typed counts and `**On map**:` declaration, a hamlet's census block (`rust/building_maps/src/census/pool_check.rs`). The notes of the
//   frozen maps (`pool/legacy/`) stay documentation: the pool sweep does not read them, and none
//   carries a census block.
// - `map-data/buildings/types.json` counts because the
//   building-map engine draws every compound from it and the pool walk tells each sheet's tier by it. What only the page reads
//   (its modal texts, `assets/`, the research fragments its modals link) stays out: a change of style is no reason
//   to run every test again.
// - A frozen map's `.json` counts as a live map's does, so that freezing a map does not change the route an edit of it takes.
//
// `tests/` is left out on purpose: it holds what exercises the engine, and none of the engine.
pub(crate) static ENGINE_DIRS: karo_project::Kept<[Engine; 4]> = karo_project::Kept::new(|| {
    [
        (karo_text::data_dir::path(""), &["/buildings/types.json"]),
        ("rust/", &[".rs", "Cargo.toml", "Cargo.lock"]),
        // before `pool/`: the first prefix that fits decides
        ("pool/legacy/", &[".json"]),
        ("pool/", &[".json", ".svg", ".notes.md"]),
    ]
});

// A directory and the endings that are engine in it.
type Engine = (&'static str, &'static [&'static str]);

// The files keyed on what runs rather than on their bytes: a `.rs` file, by its tokens without the comments. Every other file is keyed
// by its git blob id.
fn semantic(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
}

// Is this repository-relative path engine code, the kind that owes the gate?
#[must_use]
pub fn is_engine(path: &str) -> bool {
    ENGINE_DIRS
        .iter()
        .find(|(prefix, _)| path.starts_with(prefix))
        .is_some_and(|(_, ends)| ends.iter().any(|e| path.ends_with(e)))
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let done = stated(
        karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)),
        "cannot start git",
    )?;
    if done.status.success() {
        Ok(String::from_utf8_lossy(&done.stdout).into_owned())
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        ))
    }
}

// What `git <args>` prints, fed `input`.
fn git_fed(root: &Path, args: &[&str], input: String) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("git");
    let fed = karo_os::spawn::fed(cmd.arg("-C").arg(root).args(args), input);
    let done = stated(fed, "cannot start git")?;
    if done.status.success() {
        Ok(done.stdout)
    } else {
        Err(format!("git {} failed", args.join(" ")))
    }
}

// Each object named, by `git cat-file --batch`; None for one git cannot find (a file added or deleted between the two sides).
fn cat_blobs(root: &Path, names: &[String]) -> Result<Vec<Option<Vec<u8>>>, String> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let input: String = names
        .iter()
        .flat_map(|n| {
            [
                n.as_str(),
                "
",
            ]
        })
        .collect();
    let out = git_fed(root, &["cat-file", "--batch"], input)?;
    let mut got = Vec::with_capacity(names.len());
    let mut at = 0;
    for _ in names {
        let end = out[at..]
            .iter()
            .position(|b| *b == b'\n')
            .map(|n| at + n)
            .ok_or("git cat-file answered short")?;
        let head = String::from_utf8_lossy(&out[at..end]).into_owned();
        at = end + 1;
        let Some(size) = head
            .rsplit(' ')
            .next()
            .filter(|_| !head.ends_with(" missing"))
            .and_then(|s| s.parse::<usize>().ok())
        else {
            got.push(None);
            continue;
        };
        let body = out
            .get(at..at + size)
            .ok_or("git cat-file cut a blob short")?;
        got.push(Some(body.to_vec()));
        at += size + 1;
    }
    Ok(got)
}

fn merge_base(root: &Path, base_ref: &str) -> Result<String, String> {
    Ok(git(root, &["merge-base", base_ref, "HEAD"])?
        .trim()
        .to_owned())
}

// What this clone's own commits changed, and which of it is engine code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub base: String,
    pub files: Vec<String>,
    pub engine: Vec<String>,
}

impl Delta {
    // PROCESS: PAID_CI_RUN_CONDITIONS.route_by_delta
    #[must_use]
    pub fn route(&self) -> &'static str {
        if self.engine.is_empty() {
            "DIRECT"
        } else {
            "GATED"
        }
    }

    #[must_use]
    pub fn reason(&self) -> String {
        if self.files.is_empty() {
            return "no commits of our own since main - nothing to push".to_owned();
        }
        if self.engine.is_empty() {
            return format!(
                "{} file(s) changed, none of them karo engine code - docs, specs or config only",
                self.files.len()
            );
        }
        let shown = self
            .engine
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let more = if self.engine.len() > 4 {
            format!(" (+{} more)", self.engine.len() - 4)
        } else {
            String::new()
        };
        format!(
            "{} engine path(s) in our delta: {shown}{more}",
            self.engine.len()
        )
    }
}

// PROCESS: PAID_CI_RUN_CONDITIONS.route_by_delta
// What our own commits changed since we diverged from `base_ref`. A moved file is listed by both its paths (`--no-renames`): by its new
// one alone, engine code moved to `docs/` would leave the delta with no engine path and land with no gate.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn compute_delta(root: &Path, base_ref: &str) -> Result<Delta, String> {
    let base = merge_base(root, base_ref)?;
    let listed = git(
        root,
        &["diff", "--no-renames", "--name-only", &base, "HEAD"],
    )?;
    let mut files: Vec<String> = listed
        .lines()
        .filter(|f| !f.trim().is_empty())
        .map(str::to_owned)
        .collect();
    files.sort_unstable();
    // every engine path that git says differs, one changed in a comment alone among them
    let engine = files.iter().filter(|f| is_engine(f)).cloned().collect();
    Ok(Delta {
        base,
        files,
        engine,
    })
}

fn compute(root: &Path, base_ref: &str) -> Result<String, String> {
    let d = compute_delta(root, base_ref)?;
    Ok(format!(
        "{}\n",
        json!({"base": d.base, "files": d.files, "engine": d.engine})
    ))
}

// The key from pairs of git blob id and path. A file that [`semantic`] takes is keyed by the id the cache keeps for its blob, and its
// content is read only where the cache has none; any other file is keyed by its blob id. The rows are sorted before they are hashed.
fn key_from_ids(
    root: &Path,
    entries: &[(String, String)],
    fetch: impl FnOnce(&[usize]) -> Result<Vec<Vec<u8>>, String>,
) -> Result<String, String> {
    let mut cache = Cache::at(root);
    let misses: Vec<usize> = (0..entries.len())
        .filter(|&i| semantic(&entries[i].1) && cache.kept(&entries[i].0).is_none())
        .collect();
    let contents = fetch(&misses)?;
    let files: Vec<(PathBuf, Vec<u8>)> = misses
        .iter()
        .zip(contents)
        .map(|(&i, data)| (PathBuf::from(&entries[i].1), data))
        .collect();
    let ids = codeid::content_ids(&files, &mut cache);
    let mut found = misses.iter().copied().zip(ids);
    let mut next = found.next();
    let mut rows = Vec::with_capacity(entries.len());
    for (at, (sha, path)) in entries.iter().enumerate() {
        let id = if !semantic(path) {
            sha.clone()
        } else if next.as_ref().is_some_and(|(i, _)| *i == at) {
            let id = next.take().map_or_else(String::new, |(_, id)| id);
            next = found.next();
            id
        } else {
            cache.kept(sha).unwrap_or_default().to_owned()
        };
        rows.push(format!("{id} {path}"));
    }
    rows.sort_unstable();
    Ok(sha256::hex(rows.join("\n").as_bytes()))
}

// The directories of `dirs`, sorted, but for that of a project with no data folder, which git refuses as a path outside the repository.
fn prefixes<'a>(dirs: &[Engine]) -> Vec<&'a str> {
    let mut all: Vec<&str> = dirs.iter().map(|(p, _)| *p).collect();
    all.retain(|p| *p != "/");
    all.sort_unstable();
    all
}

// The engine key of a tree or commit: a hash over the content ids of its engine paths, taken without a checkout. Only the engine
// directories are listed, because the whole repository is tens of thousands of entries and the cohort log keys dozens of commits a push.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn engine_key(root: &Path, tree: &str) -> Result<String, String> {
    let mut args = vec!["ls-tree", "-r", tree, "--"];
    args.extend(prefixes(&*ENGINE_DIRS));
    let listed = git(root, &args)?;
    let entries: Vec<(String, String)> = listed
        .lines()
        .filter_map(|line| {
            let (head, path) = line.split_once('\t')?;
            let sha = head.split_whitespace().nth(2)?;
            is_engine(path).then(|| (sha.to_owned(), path.to_owned()))
        })
        .collect();
    key_from_ids(root, &entries, |misses| {
        let shas: Vec<String> = misses.iter().map(|&i| entries[i].0.clone()).collect();
        cat_blobs(root, &shas)?
            .into_iter()
            .map(|b| b.ok_or(String::from("git cat-file lost a blob")))
            .collect()
    })
}

// [`engine_key`] for the working tree: the engine files as they stand, tracked or not, but for those git ignores, so that a run before
// a commit has the key the commit will have. The index holds the blob id of every unchanged file, so only the files that differ from
// it are hashed (15 ms against 270 ms).
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn engine_key_worktree(root: &Path) -> Result<String, String> {
    worktree_key(root, &[], &is_engine)
}

// [`engine_key_worktree`] over the files under `pathspecs` (all of them when none is given) that `keep` takes: the key of what one tool
// reads, so that its kept result goes stale only with that, as the work-budget review's counts do. `keep` is a `dyn` and not generic so
// that the function is compiled once and its line coverage is not counted apart for each caller.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn worktree_key(
    root: &Path,
    pathspecs: &[&str],
    keep: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    let mut args = vec!["ls-files", "-co", "--exclude-standard", "--"];
    args.extend(pathspecs);
    let listed = git(root, &args)?;
    let mut paths: Vec<&str> = listed
        .lines()
        .filter(|p| !p.trim().is_empty() && keep(p) && root.join(p).is_file())
        .collect();
    paths.sort_unstable();
    if paths.is_empty() {
        return Ok(sha256::hex(b""));
    }
    // asked over `pathspecs`, never over `paths`: git tries each path it is given on every file of the index, which for the engine's 4,826
    // paths took 4.1 s of processor time, and the whole index 0.07 s (S1176, 2026-12-26)
    let under = |head: &[&'static str]| {
        let mut args: Vec<&str> = head.to_vec();
        args.extend(pathspecs);
        args
    };
    let staged_text = git(root, &under(&["ls-files", "-s", "--"]))?;
    let mut ids: std::collections::HashMap<String, String> = staged_text
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let sha = words.nth(1)?;
            Some((words.nth(1)?.to_owned(), sha.to_owned()))
        })
        .collect();
    let changed_text = git(root, &under(&["diff", "--name-only", "--"]))?;
    let changed: std::collections::HashSet<&str> = changed_text.lines().collect();
    let fresh: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|p| changed.contains(p) || !ids.contains_key(*p))
        .collect();
    if !fresh.is_empty() {
        let out = git_fed(
            root,
            &["hash-object", "--stdin-paths"],
            format!("{}\n", fresh.join("\n")),
        )?;
        let text = String::from_utf8_lossy(&out).into_owned();
        let shas: Vec<&str> = text.split_whitespace().collect();
        ids.extend(
            fresh
                .iter()
                .zip(shas)
                .map(|(p, s)| ((*p).to_owned(), s.to_owned())),
        );
    }
    let entries: Vec<(String, String)> = paths
        .iter()
        .map(|p| (ids[*p].clone(), (*p).to_owned()))
        .collect();
    key_from_ids(root, &entries, |misses| {
        misses
            .iter()
            .map(|&i| stated(std::fs::read(root.join(&entries[i].1)), &entries[i].1))
            .collect()
    })
}

// The engine paths of a newline-separated list.
fn engine_paths(paths: &mut dyn Read) -> Result<String, String> {
    let mut text = String::new();
    stated(paths.read_to_string(&mut text), "reading the paths")?;
    let mut out = String::new();
    for path in text.lines().filter(|p| is_engine(p)) {
        let _ = writeln!(out, "{path}");
    }
    Ok(out)
}

// `karo-gate delta compute [base] | key [tree|worktree] | engine-paths` (the paths on stdin; the engine ones back).
pub fn cli(args: &[String], root: &Path, stdin: &mut dyn Read) -> crate::Reply {
    let second = args.get(1).map(String::as_str);
    let answer =
        match args.first().map(String::as_str) {
            Some("compute") => compute(
                root,
                second.unwrap_or_else(|| karo_gate_core::delta_base::against(root)),
            ),
            Some("key") if second == Some("worktree") => {
                engine_key_worktree(root).map(|k| format!("{k}\n"))
            }
            Some("key") => engine_key(root, second.unwrap_or("HEAD")).map(|k| format!("{k}\n")),
            Some("engine-paths") => engine_paths(stdin),
            _ => return crate::Reply {
                stdout: String::new(),
                stderr:
                    "usage: karo-gate delta compute [base] | key [tree|worktree] | engine-paths\n"
                        .to_owned(),
                code: 2,
            },
        };
    match answer {
        Ok(stdout) => crate::Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(why) => crate::Reply {
            stdout: String::new(),
            stderr: format!("karo-gate delta: {why}\n"),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
