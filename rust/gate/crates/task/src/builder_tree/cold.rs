// A TREE MADE FOR A HANDOUT (split from `builder_tree.rs` at the 1,000-line bar, 497 T07): the pool's next tree, cold, and its work
// applied; a light builder's (`light<N>`), which holds no build cache.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;
use l7r_queue::builder_queue::light;

use super::start::{cold_at, Start};
use super::{
    build_guard, builders, credentials, keep, last_handout, note, refused, release, save, Env, How,
    Lock, Pool,
};
use crate::{git, reply};

// A cold handout built on its tasks' done commits as a warm one is (found by 461 T96: it applied none, so a repair's or a closing
// half's builder handed a new tree started without the work its brief said stood applied); the new tree released on a refusal.
fn built_cold(
    p: &Pool,
    cold: Reply,
    tasks: &[String],
    feature: &str,
    kept: bool,
    env: &Env,
) -> Reply {
    if cold.code != 0 {
        return cold;
    }
    let tree = PathBuf::from(cold.stdout.trim());
    let holder = builder_pool::read(&p.common)
        .iter()
        .find(|t| t.tree == tree)
        .map(Tree::holder)
        .unwrap_or_default();
    match crate::builder_done::build_on(p, &tree, tasks, feature, &holder, kept, env) {
        Ok(said) => reply(cold.stdout, format!("{}{said}", cold.stderr), 0),
        Err(why) => {
            let _ = release(p, tasks, feature, env);
            refused(format!("{}{why}", cold.stderr))
        }
    }
}

// A cold handout of tasks a light builder was turned back from, their work applied (497 T09, `back.rs`), the new tree released on a
// refusal; the handout as it came (`Err`) where there is none to apply.
fn cold_back(
    p: &Pool,
    cold: Reply,
    (tasks, feature): (&[String], &str),
    keep: Option<&str>,
    env: &Env,
) -> Result<Reply, Reply> {
    if cold.code != 0 {
        return Err(cold);
    }
    let tree = PathBuf::from(cold.stdout.trim());
    let holder = format!("{feature} {}", tasks.join(","));
    match super::back::applied(p, &tree, (tasks, feature), &holder, keep, env) {
        None => Err(cold),
        Some(Ok(said)) => Ok(reply(cold.stdout, format!("{}{said}", cold.stderr), 0)),
        Some(Err(why)) => {
            let _ = release(p, tasks, feature, env);
            Ok(refused(format!("{}{why}", cold.stderr)))
        }
    }
}

// A new tree's handout ended with its work applied, as a warm one's (`warm_work`): at its start first, then a light builder's work
// turned back, else the tasks' done commits or `keep`'s.
pub(super) fn finished(
    p: &Pool,
    cold: Reply,
    (tasks, feature): (&[String], &str),
    (start, how, keep): (&Start, How, Option<&str>),
    env: &Env,
) -> Reply {
    let cold = if start.builds {
        cold
    } else {
        cold_at(cold, start)
    };
    match cold_back(p, cold, (tasks, feature), keep, env) {
        Ok(back) => back,
        Err(cold) if start.builds => built_cold(p, cold, tasks, feature, how.kept, env),
        Err(cold) => keep::cold_kept(p, cold, tasks, feature, keep, env),
    }
}

// What a light tree's handout says in place of its build cache (497 T07).
pub(super) const NO_CACHE: &str =
    "a LIGHT tree: no build cache, nothing compiles there (documents and comments alone)";

// The handout with no tree free and the pool under its cap: one more tree, made cold and said to be - a `light` one `light<N>`, with
// no guard binary built in it.
// PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
pub(super) fn make_cold(
    p: &Pool,
    mut trees: Vec<Tree>,
    (tasks, feature): (&[String], &str),
    light: bool,
    env: &Env,
    mut notes: String,
    turn: Lock,
) -> Reply {
    let taken = |c: &Path| c.exists() || trees.iter().any(|t| t.tree == c);
    // a builder's tree is the role `b<N>`, made where the resolver says (463 T063)
    let tree = if light {
        light::fresh(&p.layout, &trees)
    } else {
        (1..10_000)
            .map(|n| p.layout.role_tree(&format!("b{n}")))
            .find(|c| !taken(c))
            .unwrap_or_default()
    };
    let tree_text = tree.to_string_lossy().into_owned();
    let (code, _) = git(
        &p.clone,
        &["worktree", "add", "-q", "--detach", &tree_text, &p.head],
    );
    if code != Some(0) {
        return refused(format!(
            "{notes}builder-tree: refused - git worktree add could not make {tree_text}\n"
        ));
    }
    git_settings(&tree);
    trees.push(Tree {
        tree: tree.clone(),
        feature: feature.to_owned(),
        tasks: tasks.to_vec(),
        since: env.now.clone(),
    });
    notes.push_str(&save(p, &trees));
    notes.push_str(&crate::pool_hold::go(&p.common, tasks, feature));
    notes.push_str(&credentials::note(&p.common, &tree));
    note(p, env, "make", &tree, &trees[trees.len() - 1].holder());
    drop(turn);
    // a new tree's cache is warm for nothing: its first handout is what the next one's pre-warm is measured from
    last_handout(&tree, &p.head, &p.head);
    if light {
        let _ = writeln!(
            notes,
            "builder-tree: {tree_text} is NEW and held by {}: {NO_CACHE}",
            trees[trees.len() - 1].holder()
        );
        return reply(format!("{tree_text}\n"), notes, 0);
    }
    let _ = writeln!(notes, "builder-tree: {tree_text} is NEW and held by {}: COLD - its build cache is empty, so its first closing checks compile everything (14-30 minutes measured 2026-11-26); no pool tree was free ({} of {} now)", trees[trees.len() - 1].holder(), builders(&trees), env.cap);
    if build_guard(&tree, &env.guard_secs) {
        notes.push_str("builder-tree: its guard binary is built\n");
    } else {
        let _ = writeln!(notes, "builder-tree: its guard binary did NOT build (see {}/build.log): the disk floor of its first `make closing-checks`, `make done` or `make land` builds it, waiting up to L7R_GUARD_COLD_SECS (600 s) for another call's build", builder_pool::cache(&env.cache, &tree).display());
    }
    reply(format!("{tree_text}\n"), notes, 0)
}

// The repository's git settings - the committer's identity, the push setting, the plan-review.json merge driver - set where a tree
// is made, by the container setup's own section (`scripts/container/setup-dev-env.sh --git-config`, in the new tree's checkout); a
// tree whose checkout holds none is left as it is. WHY (494 T93): `scripts/sync-with-main.sh` asked for them at every run, the
// prompt's among them; every tree shares one config, so once is enough.
fn git_settings(tree: &std::path::Path) {
    let setup = tree.join("scripts/container/setup-dev-env.sh");
    if setup.is_file() {
        let _ = std::process::Command::new("bash")
            .arg(setup)
            .arg("--git-config")
            .current_dir(tree)
            .stdin(std::process::Stdio::null())
            .output();
    }
}
