// A REPAIR'S TAKE OF A TREE A PLAIN BRIEF HOLDS (477 T491): a lane repair's brief takes its tree `at=staging` with its ejected
// changes kept (`builder_brief.rs`'s `take`), but where its tasks already held a tree from a take with no `at` - a plain brief, at
// `develop`'s tip or `staging`'s with nothing applied - `settled.rs` handed that tree back as it stood ("already holds it"). r498
// (477 T464, 2026-12-13) was so briefed into a tree at `develop`'s tip where T464's code stood committed: nothing in it could be
// handed in, its builder re-based it onto `staging` by hand, and the hand-in then named `make carry` of the handout's `develop`
// commit. So such a hold is released and the take goes on as the repair's handout ([`stale`]) where the tree carries no work - its
// HEAD the base its start recorded, nothing changed in it - and is refused, untouched, where it does: that work is its builder's
// to hand in or let go, never moved under it.

use l7r_base::builder_pool;
use l7r_gate_core::Reply;

use super::{freed, git, holds, occupied, refused, start, stopped_merge, text, Env, Pool};

// The starts a take with no `at` records (`base.rs`'s `based`): `develop`'s tip, or `staging`'s in its place (468 T49).
const PLAIN: [&str; 2] = ["develop", "staging"];

// For a take of `tasks` of `feature` at `at` (a repair's; a batch's fix-up's is [`merging`]): what its release of a plain hold of those tasks
// said, the take then going on as a new handout; none where no such hold stands; or the refusal where that tree carries work.
pub(super) fn stale(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    at: Option<&str>,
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
    let (said, _) = freed(p, tasks, feature, env);
    Ok(format!("builder-tree: {shown} was held by {} from a plain handout at {}'s tip ({}), carrying no work: released, and handed out again as the repair's at {at} (477 T491)\n{}{}", t.holder(), started.start, short(&started.base), said.stdout, said.stderr))
}

// THE BATCH'S NEXT FIX-UP, its tree still held by the last one's builder for its merge into `staging` (497 T48, `stopped_merge.rs`):
// freed, the merge put back and left to the taking of main; or, while that builder is at work there, left to them under a hold of its
// own name. Either way the take goes on and hands out the batch, which never waits on that merge.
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
    let (said, _) = freed(p, tasks, feature, env);
    format!("builder-tree: {shown} was held for fix-up {}'s merge into staging, its builder gone: put back and released, the merge left to the taking of main (497 T48)\n{}{}", owed.repair, said.stdout, said.stderr)
}

// A commit's first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}
