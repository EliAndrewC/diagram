//! `l7r-gate builder-tree layout move park` and `layout restore park` (`make layout-move STEP=park`, `make layout-restore STEP=park`)
//! and `make layout-check STEP=park`'s list (feature 463 T120, step 6's unit M3a; step 12's unit V3 counts the move its job (1); plan
//! D6, D8): THE SESSION CLONE PARKED, and its inverse on the same world. Not `builder_tree/park.rs`, the pool's own.
//!
//! The clone is the one the cutover moved out of: the `clone` of the last cutover `layout` line on the checkout's lane log (the log
//! the cutover moved there, as T119's restore reads it), or, run from the clone, its own. [`grounds`] are step 12's precondition:
//! the command run from a tree of the main checkout (the park removes the clone, so the clone is no place to run it from); the
//! clone named; not parked already; the cutover's parked-pending marker in the clone; the clone's tree and each old worktree of it
//! clean (`git status --porcelain`), a tree gone from disk named for `git worktree prune`; and every commit tip of the clone - each
//! ref, each entry of its stash list (T189) and each worktree's HEAD - reachable from a ref of the main checkout (`git rev-list --not --glob=refs/*`, its remote-tracking
//! refs standing for `origin` as last fetched). A clone of `.clones/` other than this one is no ground: one the GM has not ruled on
//! is left standing (D8) and the list says so; parking the pages clone and the rest are step 12's run, V3's jobs (2) and (3).
//!
//! THE MOVE refuses, nothing written, while any ground does not stand (the form of the other steps' refusals); else, under the pool's
//! lock of the checkout's common directory: (1) the park's record written, `<checkout>/.worktrees/.parked/<clone>.json` - the clone,
//! the parked `.git`, each old tree's path, commit and branch - before anything is removed, so a move stopped part way is restored
//! from it; (2) each old worktree removed from the clone, `git worktree remove` unforced (clean by the grounds), its build cache left
//! to the sweep's dead-tree rule (V3's job (2)); (3) the clone's `.git` renamed to `<checkout>/.worktrees/.parked/<clone>.git`; (4) the
//! clone's directory removed; (5) one `layout` line on the checkout's lane log. A step that fails stops the move there, said on the
//! `layout` line, and the reply names the restore.
//!
//! THE RESTORE (step 12's rollback) reads the record. It is refused, nothing written, where there is no record, where neither the
//! clone's `.git` nor the parked one stands, where the parked `.git` is to go back and the clone's path stands not empty, or where a
//! tree's path stands and is no worktree of the clone. Else, under the same lock: the parked `.git` renamed back to `<clone>/.git` and
//! its files checked out at its HEAD (`git reset --hard`, the index it kept); each old tree made again at its commit (`git worktree
//! add`, on its branch where it held one and the branch stands, else detached), a tree that stands already left; each one's build
//! cache counted warm or COLD (cold caches, counted: step 12's rollback); the record removed; one `layout` line. A clone restored
//! whose `.git` still stands or a tree still standing is left, so a restore after a move stopped part way finishes it. Step 11 not
//! yet run (steps 12 and 13 run before it since 2026-12-05), the tools still read the old shape: step 8's restore follows directly -
//! said, not done.
//!
//! AFTER STEP 13 (463 T194): step 13 deletes the parked `.git`, the record and `.parked/` by hand, writing no line. Where the park's
//! last `layout` line is a move that did not stop and none of the three stands, the check reads the park done and deleted - one NOT,
//! so the move still refuses - and lists no action, and the restore refuses saying so, in place of reading as if the park never ran.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::layout::{PARKED_PENDING, WORKTREES};
use l7r_shared::{builder_pool, lane_log};
use serde_json::{json, Value};

use super::super::{lock, refused, Env, Pool};
use super::trees::common_of;
use super::{canonical, git_in, short, Ground, World};
use crate::reply;

/// The directory under `.worktrees/` the parked repositories stand in (step 12: `/diagram/.worktrees/.parked/<clone>.git`).
pub(crate) const PARKED: &str = ".parked";

