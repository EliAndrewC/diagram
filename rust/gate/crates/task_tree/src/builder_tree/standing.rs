// The pool's standing commands: `list` (`make builder-trees`), `drop` (`make builder-tree-drop`), `adopt` (`make
// builder-tree-adopt`) and `lane` (the lane's tree at a batch's start). Each reads the registry whole and none hands a tree out;
// `take` and `release` are in the parent module.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;
use l7r_records::features::marks;

use super::{
    builders, check, held, lane_path, lock, note, refused, reserved, save, some, text, Env, Pool,
    RESERVED,
};
use crate::{git, reply};

// The roles of the trees the tools make and own, in the words of `l7r_base::layout::Layout::role_tree`. No builder's task adopts
// one; the lane's tree, `land`, is adopted as the lane's.
const TOOLS_ROLES: [&str; 6] = builder_pool::ROLES;

// The size of a tree's build cache as `du -sh` says it, `none` where there is none.
fn cache_size(cache: &Path) -> String {
    if !cache.is_dir() {
        return "none".to_owned();
    }
    let out = Command::new("du").arg("-sh").arg(cache).output();
    size_word(&out.map(|o| text(&o.stdout)).unwrap_or_default())
}

// The first word of `du`'s line, `?` where it printed none.
pub(super) fn size_word(line: &str) -> String {
    line.split_whitespace().next().unwrap_or("?").to_owned()
}

pub(super) fn list(p: &Pool, env: &Env) -> Reply {
    let trees = builder_pool::read_all(&p.common);
    let lane = match (trees.iter().any(Tree::lane), trees.iter().any(Tree::check)) {
        (true, true) => ", and the lane's and the correctness tier's trees",
        (true, false) => ", and the lane's tree",
        (false, true) => ", and the correctness tier's tree",
        (false, false) => "",
    };
    let mut out = format!(
        "builder-trees: {} of {} (the cap, L7R_BUILDER_POOL){lane}, of {}\n",
        builders(&trees),
        env.cap,
        p.clone.display()
    );
    for t in &trees {
        let gone = if t.tree.is_dir() {
            ""
        } else {
            "  GONE from disk"
        };
        let _ = writeln!(
            out,
            "  {}  {}  since {}  cache {}{gone}{}",
            t.tree.display(),
            t.holder(),
            t.since,
            cache_size(&builder_pool::cache(&env.cache, &t.tree)),
            super::pushed::landed_line(p, t)
        );
    }
    out.push_str(&crate::dones::listed(p, env));
    reply(out, String::new(), 0)
}

// The registered tree that `arg` names, by its path or by its bare name (`b9`).
fn find(trees: &[Tree], arg: &str) -> Option<usize> {
    trees.iter().position(|t| {
        marks::same_tree(&t.tree, Path::new(arg)) || t.tree.file_name().is_some_and(|n| n == arg)
    })
}

// What goes with a pool tree git has removed: git's record of it, its build cache (the path returned) and a `drop` line of the
// pool's log saying `why`. Its registry entry is the caller's to take out.
pub(super) fn forget(p: &Pool, env: &Env, tree: &Path, why: &str) -> PathBuf {
    git(&p.clone, &["worktree", "prune"]);
    let cache = builder_pool::cache(&env.cache, tree);
    let _ = std::fs::remove_dir_all(&cache);
    note(p, env, "drop", tree, why);
    cache
}

// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
// PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
pub(super) fn drop_tree(p: &Pool, arg: &str, env: &Env) -> Reply {
    if !l7r_base::escape::enough(&env.reason) {
        return refused("builder-tree-drop: REASON needs two words or more: the tree's build cache goes with it, and the next tree made is cold\n".to_owned());
    }
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    let Some(i) = find(&trees, arg) else {
        return refused(format!(
            "builder-tree-drop: {arg} is not a pool tree (make builder-trees lists them)\n"
        ));
    };
    if trees[i].check() {
        if let Some(why) = check::busy(&p.common) {
            return refused(format!(
                "builder-tree-drop: {arg} is the correctness tier's tree and {why} first\n"
            ));
        }
    } else if trees[i].lane() {
        if let Some(why) = lane_busy(&p.common) {
            return refused(format!(
                "builder-tree-drop: {arg} is the lane's tree and {why} first\n"
            ));
        }
    } else if !trees[i].free() {
        return refused(format!(
            "builder-tree-drop: {arg} is held by {} - make builder-tree-release T={} first\n",
            trees[i].holder(),
            trees[i].tasks.join(",")
        ));
    }
    let tree = trees.remove(i).tree;
    let lost = if tree.is_dir() {
        held(&tree, &p.head)
    } else {
        Vec::new()
    };
    let tree_text = tree.to_string_lossy().into_owned();
    git(&p.clone, &["worktree", "remove", "--force", &tree_text]);
    let cache = forget(p, env, &tree, &env.reason);
    let mut said = format!(
        "builder-tree-drop: {tree_text} and its build cache {} are removed ({})\n",
        cache.display(),
        env.reason
    );
    if !lost.is_empty() {
        let _ = writeln!(
            said,
            "builder-tree-drop: uncommitted work went with it: {}",
            some(&lost)
        );
    }
    let failed = save(p, &trees);
    let code = i32::from(!failed.is_empty());
    reply(said, failed, code)
}

