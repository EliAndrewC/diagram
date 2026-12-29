// The models' list prices, the one table of them: what the usage reports and `trials` weigh tokens by (`super::report`, `super::price`) and what a builder's API key
// is counted to have spent (`lane_dispatch`'s `dispatch/account/spend.rs`).
//
// The models' names in use are aliases (`opus`, `sonnet`), so a new version is met here before anyone lists it. It is priced as the
// newest listed version of its family, which a release has mostly cost, and [`Price::own`] says it was, for the caller to name.

use std::collections::BTreeMap;

// Dollars a million tokens: fresh, 5-minute cache write, 1-hour write, cache read, output.
pub type Dollars = [f64; 5];

// The model whose fresh token weighs 1 in the reports, and whose prices a model of no listed family takes.
// no setting: the unit the prices are weighed in, which a move would change in every recorded figure
pub const BASE: &str = "claude-opus-5-5";
// Its prices.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// no setting: the model's published price
pub const BASE_DOLLARS: Dollars = [4.0, 5.0, 8.0, 0.2, 20.0];

// From https://platform.claude.com/docs/en/about-claude/pricing , read 2026-12-29. Each family's newest first. Haiku 5.5's is that of a
// prompt up to 100,000 tokens.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved, BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts
// no setting: each row is one model's published price, keyed by its name, and nothing picks a model here
const PRICES: [(&str, Dollars); 7] = [
    ("claude-opus-5-6", [4.0, 5.0, 8.0, 0.2, 20.0]),
    (BASE, BASE_DOLLARS),
    ("claude-sonnet-5-6", [2.0, 2.5, 4.0, 0.1, 10.0]),
    ("claude-sonnet-5-5", [2.0, 2.5, 4.0, 0.1, 10.0]),
    ("claude-haiku-5-5", [0.1, 0.125, 0.2, 0.01, 0.5]),
    ("claude-fable-5-2", [8.0, 10.0, 16.0, 0.2, 40.0]),
    ("claude-fable-5-1", [10.0, 12.5, 20.0, 0.25, 50.0]),
];

// What a model is priced at: the row taken, its dollars, and whether the row is the model's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Price {
    pub row: &'static str,
    pub dollars: Dollars,
    pub own: bool,
}

// Models with no price of their own, each beside the row whose prices it took.
pub type Unlisted = BTreeMap<String, &'static str>;

// Names each model of `unlisted`, a line each, for the end of a report.
#[must_use]
pub fn told(unlisted: &Unlisted) -> String {
    let line = |(model, row)| format!("No price is known for {model}: weighed as {row}.\n");
    unlisted.iter().map(line).collect()
}

// The same after a sentence, for a line of the lane's.
#[must_use]
pub fn aside(unlisted: &Unlisted) -> String {
    let clause = |(model, row)| format!("; no price is known for {model}: priced as {row}");
    unlisted.iter().map(clause).collect()
}

// The family of a listed model: `sonnet` of `claude-sonnet-5-6`.
fn family(row: &str) -> &str {
    row.split('-').nth(1).unwrap_or(row)
}

// Whether `model` is the listed `row`, a date or a context size after its name (`-20261001`, `[1m]`) or none.
fn is_row(model: &str, row: &str) -> bool {
    let rest = model.strip_prefix(row);
    rest.is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_digit()))
}

// The price of `model`: its own row, else its family's newest, else [`BASE`]'s.
#[must_use]
pub fn price(model: &str) -> Price {
    let own = PRICES.iter().find(|(row, _)| is_row(model, row));
    let kin = || {
        let named = |row: &str| model.split(['-', '[']).any(|word| word == family(row));
        PRICES.iter().find(|(row, _)| named(row))
    };
    let (row, dollars) = *own.or_else(kin).unwrap_or(&(BASE, BASE_DOLLARS));
    Price {
        row,
        dollars,
        own: own.is_some(),
    }
}

#[cfg(test)]
mod tests;
