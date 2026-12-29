// A repair's take of a tree that a plain brief holds. A lane repair's tree is to stand at the ref its brief names (`at`), its
// ejected changes applied. Where its tasks already hold a tree from a take with no `at`, at `develop`'s tip or `staging`'s with
// nothing applied, `settled.rs` would hand that tree back as it stands, and nothing done in it could be handed in as the repair.
//
// So where such a tree carries no work - its HEAD the base its start recorded, nothing changed in it - it is released and the
// take goes on as the repair's handout ([`stale`]). Where it does carry work, the take is refused and the tree untouched: the
// work is its builder's to hand in or let go, never moved under them.
//
// Two takes keep the tree instead, with work or without ([`taken_up`]), the work carried onto the start and the ejected changes applied
// after it by `grow.rs`:
//
// - that builder's own, its task ejected while it worked: released, they would be handed another tree, this one holding a live builder;
// - any, where that builder was the run list's and has ended: nobody is left to hand its work in or let it go, and the refusal would hold
//   the repair until someone freed the tree by hand.

use karo_gate_core::Reply;
use karo_queue::handout::idle;
use karo_text::builder_pool;

use crate::run_held;

use super::{freed, git, grow, holds, occupied, refused, start, stopped_merge, text, Env, Pool};

// The starts that only a take with no `at` records (`base.rs`): `develop`'s tip, or `staging`'s in its place. `origin` is left
// out, because a take at a ref records it too.
const PLAIN: [&str; 2] = ["develop", "staging"];

// PROCESS: REPAIR_TREE_AT_ITS_REF.plain_hold_handed_out_again
// For a take of `tasks` of `feature` at `at` (a repair's; a batch's fix-up's is [`merging`]): what its release of a plain hold of those tasks
// said, the take then going on as a new handout; none where no such hold stands; or the refusal where that tree carries work.
pub fn stale(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    (at, keep): (Option<&str>, Option<&str>),
    env: &Env,
) -> Result<String, Reply> {
    let Some(at) = at else {
        return Ok(String::new());
    };
    let trees = builder_pool::read_all(&p.common);
    let Some(t) = trees.iter().find(|t| holds(t, tasks, feature)) else {
        return Ok(String::new());
    };
    if at.starts_with(start::BATCH) {
        return Ok(merging(p, t, (tasks, feature), env));
    }
    let Some(started) =
        builder_pool::started(&p.common, &t.tree).filter(|s| PLAIN.contains(&s.start.as_str()))
    else {
        return Ok(String::new());
    };
    if taken_up(p, t, (Some(at), keep), env) {
        return Ok(String::new());
    }
    let shown = t.tree.display();
    let head = text(&git(&t.tree, &["rev-parse", "HEAD"]).1);
    let changed = text(&git(&t.tree, &["status", "--porcelain"]).1);
    if head != started.base || !changed.is_empty() {
        let how = if changed.is_empty() {
            format!("its HEAD {} moved off its base", short(&head))
        } else {
            format!("uncommitted changes: {}", changed.lines().count())
        };
        return Err(refused(format!("builder-tree: refused - {shown} is held by {} from a plain handout at {}'s tip, and it carries work ({how}): a repair's handout stands at {at} with its ejected changes applied, so it is not handed back as it stands nor moved under that work - hand it in (make builder-done) or let it go (make builder-tree-release T={} F={}), then brief the repair again (477 T491)\n", t.holder(), started.start, t.tasks.join(","), t.feature)));
    }
    // a release whose registry could not be saved leaves the hold, which the take then hands back as before, its failure said
    let said = freed(p, tasks, feature, env);
    Ok(format!("builder-tree: {shown} was held by {} from a plain handout at {}'s tip ({}), carrying no work: released, and handed out again as the repair's at {at} (477 T491)\n{}{}", t.holder(), started.start, short(&started.base), said.stdout, said.stderr))
}

// PROCESS: REPAIR_TREE_AT_ITS_REF.taken_up_in_place
// Whether a repair's take at `at`, its `keep` given, carries on its task's tree `t` in place: asked by the builder the runner launched
// there, or by anyone once the run list's builder there has ended ([`idle::left::left_by_run_list`]). Not so where:
//
// - the take names no ref, or a batch's: a plain brief's, a fix-up's;
// - the hold is no plain handout's: the tree is the repair's already, and is handed back as it stands;
// - the handout merges or reverts, which is not done over a builder's work;
// - the tree's HEAD holds a commit of the builder's own, which the move to the start would leave behind.
pub(super) fn taken_up(
    p: &Pool,
    t: &builder_pool::Tree,
    (at, keep): (Option<&str>, Option<&str>),
    env: &Env,
) -> bool {
    let held = |tip: &str| {
        let ask = ["merge-base", "--is-ancestor", "HEAD", tip];
        git(&t.tree, &ask).0 == Some(0)
    };
    plain(p, &t.tree)
        && at.is_some_and(|a| !a.starts_with(start::BATCH))
        && keep.is_none_or(|k| k.starts_with(super::keep::PICK))
        && (grow::cut::at_work(&t.tree)
            || ["refs/heads/staging", "refs/heads/develop"]
                .into_iter()
                .any(held))
        && (run_held::works_here(&p.common, &env.proc, &t.tree)
            || idle::left::left_by_run_list(&p.common, &env.proc, t))
}

// Whether the held tree `tree` stands from a plain handout, its recorded start one of [`PLAIN`].
pub(super) fn plain(p: &Pool, tree: &std::path::Path) -> bool {
    builder_pool::started(&p.common, tree).is_some_and(|s| PLAIN.contains(&s.start.as_str()))
}

// The batch's next fix-up, its tree still held by the last one's builder for a merge into `staging` (`stopped_merge.rs`). The
// tree is freed, the merge put back and left to the taking of main; or, while that builder is at work there, it is left to them
// under a hold of its own name. Either way the take goes on and hands out the batch, which never waits on that merge.
fn merging(
    p: &Pool,
    t: &builder_pool::Tree,
    (tasks, feature): (&[String], &str),
    env: &Env,
) -> String {
    let Some(owed) = stopped_merge::of(&t.tree) else {
        return String::new();
    };
    let shown = t.tree.display();
    let work = occupied::at_work(env, &t.tree, &occupied::briefs(env));
    if !work.is_empty() {
        let unsaved = stopped_merge::apart(p, t, &owed, env);
        return format!("builder-tree: {shown} stays with fix-up {}'s builder, at work there on its merge into staging ({work}): this fix-up takes another tree, that merge left to the taking of main (497 T48)\n{unsaved}", owed.repair);
    }
    let said = freed(p, tasks, feature, env);
    format!("builder-tree: {shown} was held for fix-up {}'s merge into staging, its builder gone: put back and released, the merge left to the taking of main (497 T48)\n{}{}", owed.repair, said.stdout, said.stderr)
}

// A commit's first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}
