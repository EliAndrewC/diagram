// A CRATE WITH TOO MANY TESTS ON THE REAL GIT IS FILED, NOT RED. Promotion's test run says such a crate on a line of the attempt's file, [`SAID`]
// and a JSON record (`rust/gate/crates/rustc/src/rustc/git_starts.rs`), and goes on. As the next batch begins the lines of the two batches
// before it are read here, and each crate is left among what waits to be filed (`watched.rs`), one task a crate: a filing that fails waits
// there and is tried again. A crate whose task is open on `staging`, or was open in the batch's own snapshot, which a mend may have closed
// since, is left out.
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::collections::BTreeMap;

use l7r_gate_land_base::branches::STAGING;
use l7r_lane_facts::watch_filing::Filing;
use l7r_text::layout::Layout;
use serde_json::Value;

use super::again::{on_lines, open_at, ran};
use super::beside::Files;
use crate::tier::{at, lines};

const SAID: &str = "rust-checks: GIT TESTS ";

// Leaves to be filed each crate that the batch `check-<nth>`, or the one before it, said.
//
// # Errors
// A filing that could not be kept.
pub(super) fn kept(t: &Files, nth: usize) -> Result<(), String> {
    let tree = Layout::from_common(t.common).coordinator();
    let mut found = BTreeMap::new();
    for n in [nth.saturating_sub(1), nth] {
        let id = format!("check-{n}");
        // the batch's own run is read last, after the runs of its search, which hold a part of its changes
        for (_, text) in ran::texts(t.common, &id) {
            for r in on_lines(&text, SAID) {
                let krate = r["crate"].as_str().unwrap_or_default().to_owned();
                found.insert(krate, (id.clone(), r));
            }
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let log = lines(t.common);
    for (krate, (id, r)) in found {
        let one = filing(&krate, &id, &r);
        let cut = log
            .iter()
            .find(|l| l["event"] == "snapshot" && l["id"] == id.as_str());
        let snapshot = cut.and_then(|l| l["snapshot"].as_str()).unwrap_or(STAGING);
        let open = |rev: &str| open_at(&tree, rev, &one.header()).is_some();
        if !open(STAGING) && !open(snapshot) {
            at(t.common, one.keep(t.common))?;
        }
    }
    Ok(())
}

// The filing of the crate `krate`, as the batch `id` said it in `r`.
fn filing(krate: &str, id: &str, r: &Value) -> Filing {
    let modules = r["modules"].as_array().into_iter().flatten();
    let said: Vec<String> = modules
        .map(|m| {
            let name = m[0].as_str().unwrap_or_default();
            format!("{} tests of `{name}` where {} may", m[1], m[2])
        })
        .collect();
    Filing {
        key: format!("git-tests {krate}"),
        mark: format!("git-tests {krate}"),
        title: format!("{krate} holds no more tests that start the real git than its modules may"),
        note: format!("in {id}, whole: {}", said.join(", ")),
        asks: format!("Hand the code its values, or hold the repository in memory (`l7r_gate_core::ci::fixtures::held_repo`, in a guard `l7r_os::testkit::git::run`). `make test-times CRATE={krate} GIT=1` counts them."),
        rule: "serves TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few".to_owned(),
        ..Filing::default()
    }
}
