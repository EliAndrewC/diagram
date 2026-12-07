//! A CHANGE ASKED EJECTED BY HAND (477 T146; `crate::end::eject`'s doc, `make lane-eject`): before each run of a snapshot batch,
//! every change of the set an `eject-asked` line of the batch names is ejected as a placed red is (`red::placed_at`, `why`
//! [`red::ARBITER`]): reverted on `staging` and on the candidate, filed as a `fix` repair whose units are the ruling's and whose
//! `attempt` is its trigger, one `owed` line naming the ruling. Its `eject` line ends the ask: a change ejected leaves the set, and a
//! resumed batch's set holds no ejected change, so it is never made twice.

use serde_json::Value;

use super::red::{self, Out, Snap};
use super::{HandIn, Lane};
use crate::end::eject::EVENT;
use crate::log;

/// The asked ejections of `todo` made (the module's doc); `None` where no ask names a change of it.
///
/// # Errors
///
/// An ejection's own.
pub(super) fn eject(l: &Lane, s: &Snap, todo: &[&HandIn]) -> Result<Option<Out>, String> {
    let lane = log::read(l.common);
    let asked: Vec<(usize, &Value)> = lane
        .iter()
        .filter(|x| x["event"] == EVENT && x["batch"] == s.id)
        .filter_map(|x| {
            let c = x["change"].as_str()?;
            Some((todo.iter().position(|h| h.commit == c)?, x))
        })
        .collect();
    if asked.is_empty() {
        return Ok(None);
    }
    let mut out = Out::default();
    for (i, x) in asked {
        // one reverted with an earlier ask's change is out already
        let fresh = !out.gone.contains(&todo[i].commit);
        let units: Vec<String> = x["units"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u.as_str().map(str::to_owned))
            .collect();
        let trigger = x["ruling"].as_str().unwrap_or_default();
        let named = if fresh { vec![(i, units)] } else { Vec::new() };
        let one = red::placed_at(l, s, todo, trigger, &named, red::ARBITER, out.dropped)?;
        out.gone.extend(one.gone);
        out.carried.extend(one.carried);
        out.dropped = one.dropped;
    }
    Ok(Some(out))
}