/// An old worktree of the clone: its path, its HEAD, its branch (`refs/heads/<name>`) where it holds one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Old {
    tree: PathBuf,
    head: String,
    branch: Option<String>,
}

/// The park's world: the checkout's common directory, the clone, where its `.git` is parked and the record.
struct Park {
    dest: PathBuf,
    clone: PathBuf,
    parked: PathBuf,
    record: PathBuf,
}

impl Park {
    fn of(w: &World, clone: PathBuf) -> Self {
        let name = clone
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let dir = w.checkout.join(WORKTREES).join(PARKED);
        Self {
            dest: common_of(w),
            parked: dir.join(format!("{name}.git")),
            record: dir.join(format!("{name}.json")),
            clone,
        }
    }

    fn git_dir(&self) -> PathBuf {
        self.clone.join(".git")
    }
}

/// The clone the cutover moved out of, and whether this run stands in it (the module's doc); the refusal's text where none is named.
fn clone_of(w: &World) -> Result<(PathBuf, bool), String> {
    let dest = common_of(w);
    if canonical(&dest) != canonical(&w.common) {
        return Ok((w.common.parent().unwrap_or(&w.common).to_path_buf(), true));
    }
    let log = lane_log::write::path(&dest);
    lane_log::lines_of(&log)
        .iter()
        .rev()
        .find(|l| l["event"] == "layout" && l["verb"] == "move" && l["step"] == "cutover")
        .and_then(|l| l["clone"].as_str())
        .map(|c| (PathBuf::from(c), false))
        .ok_or_else(|| {
            format!(
                "the checkout's lane log, {}, names no cutover's clone",
                log.display()
            )
        })
}

/// The worktrees `git --git-dir <git> worktree list` names, the first (the clone's own) apart: (the clone's HEAD, the old trees).
fn listed(w: &World, git: &Path) -> (Option<String>, Vec<Old>) {
    let text = git_in(
        &w.checkout,
        &[
            "--git-dir",
            &git.to_string_lossy(),
            "worktree",
            "list",
            "--porcelain",
        ],
    )
    .unwrap_or_default();
    let mut all: Vec<Old> = Vec::new();
    for block in text.split("\n\n").filter(|b| !b.trim().is_empty()) {
        let field = |k: &str| {
            block
                .lines()
                .find_map(|l| l.strip_prefix(k))
                .map(str::to_owned)
        };
        all.push(Old {
            tree: PathBuf::from(field("worktree ").unwrap_or_default()),
            head: field("HEAD ").unwrap_or_default(),
            branch: field("branch "),
        });
    }
    let own = (!all.is_empty()).then(|| all.remove(0).head);
    (own, all)
}

/// Every commit tip of the clone - each ref, each entry of its stash list (its reflog: `refs/stash` names only the top, 463 T189)
/// and each worktree's HEAD - by commit, with the names that point at it.
fn tips(w: &World, park: &Park, own: Option<&str>, olds: &[Old]) -> Vec<(String, Vec<String>)> {
    let git = park.git_dir().to_string_lossy().into_owned();
    let refs = git_in(
        &w.checkout,
        &[
            "--git-dir",
            &git,
            "for-each-ref",
            "--format=%(objecttype)|%(objectname)|%(*objectname)|%(refname)",
        ],
    )
    .unwrap_or_default();
    let mut pairs: Vec<(String, String)> = refs
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.splitn(4, '|').collect();
            match f.as_slice() {
                ["commit", sha, _, name] => Some(((*sha).to_owned(), (*name).to_owned())),
                ["tag", _, sha, name] if !sha.is_empty() => {
                    Some(((*sha).to_owned(), (*name).to_owned()))
                }
                _ => None,
            }
        })
        .collect();
    let stashes = git_in(
        &w.checkout,
        &[
            "--git-dir",
            &git,
            "log",
            "-g",
            "--format=%H|%gd",
            "refs/stash",
            "--",
        ],
    )
    .unwrap_or_default();
    pairs.extend(stashes.lines().filter_map(|l| {
        l.split_once('|')
            .map(|(sha, name)| (sha.to_owned(), name.to_owned()))
    }));
    pairs.extend(own.map(|h| (h.to_owned(), format!("HEAD of {}", park.clone.display()))));
    pairs.extend(
        olds.iter()
            .map(|o| (o.head.clone(), format!("HEAD of {}", o.tree.display()))),
    );
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for (sha, name) in pairs.into_iter().filter(|(s, _)| !s.is_empty()) {
        match out.iter_mut().find(|(s, _)| *s == sha) {
            Some((_, names)) => names.push(name),
            None => out.push((sha, vec![name])),
        }
    }
    out
}

