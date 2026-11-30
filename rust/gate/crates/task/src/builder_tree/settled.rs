//! What a take answers before any tree is touched (`make builder-tree`, split out of `builder_tree.rs` for its size by 461 T22): the
//! tree the tasks already hold, or why none is handed out yet - the clone's own commits unpushed from phase 2's base (plan D13), or
//! the task's own done commit not yet carried.

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Tree;

use super::{holds, refused, text, Env, Pool};
use crate::{git, reply};

/// THE COORDINATOR'S OWN COMMITS GO OUT FIRST (461 plan D13, T22): from phase 2's base a hand-in applies onto `origin/main`, so a
/// tree handed out on a clone HEAD ahead of it would build on work - a plan stub `make task-add` wrote, say - that its hand-in's
/// base lacks. Why a handout is refused: the count of the clone's commits `origin/main` lacks, with the DIRECT push that sends
/// them; or `origin/main` unreadable. Read from the clone's own `origin/main` with no fetch (the prompt hook's `sync-in` fetches
/// each turn; a fetch a handout would cost a network round): the easier route, the record silent.
///
/// AT `staged` (464 T61; the GM 2026-11-29, evening: "Why not file tasks in develop?") the coordinator never pushes to main: its
/// commits go onto `staging` by `make file-staged`, which leaves the clone's HEAD under `staging`, and the tree starts at `develop`;
/// so the count is of the clone's commits `staging` lacks - its filings not yet filed - and the fix `make file-staged`. A clone ahead
/// of `origin/main` by filings is no refusal there.
pub(super) fn unpushed(p: &Pool, env: &Env) -> Option<String> {
    if !env.origin {
        return None;
    }
    if env.staged {
        return unfiled(p, env);
    }
    let (rc, out) = git(&p.clone, &["rev-list", "--count", "origin/main..HEAD"]);
    let n = text(&out);
    if rc != Some(0) {
        return Some(format!("builder-tree: refused - no tree handed out: origin/main cannot be read in {} (git rev-list origin/main..HEAD failed), and from phase 2's base (hand-in-base origin or staged, 461 D13) a handout waits until the clone's HEAD holds nothing origin/main lacks: git -C {} fetch origin, then make builder-tree again\n", p.clone.display(), p.clone.display()));
    }
    (n != "0").then(|| format!("builder-tree: refused - no tree handed out: the clone's HEAD holds {n} commit(s) origin/main lacks, and from phase 2's base (hand-in-base origin or staged, 461 D13) a builder's hand-in applies onto origin/main, which would lack them - push them first: {}/scripts/sync-with-main.sh done, then make builder-tree again\n", p.clone.display()))
}

/// What a take answers before any tree is touched: the tree the tasks already hold, or why none is handed out yet.
pub(super) fn settled(
    p: &Pool,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<Reply> {
    if let Some(t) = trees.iter().find(|t| holds(t, tasks, feature)) {
        return Some(reply(
            format!("{}\n", t.tree.display()),
            format!(
                "builder-tree: {} already holds it (since {})\n",
                t.holder(),
                t.since
            ),
            0,
        ));
    }
    // the clone's own commits unpushed from phase 2's base (461 D13); the task's own done commit not yet carried: the handout
    // builds on it (461 T09, D14, `builder_done::build_on`), or with no apply program known its next builder would start without
    // it, and waits (451 T398)
    // first, what the clone's knobs refuse (461 T130): the old variable given, a start base not yet built
    let knobs = (!env.knobs.is_empty()).then(|| {
        format!(
            "builder-tree: refused - no tree handed out: {}\n",
            env.knobs
        )
    });
    if let Some(why) = knobs
        .or_else(|| unpushed(p, env))
        .or_else(|| crate::builder_done::handout_waits(p, tasks, feature, env))
    {
        return Some(refused(why));
    }
    None
}

/// [`unpushed`] at `staged`: the clone's commits `refs/heads/staging` lacks, with `make file-staged` that files them.
///
/// THE SYNC'S OWN MERGES ARE NO REFUSAL (464 T130): the prompt hook's `sync-in` merges `origin/main` into the clone each turn main
/// moved, a commit `staging` lacks, and every `make builder-brief` refused on it until the session ran `make file-staged` by hand
/// (2026-11-30: three times, ~07:40Z, ~09:00Z, ~09:35Z). So at a `develop` start the count is of the clone's OWN commits - those
/// neither `staging` nor `origin/main` holds, merges left out ([`own`]) - and a clone ahead of `staging` by merges alone is handed a
/// tree, the handout filing its HEAD onto `staging` from the held tree right after it takes main (`base.rs`, `land
/// --file-onto-staging`). Off a `develop` start nothing files it, so every commit counts, as before.
fn unfiled(p: &Pool, env: &Env) -> Option<String> {
    let (rc, out) = git(
        &p.clone,
        &["rev-list", "--count", "refs/heads/staging..HEAD"],
    );
    let n = text(&out);
    if rc != Some(0) {
        return Some(format!("builder-tree: refused - no tree handed out: refs/heads/staging cannot be read in {} (git rev-list refs/heads/staging..HEAD failed), and at hand-in-base staged a handout waits until staging holds the clone's HEAD: make tiers-init in the clone, then make builder-tree again\n", p.clone.display()));
    }
    let n = match env.develop.then(|| own(p)).flatten() {
        Some(own) => own,
        None => n,
    };
    (n != "0").then(|| format!("builder-tree: refused - no tree handed out: the clone's HEAD holds {n} commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in {}, then make builder-tree again\n", p.clone.display()))
}

/// The count of the clone's own commits `staging` lacks: neither it nor `origin/main` holds them, the sync's merges of main left
/// out (`--no-merges`: a commit the session made under a merge is still counted, being no merge itself). None where `origin/main`
/// cannot be read: every commit counts.
fn own(p: &Pool) -> Option<String> {
    let (rc, out) = git(
        &p.clone,
        &[
            "rev-list",
            "--count",
            "--no-merges",
            "HEAD",
            "^refs/heads/staging",
            "^refs/remotes/origin/main",
        ],
    );
    (rc == Some(0)).then(|| text(&out))
}
