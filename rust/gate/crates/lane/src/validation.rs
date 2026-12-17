// THE VALIDATION SWITCH SAID BY `make lane` (489 T08; the switch and its reader are `l7r_shared::validation`): where `validation`
// is `off`, `make lane` opens with one line naming it, its reason and age, the batch it parks and what still goes on - a deliberate
// stop, said once as a hold is (`crate::hold::status_line`; 477 T750's form), so the reader of `make lane` never takes main not
// moving for a stall.

use std::path::Path;

use crate::log::{self, Batch};

// `make lane`'s line of the switch under `common` at `now` (seconds); empty where validation is on.
#[must_use]
pub fn status_line(common: &Path, now: f64) -> String {
    let Some(said) = l7r_shared::validation::said(common, now) else {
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
        l7r_shared::validation::restore()
    )
}

#[cfg(test)]
mod tests;