/// `shas` reached from no ref of the checkout: one `rev-list` over them all, then one a commit only where that finds any.
fn unreached<'a>(w: &World, tips: &'a [(String, Vec<String>)]) -> Vec<&'a (String, Vec<String>)> {
    let none = |shas: &[&str]| {
        let mut args = vec!["rev-list", "--count"];
        args.extend(shas);
        args.extend(["--not", "--glob=refs/*"]);
        w.git(&args).is_some_and(|n| n.trim() == "0")
    };
    let all: Vec<&str> = tips.iter().map(|(s, _)| s.as_str()).collect();
    if all.is_empty() || none(&all) {
        return Vec::new();
    }
    tips.iter().filter(|(s, _)| !none(&[s.as_str()])).collect()
}

/// THE PARK DONE AND DELETED (463 T194): the time of the park's last `layout` line on the checkout's lane log where that line is a
/// move that did not stop and neither the clone, its parked `.git` nor its record stands - step 13 deleted the park by hand, no
/// command writing a line for it, so this is the one shape the world is left in.
fn deleted(park: &Park) -> Option<String> {
    if park.clone.exists() || park.parked.exists() || park.record.exists() {
        return None;
    }
    let log = lane_log::lines_of(&lane_log::write::path(&park.dest));
    let last = log.iter().rev().find(|l| {
        l["event"] == "layout"
            && l["step"] == "park"
            && l["clone"].as_str().map(PathBuf::from).as_deref() == Some(park.clone.as_path())
    })?;
    (last["verb"] == "move" && last["failed"].is_null())
        .then(|| last["utc"].as_str().unwrap_or_default().to_owned())
}

/// The words a deleted park is read by (463 T194): the check's, the move's refusal and the restore's.
const DELETED: &str = "step 12 is done and step 13 deleted its park";

/// `n` thing`s`.
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// EVERY PRECONDITION of the park, in order (the module's doc).
pub(crate) fn grounds(w: &World) -> Vec<Ground> {
    let mut out = Vec::new();
    let (clone, from_clone) = match clone_of(w) {
        Ok(c) => c,
        Err(why) => {
            out.push(Ground::ok(format!(
                "run from a tree of the main checkout {}",
                w.checkout.display()
            )));
            out.push(Ground::not(
                why,
                "make layout-move STEP=cutover (463 step 8) first".to_owned(),
            ));
            return out;
        }
    };
    let park = Park::of(w, clone);
    out.push(if from_clone {
        Ground::not(
            format!(
                "this tree's common directory is the clone's ({})",
                w.common.display()
            ),
            format!(
                "run it from the coordinator's tree, {}: the park removes the clone",
                w.tree(builder_pool::COORDINATOR).display()
            ),
        )
    } else {
        Ground::ok(format!(
            "run from a tree of the main checkout {}",
            w.checkout.display()
        ))
    });
    out.push(Ground::ok(format!(
        "the cutover's clone is {}",
        park.clone.display()
    )));
    if park.parked.exists() || park.record.exists() {
        out.push(Ground::not(
            format!(
                "the clone is parked already ({}, its record {})",
                park.parked.display(),
                park.record.display()
            ),
            "make layout-restore STEP=park undoes it before it runs again".to_owned(),
        ));
        return out;
    }
    if let Some(at) = deleted(&park) {
        out.push(Ground::not(
            format!(
                "the park ran (its `layout` line of {at}) and step 13 deleted it: neither the clone {}, its parked .git nor its record stands",
                park.clone.display()
            ),
            format!("nothing to run - {DELETED} (migration.md, Step 13's deletion); the step retires with step 11's R0"),
        ));
        return out;
    }
    out.push(Ground::ok(format!(
        "the clone is not parked yet: {} is free",
        park.parked.display()
    )));
    out.push(if park.git_dir().join(PARKED_PENDING).is_file() {
        Ground::ok(format!(
            "the clone is marked parked-pending ({PARKED_PENDING}): the cutover has run"
        ))
    } else {
        Ground::not(
            format!(
                "the clone is not marked parked-pending: {} holds no {PARKED_PENDING}",
                park.git_dir().display()
            ),
            "make layout-move STEP=cutover (463 step 8) first".to_owned(),
        )
    });
    let (own, olds) = listed(w, &park.git_dir());
    out.extend(clean_grounds(&park, &olds));
    let tips = tips(w, &park, own.as_deref(), &olds);
    let lost = unreached(w, &tips);
    out.push(if lost.is_empty() {
        Ground::ok(format!(
            "every commit of the clone and its old trees is reachable from a ref of {} ({} tips)",
            w.checkout.display(),
            tips.len()
        ))
    } else {
        let each: Vec<String> = lost.iter().map(|(s, n)| format!("{} ({})", short(s), n.join(", "))).collect();
        Ground::not(
            format!(
                "{} of the clone {} reachable from no ref of {} or its origin: {}",
                plural(lost.len(), "commit tip", "commit tips"),
                if lost.len() == 1 { "is" } else { "are" },
                w.checkout.display(),
                each.join("; ")
            ),
            "push or carry it to a ref of the main checkout first - the park keeps the clone's work nowhere else".to_owned(),
        )
    });
    out
}

