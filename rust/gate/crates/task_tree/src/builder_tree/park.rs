// Where a freed tree is parked: at the commit of the shared tools' good build, the build every call already runs and that is
// never evicted. The tree's tool sources are then that build's, so a `make` run in the tree before its next handout uses it
// (`tools_same` in `scripts/hooks/lib/tool-source.sh`). At the clone's HEAD, a commit no shared build is made of, that `make`
// would compile an `karo-gate` of its own, most of a minute. The next handout brings the tree to its start either way.
//
// The tree goes to the clone's HEAD all the same where the tools are off for this clone (their `on` names another, or none),
// where they have no good build, where its commit is not in the clone, or where the tree holds work that commit lacks.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::cache;

use super::{bring, git, held, text, Env, Pool};

// The tools' good build's commit where the tools are on for `p`'s clone and the clone holds that commit; `None` otherwise.
fn good(p: &Pool, env: &Env) -> Option<String> {
    let first = |f: &str| {
        std::fs::read_to_string(env.tools.join(f))
            .ok()
            .and_then(|s| s.lines().next().map(str::to_owned))
            .unwrap_or_default()
    };
    let on = PathBuf::from(first("on")).canonicalize().ok();
    if on.is_none() || on != p.clone.canonicalize().ok() {
        return None;
    }
    let sha = first("good/commit");
    let (code, out) = git(
        &p.clone,
        &["rev-parse", "-q", "--verify", &format!("{sha}^{{commit}}")],
    );
    (code == Some(0)).then(|| text(&out))
}

// `tree` parked for its next holder: at the tools' good build's commit where it can be, its line's words for that; else brought to
// the clone's HEAD as [`bring`] does, the paths that hold it returned and `None`.
pub(super) fn park(p: &Pool, tree: &Path, env: &Env) -> (Vec<String>, Option<String>) {
    let built = cache(&env.cache, tree);
    if let Some(sha) = good(p, env).filter(|sha| held(tree, sha).is_empty()) {
        bring(tree, &built, &sha, false);
        let short = sha.get(..10).unwrap_or(&sha).to_owned();
        return (Vec::new(), Some(format!("at the tools' build, develop's {short} (461 T216: its next make runs that build, not its own)")));
    }
    (bring(tree, &built, &p.head, false), None)
}
