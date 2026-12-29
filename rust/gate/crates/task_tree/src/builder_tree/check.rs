// The correctness tier's tree, `.worktrees/check`: a worktree the pool makes once - unlike the lane's, which is adopted - and holds under
// the reserved holder `check` (`builder_pool::CHECK`). It is never free, so no handout takes it; it holds no feature, so no landing
// frees it; it is outside the cap, which counts builders' trees; and the cache sweep, which reads the registry whole, keeps it.
//
// `builder-tree check [<commit>]`, which that tier's runner calls before each snapshot, makes the tree where the registry holds none -
// its build cache cold that first time - and brings it to `<commit>` (default `refs/heads/staging`, else the clone's HEAD) by `reset
// --hard`, `clean -fdq` and `checkout --detach`: nobody's work lives there, so whatever it holds goes. Its path is on stdout. A tree in the
// registry but gone from disk is made again at its path, and is still warm: its cache is kept apart, by the tree's name.
//
// `builder-tree check-develop [<commit>]` is the same for the tier's second tree, `.worktrees/check-develop`: there the runner asks
// `develop` a test that failed twice, while the batch's run goes on in the first (`rust/gate/crates/lane_tier/src/snapshot/asked.rs`).

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_text::builder_pool::{self, Tree};

use super::{git, lock, note, refused, reply, save, text, Env, Pool};

// The runner's lock, in the lane's directory: the lane crate's `runner::check::LOCK` (this crate cannot build on that one).
const RUNNER_LOCK: &str = "check.lock";

// One of the tier's trees: its role, which is its holder and its verb too, what a message calls it, and which entry of the registry it is.
pub(super) struct Which {
    role: &'static str,
    what: &'static str,
    is: fn(&Tree) -> bool,
}

// The tree a batch is checked in.
pub(super) const BATCH: Which = Which {
    role: builder_pool::CHECK,
    what: "the correctness tier's tree",
    is: Tree::check,
};

// The tree `develop` is asked in.
pub(super) const DEVELOP: Which = Which {
    role: builder_pool::CHECK_DEVELOP,
    what: "the correctness tier's second tree",
    is: Tree::check_develop,
};

// Why a tree of the correctness tier's may not be dropped yet, None when it may: its runner lives (it holds [`RUNNER_LOCK`]), or its
// supervisor is restarting it (`karo_lane::lane_wake::check_restarting`).
pub(super) fn busy(common: &Path) -> Option<String> {
    let f = std::fs::File::open(common.join("karo-lane").join(RUNNER_LOCK)).ok()?;
    let free = karo_os::tool::flock(&f, "-n");
    if free {
        let _ = karo_os::tool::flock(&f, "-u");
        // a supervisor that holds its own lock restarts the runner within its grace, so the tree is still the runner's
        return karo_lane::lane_wake::check_restarting(common).then(|| {
            "the correctness tier's runner is restarting under its supervisor - wait for it, then make lane-stop TIER=check".to_owned()
        });
    }
    Some("the correctness tier's runner lives - make lane-stop TIER=check".to_owned())
}

pub(super) fn check(p: &Pool, which: &Which, commit: &str, env: &Env) -> Reply {
    let Which { role, what, is } = which;
    let mut said = String::new();
    let tree = {
        let _turn = lock(&p.common, env.lock_tries);
        let mut trees = builder_pool::read_all(&p.common);
        if let Some(t) = trees.iter().find(|t| is(t)) {
            t.tree.clone()
        } else {
            let tree = p.layout.role_tree(role);
            if !add(p, &tree) {
                return refused(format!("builder-tree {role}: {what} {} could not be made (git -C {} worktree add --detach {} says why)\n", tree.display(), p.clone.display(), tree.display()));
            }
            trees.push(Tree {
                tree: tree.clone(),
                feature: String::new(),
                tasks: vec![(*role).to_owned()],
                since: env.now.clone(),
            });
            note(p, env, "make", &tree, role);
            let failed = save(p, &trees);
            if !failed.is_empty() {
                return refused(failed);
            }
            said = format!("builder-tree {role}: {what} {} is made, held by {role} - its build cache is cold, its first run compiles everything once (plan D20)\n", tree.display());
            tree
        }
    };
    if !tree.is_dir() {
        if !add(p, &tree) {
            return refused(format!("builder-tree {role}: {what} {} is gone from disk and could not be made there again - clear what stands at that path\n", tree.display()));
        }
        note(p, env, "remake", &tree, role);
        let _ = writeln!(said, "builder-tree {role}: {what} {} was gone from disk: made again there, its build cache kept", tree.display());
    }
    let wanted = if commit.is_empty() {
        "refs/heads/staging"
    } else {
        commit
    };
    let mut target = text(
        &git(
            &tree,
            &[
                "rev-parse",
                "-q",
                "--verify",
                &format!("{wanted}^{{commit}}"),
            ],
        )
        .1,
    );
    if target.is_empty() && commit.is_empty() {
        target.clone_from(&p.head);
    }
    let moved = !target.is_empty()
        && [
            &["reset", "-q", "--hard"][..],
            &["clean", "-fdq"],
            &["checkout", "-q", "--detach", &target],
        ]
        .iter()
        .all(|a| git(&tree, a).0 == Some(0));
    if !moved {
        return refused(format!("{said}builder-tree {role}: {what} {} could not be brought to {wanted} (it names no commit, or the reset, the clean or the checkout failed: git -C {} status says where it stands)\n", tree.display(), tree.display()));
    }
    reply(format!("{}\n", tree.display()), said, 0)
}

// `tree` made detached at the clone's HEAD, a stale worktree entry at its path pruned first.
fn add(p: &Pool, tree: &Path) -> bool {
    git(&p.clone, &["worktree", "prune"]);
    let tree_text = tree.to_string_lossy();
    let made = git(
        &p.clone,
        &["worktree", "add", "-q", "--detach", &tree_text, &p.head],
    )
    .0 == Some(0);
    if made {
        // the clone's GitHub credential file, for a push from the new tree
        super::credentials::carry(&p.common, tree);
    }
    made
}