/// The trees the park removes: the clone's and each old one's, each on disk and clean - one ground where all are, else one each.
fn clean_grounds(park: &Park, olds: &[Old]) -> Vec<Ground> {
    let mut unclean = Vec::new();
    for at in std::iter::once(&park.clone).chain(olds.iter().map(|o| &o.tree)) {
        if !at.exists() {
            unclean.push(Ground::not(
                format!("the old tree {} is gone from disk", at.display()),
                format!(
                    "git -C {} worktree prune (its commit is checked below)",
                    park.clone.display()
                ),
            ));
            continue;
        }
        match git_in(at, &["status", "--porcelain"]) {
            Some(s) if s.trim().is_empty() => {}
            Some(s) => unclean.push(Ground::not(
                format!(
                    "{} holds {} (git status --porcelain)",
                    at.display(),
                    plural(s.lines().count(), "uncommitted path", "uncommitted paths")
                ),
                "commit and hand it in, or move it aside - the park removes the tree".to_owned(),
            )),
            None => unclean.push(Ground::not(
                format!("git status could not read {}", at.display()),
                "find why - the park removes only a tree it can read clean".to_owned(),
            )),
        }
    }
    if unclean.is_empty() {
        unclean.push(Ground::ok(format!(
            "the clone's tree and its {} are clean",
            plural(olds.len(), "old tree", "old trees")
        )));
    }
    unclean
}

