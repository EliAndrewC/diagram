// What `make lane` says of the `validation` switch (`karo_lane::validation`). While it is `off`, `make lane` opens with one line
// that names it, with its reason and age, the batch it parks and what still goes on, so that nobody takes a main that does not
// move for a stall.

use std::path::Path;

use crate::log::{self, Batch};

// `make lane`'s line of the switch under `common` at `now` (seconds); empty where validation is on.
//
// PROCESS: VALIDATION_STOPS_APART.switch_said
#[must_use]
pub fn status_line(common: &Path, now: f64) -> String {
    let Some(said) = karo_lane::validation::said(common, now) else {
        return String::new();
    };
    let open: Vec<String> = log::batches(&log::read(common))
        .into_iter()
        .filter(Batch::open)
        .map(|b| b.id)
        .collect();
    let parked = if open.is_empty() {
        String::new()
    } else {
        format!("; batch {} parked as it stands", open.join(", "))
    };
    format!(
        "lane: {said} - the landing tier forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair{parked}; the run list's builders and the promotion to develop go on, and main not moving is no stall - {}\n",
        karo_lane::validation::restore()
    )
}

#[cfg(test)]
mod tests;
