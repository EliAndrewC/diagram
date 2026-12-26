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
    let asks = asks(&log::read(l.common), s.id, todo);
    each_ask(todo, &asks, |a, dropped| {
        let named = [(a.at, a.units.clone())];
        red::placed_at(l, s, todo, &a.trigger, &named, red::ARBITER, dropped)
    })
}

// A change asked ejected: its index in the set, the ruling's trigger and its units.
#[derive(Debug, PartialEq, Eq)]
struct Ask {
    at: usize,
    trigger: String,
    units: Vec<String>,
}

// The asks of batch `id` in the log `lane` that name a change of `todo`, in the order asked.
fn asks(lane: &[Value], id: &str, todo: &[&HandIn]) -> Vec<Ask> {
    let ask = |x: &Value| {
        let c = x["change"].as_str()?;
        let units = x["units"].as_array().into_iter().flatten();
        Some(Ask {
            at: todo.iter().position(|h| h.commit == c)?,
            trigger: x["ruling"].as_str().unwrap_or_default().to_owned(),
            units: units
                .filter_map(|u| u.as_str().map(str::to_owned))
                .collect(),
        })
    };
    lane.iter()
        .filter(|x| x["event"] == EVENT && x["batch"] == id)
        .filter_map(ask)
        .collect()
}

// Each of `asks` made by `eject`, which is told whether one before it dropped the fix-up; `None` where there is none. A change that
// left with an earlier one is not ejected again.
fn each_ask(
    todo: &[&HandIn],
    asks: &[Ask],
    mut eject: impl FnMut(&Ask, bool) -> Result<Out, String>,
) -> Result<Option<Out>, String> {
    if asks.is_empty() {
        return Ok(None);
    }
    let mut out = Out::default();
    for a in asks {
        if out.gone.contains(&todo[a.at].commit) {
            continue;
        }
        let one = eject(a, out.dropped)?;
        out.gone.extend(one.gone);
        out.dropped = one.dropped;
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests;
