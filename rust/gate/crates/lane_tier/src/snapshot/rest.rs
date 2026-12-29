// A poll that would read only what the last one read is skipped. Where the last pass of the tier ran nothing and no branch tip
// and no log has moved since, another pass could only find the same wait, and reading both logs whole and asking git the same
// questions every few seconds keeps a processor busy for as long as the wait lasts.
//
// What moves a pass ([`marks`]): `staging`, `develop` or `origin/main` (fetched first, so that main landed elsewhere is seen at
// its poll), the lane's log (a ruling, a carry, a changed setting), the pool's (a hand-in, a moot), the tier review's replies,
// and the repair entries. They are read before the pass, so that what lands while it runs is read by the next one. A tip still
// inside `check-tier-wait-s` never rests, since its seconds pass with nothing moving. Where git names no tip nothing rests
// either.

use std::path::Path;

use karo_gate_reviews::reviews::tier_review;

use super::beside::Way;
use super::{fetch, pass, Seen, Tier};
use crate::log;

// What the last pass that ran nothing had read; none where the next poll must look.
#[derive(Debug, Default)]
pub struct Rest(Option<Vec<String>>);

// One poll of the tier's runner: [`super::step`], its filings made on a thread beside each run, or nothing where nothing has moved since a pass that ran nothing.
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
    let ran = pass(t, seen, Way::AtOnce)?;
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
        common.join(karo_text::names::POOL_LOG),
        tier_review::path(common),
        crate::repairs::path(common),
    ];
    let written = files.iter().map(|f| {
        let meta = std::fs::metadata(f).ok();
        format!("{:?}", meta.map(|m| (m.len(), m.modified().ok())))
    });
    Some(std::iter::once(tips).chain(written).collect())
}
