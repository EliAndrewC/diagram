// THE CORRECTNESS TIER'S TREE (feature 461 T135, plan D20): `<clone>-check`, a worktree the pool MAKES ONCE - unlike the lane's,
// which is adopted - and holds under the reserved holder `check` (`builder_pool::CHECK`): never free, so no handout takes it;
// holding no feature, so no landing frees it; outside the cap, which counts builders' trees; kept by the sweep, which reads the
// registry whole. `builder-tree check [<commit>]` (the correctness tier's runner's call before each snapshot, through the
// crate's `cli`) makes it where the registry holds none - detached at the clone's HEAD, its build cache cold that first time,
// said - and brings it to `<commit>` (default `refs/heads/staging`, else the clone's HEAD) by the lane's rule: `reset --hard`,
// `clean -fdq`, `checkout --detach`. The tree is the tool's, nobody's work lives there, so whatever it holds goes. Its path on
// stdout. A tree in the registry but gone from disk is made again at its path, its cache beside it by name, so it stays warm.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;

use super::{git, lock, note, refused, reply, save, text, Env, Pool};

// The runner's lock, in the lane's directory: the lane crate's `runner::check::LOCK` (this crate cannot build on that one).
const RUNNER_LOCK: &str = "check.lock";

// Where the correctness tier's tree is made: the resolver's tree of the role `check` - `<clone>-check` beside the clone today,
// `.worktrees/check` in the develop branch layout (463 T063).
pub(super) fn path_of(p: &Pool) -> PathBuf {
    p.layout.role_tree(builder_pool::CHECK)
}

// Why the correctness tier's tree may not be dropped yet, None when it may: its runner lives (`l7r-lane/check.lock` held), or its
// supervisor restarts it (486 T23: `l7r-lane/supervise-check.lock` held, `l7r_lane::lane_wake::check_restarting`).
pub(super) fn busy(common: &Path) -> Option<String> {
    let f = std::fs::File::open(common.join("l7r-lane").join(RUNNER_LOCK)).ok()?;
    let free = l7r_base::tool::flock(&f, "-n");
    if free {
        let _ = l7r_base::tool::flock(&f, "-u");
        // 486 T23: its supervisor holding its lock restarts it within the grace, so the tree is still the runner's
        return l7r_lane::lane_wake::check_restarting(common).then(|| {
            "the correctness tier's runner is restarting under its supervisor - wait for it, then make lane-stop TIER=check".to_owned()
        });
    }
    Some("the correctness tier's runner lives - make lane-stop TIER=check".to_owned())
}

// `builder-tree check [<commit>]` (the module's doc).
pub(super) fn check(p: &Pool, commit: &str, env: &Env) -> Reply {
    let mut said = String::new();
    let tree = {
        let _turn = lock(&p.common, env.lock_tries);
        let mut trees = builder_pool::read_all(&p.common);
        if let Some(t) = trees.iter().find(|t| t.check()) {
            t.tree.clone()
        } else {
            let tree = path_of(p);
            if !add(p, &tree) {
                return refused(format!("builder-tree check: the correctness tier's tree {} could not be made (git -C {} worktree add --detach {} says why)\n", tree.display(), p.clone.display(), tree.display()));
            }
            trees.push(Tree {
                tree: tree.clone(),
                feature: String::new(),
                tasks: vec![builder_pool::CHECK.to_owned()],
                since: env.now.clone(),
            });
            note(p, env, "make", &tree, builder_pool::CHECK);
            let failed = save(p, &trees);
            if !failed.is_empty() {
                return refused(failed);
            }
            said = format!("builder-tree check: the correctness tier's tree {} is made, held by check - its build cache is cold, its first run compiles everything once (plan D20)\n", tree.display());
            tree
        }
    };
    if !tree.is_dir() {
        if !add(p, &tree) {
            return refused(format!("builder-tree check: the correctness tier's tree {} is gone from disk and could not be made there again - clear what stands at that path\n", tree.display()));
        }
        note(p, env, "remake", &tree, builder_pool::CHECK);
        let _ = writeln!(said, "builder-tree check: the correctness tier's tree {} was gone from disk: made again there, its build cache kept", tree.display());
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
        return refused(format!("{said}builder-tree check: the correctness tier's tree {} could not be brought to {wanted} (it names no commit, or the reset, the clean or the checkout failed: git -C {} status says where it stands)\n", tree.display(), tree.display()));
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
        // the clone's GitHub credential file, for a push from the new tree (464 T60)
        super::credentials::carry(&p.common, tree);
    }
    made
}
