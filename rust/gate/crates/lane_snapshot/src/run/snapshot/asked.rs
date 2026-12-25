// A change that was asked ejected by hand (`make lane-eject`, `crate::eject_ask`). Before each run of a snapshot batch, every
// change of the set that an `eject-asked` line of the batch names is ejected as a placed red is (`red::placed_at`, `why`
// [`red::ARBITER`]): it is held out of the candidate, nothing reverted, and a repair is filed whose units are the ruling's and
// whose `attempt` is its trigger; one `owed` line names the ruling.
//
// Its `eject` line ends the ask: an ejected change leaves the set, and a resumed batch's set holds none, so no ask is carried out
// twice.

use serde_json::Value;

use super::red::{self, Out, Snap};
use super::{HandIn, Lane};
use crate::lines::EVENT;
use crate::log;

// The asked ejections of `todo` made; `None` where no ask names a change of it.
//
// # Errors
//
// An ejection's own.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone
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
        // one that left with an earlier ask's change is not ejected again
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
        out.dropped = one.dropped;
    }
    Ok(Some(out))
}
