// A POLL THAT WOULD READ WHAT THE LAST ONE READ RESTS (494 T52): where the last pass of the tier ran nothing and no branch tip and no
// log has moved since, the pass is skipped - it could only find the same wait. WHY: while `develop` waited for r634 (`waits.rs`) the
// runner read both logs whole and asked git the same questions every 5 s, 346 s of CPU in its first 6 minutes as the 02:24:40Z image.
//
// What moves a pass ([`marks`]): `staging`, `develop` or `origin/main` (fetched first, so main landed elsewhere is seen at its poll), the
// lane's log (a ruling, a carry, a knob set), the pool's (a hand-in, a moot), the tier review's replies, and the repair entries. Read
// BEFORE the pass, so what lands while it runs is read by the next one. A tip still inside `check-tier-wait-s` never rests: its
// seconds pass with nothing moving. Where git names no tip nothing rests either.

use std::path::Path;

use l7r_gate_reviews::reviews::tier_review;

use super::{fetch, pass, Seen, Tier};
use crate::log;

// What the last pass that ran nothing had read; none where the next poll must look.
#[derive(Debug, Default)]
pub struct Rest(Option<Vec<String>>);

// One poll of the tier's runner: [`super::step`], or nothing where nothing has moved since a pass that ran nothing.
//
// # Errors
//
// The step's own.
pub fn polled(t: &Tier, seen: &mut Option<Seen>, rest: &mut Rest) -> Result<bool, String> {
    fetch(t);
    let now = marks(t.common);
    if now.is_some() && rest.0 == now {
        return Ok(false);
    }
    rest.0 = None;
    let ran = pass(t, seen)?;
    let waiting = seen
        .as_ref()
        .is_some_and(|x| (t.now)() - x.since < t.wait_s);
    if !ran && !waiting {
        rest.0 = now;
    }
    Ok(ran)
}

// The branches' tips and each log's size and time of writing; none where git names none.
pub(super) fn marks(common: &Path) -> Option<Vec<String>> {
    let refs = [
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        "refs/heads/staging",
        "refs/heads/develop",
        "refs/remotes/origin/main",
    ];
    let tips = crate::git::git(common, &refs).filter(|said| !said.is_empty())?;
    let files = [
        log::path(common),
        common.join(l7r_base::names::POOL_LOG),
        tier_review::path(common),
        crate::repairs::path(common),
    ];
    let written = files.iter().map(|f| {
        let meta = std::fs::metadata(f).ok();
        format!("{:?}", meta.map(|m| (m.len(), m.modified().ok())))
    });
    Some(std::iter::once(tips).chain(written).collect())
}
