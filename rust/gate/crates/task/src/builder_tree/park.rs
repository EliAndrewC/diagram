//! WHERE A FREED TREE IS PARKED (461 T216): a release brought its tree to the clone's HEAD, a commit no build of the shared tools is
//! made of (they build develop's tips, `scripts/hooks/lib/tool-source.sh`), so the tree's next make between holds matched no kept
//! build (`tools_same`) and built its own l7r-gate: b1 at 8d1fe58469 after a hand-in, 56 s, 71 of 1,446 compiler looks in 461
//! T214's census (2026-11-30 00:43Z-00:53Z, `docs/records/measurements/2026-11-30/461-t214-tools-share/`). Parked instead at the tools'
//! GOOD build's commit - the build every call already runs, never evicted - the tree's tool sources are that build's, so it
//! matches; the next handout brings it to its start as before. Where the tools are off for this clone (their `on` names another,
//! or none), they have no good build, its commit is not in the clone, or the tree holds work that commit lacks (a landed edit in
//! HEAD), the clone's HEAD, as before.

use std::path::{Path, PathBuf};

use super::{bring, git, held, text, Env, Pool};

/// The tools' good build's commit where the tools are on for `p`'s clone and the clone holds that commit; `None` otherwise.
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

/// `tree` parked for its next holder: at the tools' good build's commit where it can be, its line's words for that; else brought to
/// the clone's HEAD as [`bring`] does, the paths that hold it returned and `None`.
pub(super) fn park(p: &Pool, tree: &Path, env: &Env) -> (Vec<String>, Option<String>) {
    if let Some(sha) = good(p, env).filter(|sha| held(tree, sha).is_empty()) {
        bring(tree, &sha, false);
        let short = sha.get(..10).unwrap_or(&sha).to_owned();
        return (Vec::new(), Some(format!("at the tools' build, develop's {short} (461 T216: its next make runs that build, not its own)")));
    }
    (bring(tree, &p.head, false), None)
}