/// EVERY ACTION the park would take, in order (the module's doc).
pub(crate) fn actions(w: &World) -> Vec<String> {
    let Ok((clone, _)) = clone_of(w) else {
        return vec!["nothing: no clone is named to park".to_owned()];
    };
    let park = Park::of(w, clone);
    if deleted(&park).is_some() {
        return vec![format!("nothing: {DELETED}")];
    }
    let (_, olds) = listed(w, &park.git_dir());
    let mut out = vec![format!(
        "write the park's record {}: the clone and each old tree's commit, which make layout-restore STEP=park reads",
        park.record.display()
    )];
    for o in &olds {
        out.push(format!(
            "git -C {} worktree remove {} (at {}); its build cache {} left to the sweep (step 12's job (2))",
            park.clone.display(),
            o.tree.display(),
            short(&o.head),
            w.cache.join(o.tree.file_name().unwrap_or_default()).display()
        ));
    }
    out.push(format!(
        "move {} to {}",
        park.git_dir().display(),
        park.parked.display()
    ));
    out.push(format!(
        "remove the clone's directory {}",
        park.clone.display()
    ));
    let clones = w.checkout.join(l7r_shared::layout::CLONES);
    let mut others: Vec<PathBuf> = std::fs::read_dir(&clones)
        .map(|d| {
            d.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    others.sort();
    for p in others.iter().filter(|p| {
        canonical(p) != canonical(&park.clone)
            && !olds.iter().any(|o| canonical(&o.tree) == canonical(p))
    }) {
        out.push(format!("{} left standing - another clone is step 12's run to park or the GM's to rule on (D8), not this unit's", p.display()));
    }
    out.push(format!(
        "write a `layout` line on the lane's log, {}",
        lane_log::write::path(&park.dest).display()
    ));
    out
}

/// The `layout` line on the checkout's lane log, and the line saying so.
fn logged(park: &Park, env: &Env, verb: &str, line: &Value) -> String {
    let mut fields =
        json!({"verb": verb, "step": "park", "clone": park.clone, "parked": park.parked});
    if let (Some(f), Some(more)) = (fields.as_object_mut(), line.as_object()) {
        f.extend(more.clone());
    }
    match lane_log::write::append(&park.dest, &env.now, "layout", &fields) {
        Ok(()) => format!(
            "a `layout` line written on the lane's log, {}",
            lane_log::write::path(&park.dest).display()
        ),
        Err(e) => format!("the `layout` line could NOT be written: {e}"),
    }
}

/// `path`'s parent made and `text` written to it.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let made = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    made.and_then(|()| std::fs::write(path, text))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `git -C <dir> <args>`, its stderr the error where it did not exit 0; a git that did not start said by the crate's one
/// [`crate::unstarted`] (no test can fail a start - lane-96's coverage, 463 T134).
fn git_ok(dir: &Path, args: &[&str]) -> Result<(), String> {
    let o = crate::unstarted(
        crate::git_out(dir, args),
        &format!("git {}: git did not start: ", args.join(" ")),
    )?;
    if o.status.success() {
        return Ok(());
    }
    Err(format!(
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&o.stderr).trim()
    ))
}

/// The move's steps, each said in `done` (the module's doc).
fn park_steps(
    w: &World,
    park: &Park,
    env: &Env,
    olds: &[Old],
    done: &mut Vec<String>,
) -> Result<(), String> {
    let trees: Vec<Value> = olds
        .iter()
        .map(|o| json!({"tree": o.tree, "head": o.head, "branch": o.branch}))
        .collect();
    let record = json!({"since": env.now, "checkout": w.checkout, "clone": park.clone, "parked": park.parked, "trees": trees});
    write(&park.record, &format!("{record}\n"))?;
    done.push(format!("wrote the park's record {}", park.record.display()));
    for o in olds {
        git_ok(
            &park.clone,
            &["worktree", "remove", &o.tree.to_string_lossy()],
        )?;
        done.push(format!(
            "removed the old tree {} (at {})",
            o.tree.display(),
            short(&o.head)
        ));
    }
    std::fs::rename(park.git_dir(), &park.parked).map_err(|e| {
        format!(
            "{} to {}: {e}",
            park.git_dir().display(),
            park.parked.display()
        )
    })?;
    done.push(format!(
        "moved {} to {}",
        park.git_dir().display(),
        park.parked.display()
    ));
    std::fs::remove_dir_all(&park.clone).map_err(|e| format!("{}: {e}", park.clone.display()))?;
    done.push(format!(
        "removed the clone's directory {}",
        park.clone.display()
    ));
    Ok(())
}

/// `layout move park` (the module's doc).
pub(crate) fn r#move(p: &Pool, env: &Env) -> Reply {
    let w = World::of(p, env);
    let not: Vec<_> = grounds(&w)
        .into_iter()
        .filter_map(|g| g.fix.map(|f| (g.said, f)))
        .collect();
    let (true, Ok((clone, _))) = (not.is_empty(), clone_of(&w)) else {
        let mut said = format!(
            "layout-move: refused - nothing written: step park (463 step 12) waits on {} (make layout-check STEP=park lists them all):\n",
            plural(not.len(), "precondition", "preconditions")
        );
        for (g, fix) in &not {
            let _ = writeln!(said, "  - {g} - {fix}");
        }
        return refused(said);
    };
    let park = Park::of(&w, clone);
    let (_, olds) = listed(&w, &park.git_dir());
    let turn = lock(&park.dest, env.lock_tries);
    let mut done = Vec::new();
    let failed = park_steps(&w, &park, env, &olds, &mut done).err();
    drop(turn);
    let mut out = String::new();
    for d in &done {
        let _ = writeln!(out, "layout-move: {d}");
    }
    let _ = writeln!(
        out,
        "layout-move: {}",
        logged(
            &park,
            env,
            "move",
            &json!({"checkout": w.checkout, "done": done, "failed": failed})
        )
    );
    match failed {
        Some(f) => reply(
            out,
            format!("layout-move: STOPPED - {f}; what was done is named above and on the `layout` line - make layout-restore STEP=park undoes it, or fix the cause and restore, then move again\n"),
            1,
        ),
        None => reply(out, String::new(), 0),
    }
}