// Why the lane's tree may not go yet, None when it may: the lane's runner lives (it holds `l7r-lane/lane.lock`), its supervisor
// is restarting it, or a batch of `l7r-lane/lane.jsonl` is open. A batch opens with its `batch` line and is ended by a `landed`
// or a `stop` line that names it, unless that `stop` is marked open or a later line of the batch's work follows. The runner's own
// `stop` names no batch, which is then resumed at the next start.
//
// This is a reading of its own, narrower than `l7r_lane::lane_log::batches`: after a `stop`, only a `carry`, `eject`, `run`,
// `attribute` or `push` line opens the batch again.
fn lane_busy(common: &Path) -> Option<String> {
    let dir = common.join("l7r-lane");
    // the shared probe releases the lock it took with `flock -u`. One that only closed its file could leave the lock held by a
    // copy of the descriptor in a child that another thread had forked, and the next probe would read a runner
    if l7r_lane::lane_wake::runner_lives(common) {
        return Some("the lane's runner lives - make lane-stop TIER=lane".to_owned());
    }
    // a supervisor that holds its lock restarts the runner within its grace, and the restarted runner uses this tree
    if l7r_lane::lane_wake::runner_restarting(common) {
        return Some(
            "the lane's runner is restarting under its supervisor - wait for it, then make lane-stop TIER=lane".to_owned(),
        );
    }
    let mut batches: Vec<(String, bool)> = Vec::new();
    let text = std::fs::read_to_string(dir.join("lane.jsonl")).unwrap_or_default();
    for line in text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        let Some(id) = line["batch"].as_str() else {
            continue;
        };
        let event = line["event"].as_str().unwrap_or_default();
        if event == "batch" {
            batches.push((id.to_owned(), true));
        }
        if let Some(b) = batches.iter_mut().rev().find(|b| b.0 == id) {
            match event {
                // a stop marked open (`lane_log::OPEN_FIELD`) sets down a change, not the batch
                "stop" if line[l7r_lane::lane_log::OPEN_FIELD] == true => b.1 = true,
                "landed" | "stop" => b.1 = false,
                "carry" | "eject" | "run" | "attribute" | "push" => b.1 = true,
                _ => {}
            }
        }
    }
    let open: Vec<String> = batches.into_iter().filter(|b| b.1).map(|b| b.0).collect();
    (!open.is_empty()).then(|| format!("its batch {} is open in l7r-lane/lane.jsonl - make lane-start runs it to its landing or its stop", open.join(", ")))
}

// [`adopt`]'s `git worktree list --porcelain` in `clone` as text, or, where git did not start (its tries spent,
// `l7r_base::spawn`), the refusal that says so. Read as an empty list, it would have a builder's tree refused as no worktree.
pub(super) fn listed_of(
    read: std::io::Result<std::process::Output>,
    clone: &Path,
) -> Result<String, String> {
    read.map(|o| text(&o.stdout)).map_err(|e| {
        format!(
            "builder-tree-adopt: refused - the worktrees of {} could not be listed: git did not start ({e}) - run it again\n",
            clone.display()
        )
    })
}

// The worktree `arg` names in `listed` ([`listed_of`]'s read) that is none of `not_builders`: its path, or the refusal that says
// why not - the listing's own where git did not start, else that `arg` is no builder's worktree of `clone`.
pub(super) fn builder_tree_of(
    listed: Result<String, String>,
    arg: &str,
    not_builders: &[PathBuf],
    clone: &Path,
) -> Result<PathBuf, String> {
    listed?
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .find(|w| {
            marks::same_tree(Path::new(w), Path::new(arg))
                && !not_builders
                    .iter()
                    .any(|n| marks::same_tree(Path::new(w), n))
        })
        .map(PathBuf::from)
        .ok_or_else(|| format!("builder-tree-adopt: {arg} is not a builder's worktree of {} (a worktree beside its main tree, not the landing's or the review's)\n", clone.display()))
}

pub(super) fn adopt(p: &Pool, arg: &str, tasks: &[String], feature: &str, env: &Env) -> Reply {
    if reserved(tasks) {
        return refused(RESERVED.to_owned());
    }
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    let lane = marks::same_tree(Path::new(arg), &lane_path(p, env));
    let listed = listed_of(
        crate::git_out(&p.clone, &["worktree", "list", "--porcelain"]),
        &p.clone,
    );
    // the tools' trees are their own (`scripts/land-tooling.sh`, `scripts/gates/review-tree.sh`), each where the resolver makes
    // its role; the lane's alone is adopted, as the lane's. The coordinator's tree and the main checkout are nobody's to adopt
    let not_builders: Vec<PathBuf> = TOOLS_ROLES
        .iter()
        .filter(|_| !lane)
        .map(|r| p.layout.role_tree(r))
        .chain([p.clone.clone(), p.layout.main_checkout()])
        .collect();
    let tree = match builder_tree_of(listed, arg, &not_builders, &p.clone) {
        Ok(tree) => tree,
        Err(why) => return refused(why),
    };
    if find(&trees, arg).is_some() || (!lane && builders(&trees) >= env.cap) {
        return refused(format!("builder-tree-adopt: {arg} is already in the pool, or the pool is at its cap of {} (make builders-set N= REASON= in the clone raises it; L7R_BUILDER_POOL over it)\n", env.cap));
    }
    if lane && !tasks.is_empty() {
        return refused(format!("builder-tree-adopt: {arg} is the lane's tree, held by lane alone: adopt it with no T= (L7R_LANE_TREE names another)\n"));
    }
    if let Some(t) = trees.iter().find(|t| lane && t.lane()) {
        return refused(format!(
            "builder-tree-adopt: the pool holds the lane's tree already ({}): one lane, one tree\n",
            t.tree.display()
        ));
    }
    let (feature, tasks) = if lane {
        (String::new(), vec![builder_pool::LANE.to_owned()])
    } else {
        (feature.to_owned(), tasks.to_vec())
    };
    trees.push(Tree {
        tree: tree.clone(),
        feature,
        tasks,
        since: env.now.clone(),
    });
    let holder = trees[trees.len() - 1].holder();
    note(p, env, "adopt", &tree, &holder);
    let failed = save(p, &trees);
    let code = i32::from(!failed.is_empty());
    let how = if lane {
        "as the lane's tree, held by lane: no handout takes it and the cap (L7R_BUILDER_POOL) does not count it".to_owned()
    } else {
        format!("under its own name ({holder})")
    };
    reply(
        format!(
            "builder-tree-adopt: {} joins the pool {how}, its build cache as it is\n",
            tree.display()
        ),
        failed,
        code,
    )
}

// The lane's tree at a batch's start: the registry's lane tree brought to `origin/main`, fetched first, whatever it held reset
// and cleaned away, its path on stdout.
pub(super) fn lane_start(p: &Pool, env: &Env) -> Reply {
    let trees = builder_pool::read_all(&p.common);
    let Some(t) = trees.iter().find(|t| t.lane()) else {
        return refused(format!("builder-tree lane: no lane's tree is in the pool - make builder-tree-adopt TREE={} (the landing worktree, its cache warm; a new tree would start cold, plan D1)\n", lane_path(p, env).display()));
    };
    let tree = &t.tree;
    // gone from disk: made again at its path. What it held is reset away below in any case, and its cache, which lives apart
    // under the tree's name, stays warm. Dropping it instead would be refused, since the runner that called this lives
    let mut said = String::new();
    if !tree.is_dir() {
        let tree_text = tree.to_string_lossy();
        git(&p.clone, &["worktree", "prune"]);
        if git(
            &p.clone,
            &["worktree", "add", "-q", "--detach", &tree_text, &p.head],
        )
        .0 != Some(0)
        {
            return refused(format!("builder-tree lane: the lane's tree {tree_text} is gone from disk and git worktree add could not make it there again - clear what stands at that path (git -C {} worktree add --detach {tree_text} says what), and the next batch start makes it\n", p.clone.display()));
        }
        note(p, env, "remake", tree, builder_pool::LANE);
        said = format!("builder-tree lane: the lane's tree {tree_text} was gone from disk: made again there, its build cache kept\n{}", super::credentials::note(&p.common, tree));
    }
    let fetched = git(tree, &["fetch", "-q", "origin", "main"]).0 == Some(0);
    let target = text(
        &git(
            tree,
            &["rev-parse", "-q", "--verify", "refs/remotes/origin/main"],
        )
        .1,
    );
    let moved = fetched
        && !target.is_empty()
        && [
            &["reset", "-q", "--hard"][..],
            &["clean", "-fdq"],
            &["checkout", "-q", "--detach", &target],
        ]
        .iter()
        .all(|a| git(tree, a).0 == Some(0));
    if !moved {
        return refused(format!("builder-tree lane: the lane's tree {} could not be brought to origin/main (the fetch, the reset, the clean or the checkout failed: git -C {} status says where it stands)\n", tree.display(), tree.display()));
    }
    note(p, env, "lane", tree, &target);
    reply(
        format!("{}\n", tree.display()),
        format!("{said}builder-tree lane: {} is at origin/main ({}), whatever it held gone - it is the lane's, nobody's work lives there\n", tree.display(), target.get(..10).unwrap_or(&target)),
        0,
    )
}