/// The record's old trees.
fn recorded(record: &Value) -> Vec<Old> {
    record["trees"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| Old {
            tree: PathBuf::from(t["tree"].as_str().unwrap_or_default()),
            head: t["head"].as_str().unwrap_or_default().to_owned(),
            branch: t["branch"].as_str().map(str::to_owned),
        })
        .collect()
}

/// WHAT HOLDS THE RESTORE: each ground that does not stand (the module's doc).
fn restore_grounds(w: &World, park: &Park, olds: &[Old]) -> Vec<String> {
    let mut held = Vec::new();
    let back = !park.git_dir().exists();
    if back && !park.parked.is_dir() {
        held.push(format!(
            "neither {} nor the parked {} stands - nothing to put back",
            park.git_dir().display(),
            park.parked.display()
        ));
        return held;
    }
    let occupied = std::fs::read_dir(&park.clone).is_ok_and(|mut d| d.next().is_some());
    if back && occupied {
        held.push(format!(
            "{} stands and is not empty - move it aside, the parked .git goes back there",
            park.clone.display()
        ));
    }
    let git = if back {
        park.parked.clone()
    } else {
        park.git_dir()
    };
    let (_, standing) = listed(w, &git);
    for o in olds.iter().filter(|o| {
        o.tree.exists()
            && !standing
                .iter()
                .any(|s| canonical(&s.tree) == canonical(&o.tree))
    }) {
        held.push(format!("{} stands and is no tree of the clone - move it aside, the old tree is made again there", o.tree.display()));
    }
    held
}

/// The restore's steps, each said in `done` (the module's doc); the old trees made again and how many of their caches are cold.
fn restore_steps(
    w: &World,
    park: &Park,
    env: &Env,
    olds: &[Old],
    done: &mut Vec<String>,
) -> Result<(usize, usize), String> {
    if park.git_dir().exists() {
        done.push(format!(
            "{} stands - left as it is",
            park.git_dir().display()
        ));
    } else {
        std::fs::create_dir_all(&park.clone)
            .map_err(|e| format!("{}: {e}", park.clone.display()))?;
        std::fs::rename(&park.parked, park.git_dir()).map_err(|e| {
            format!(
                "{} to {}: {e}",
                park.parked.display(),
                park.git_dir().display()
            )
        })?;
        git_ok(&park.clone, &["reset", "-q", "--hard"])?;
        let head = git_in(&park.clone, &["rev-parse", "HEAD"]).unwrap_or_default();
        done.push(format!(
            "put the parked {} back at {} and checked its files out at its HEAD ({})",
            park.parked.display(),
            park.git_dir().display(),
            short(head.trim())
        ));
    }
    let (_, standing) = listed(w, &park.git_dir());
    let (mut made, mut cold) = (0, 0);
    for o in olds {
        if standing
            .iter()
            .any(|s| canonical(&s.tree) == canonical(&o.tree))
        {
            done.push(format!(
                "{} is a tree of the clone already - left as it is",
                o.tree.display()
            ));
            continue;
        }
        let path = o.tree.to_string_lossy().into_owned();
        let branch = o
            .branch
            .as_deref()
            .map(|b| b.trim_start_matches("refs/heads/"))
            .filter(|b| {
                git_in(
                    &park.clone,
                    &["rev-parse", "--verify", "-q", &format!("refs/heads/{b}")],
                )
                .is_some()
            });
        match branch {
            Some(b) => git_ok(&park.clone, &["worktree", "add", "-q", &path, b])?,
            None => git_ok(
                &park.clone,
                &["worktree", "add", "-q", "--detach", &path, &o.head],
            )?,
        }
        let cache = builder_pool::cache(&env.cache, &o.tree);
        let warm = cache.is_dir();
        made += 1;
        cold += usize::from(!warm);
        done.push(format!(
            "{} made again at {} ({}); its build cache {}, {}",
            o.tree.display(),
            short(&o.head),
            branch.map_or_else(|| "detached".to_owned(), |b| format!("on {b}")),
            if warm { "warm" } else { "cold" },
            cache.display()
        ));
    }
    std::fs::remove_file(&park.record).map_err(|e| format!("{}: {e}", park.record.display()))?;
    let _ = std::fs::remove_dir(park.record.parent().unwrap_or(&park.record));
    done.push(format!(
        "removed the park's record {}",
        park.record.display()
    ));
    Ok((made, cold))
}

/// `layout restore park` (the module's doc).
pub(crate) fn restore(p: &Pool, env: &Env) -> Reply {
    let w = World::of(p, env);
    let clone = match clone_of(&w) {
        Ok((c, _)) => c,
        Err(why) => {
            return refused(format!(
                "layout-restore: refused - nothing written: {why} - nothing was parked\n"
            ))
        }
    };
    let park = Park::of(&w, clone);
    if deleted(&park).is_some() {
        return refused(format!(
            "layout-restore: refused - nothing written: the park ran and step 13 deleted it - {DELETED}; nothing stands to put back, and a clone of origin holds every commit its grounds read\n"
        ));
    }
    let Some(record) = std::fs::read_to_string(&park.record)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return refused(format!(
            "layout-restore: refused - nothing written: the park has not run - {} holds no record of it\n",
            park.record.display()
        ));
    };
    let olds = recorded(&record);
    let held = restore_grounds(&w, &park, &olds);
    if !held.is_empty() {
        let mut said = format!(
            "layout-restore: refused - nothing written: {} hold{} step park's restore:\n",
            plural(held.len(), "ground", "grounds"),
            if held.len() == 1 { "s" } else { "" }
        );
        for h in &held {
            let _ = writeln!(said, "  - {h}");
        }
        return refused(said);
    }
    let turn = lock(&park.dest, env.lock_tries);
    let mut done = Vec::new();
    let ran = restore_steps(&w, &park, env, &olds, &mut done);
    drop(turn);
    let mut out = String::new();
    for d in &done {
        let _ = writeln!(out, "layout-restore: {d}");
    }
    let failed = ran.as_ref().err().cloned();
    if let Ok((made, cold)) = ran {
        let _ = writeln!(
            out,
            "layout-restore: {} made again: {cold} of {} build caches cold",
            plural(made, "old tree", "old trees"),
            if made == 1 { "its" } else { "their" }
        );
        out.push_str("layout-restore: the clone stands again; step 11 not yet run, the tools still read the old shape: make layout-restore STEP=cutover follows directly\n");
    }
    let _ = writeln!(
        out,
        "layout-restore: {}",
        logged(
            &park,
            env,
            "restore",
            &json!({"done": done, "failed": failed})
        )
    );
    match failed {
        Some(f) => reply(
            out,
            format!("layout-restore: STOPPED - {f}; what was done is named above and on the `layout` line - fix the cause and run make layout-restore STEP=park again\n"),
            1,
        ),
        None => reply(out, String::new(), 0),
    }
}

#[cfg(test)]
mod tests;
