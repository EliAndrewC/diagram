// THE REDS A PROMOTION'S SEARCH MET BESIDE ITS OWN RUN'S. A red that names no change is searched for by runs over the first changes of the
// snapshot, each with a log of its own (`check-<n>-p<k>.log`). Such a run compares with another tip, so it picks other crates and can name one
// red that the snapshot's own log does not. A repair's brief names the snapshot's log alone, so those crates are said beside it: `land_carry`
// was red in two such logs of check-4213, its repair r739 was not told, and check-4217 was red in it again.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion
//
// The line names crates and a log, no command: a run asked of a builder would be a step to weigh, and the run of every crate built on the
// change was weighed and refused (`docs/process/CHECK_RUN_AT_LATEST_STAGE/history.md`, S2092).

use std::collections::BTreeMap;
use std::path::Path;

use karo_queue::builder_queue::repairs::Repair;

// How a run's log names a crate whose tests failed or did not compile (the gate's `rustc.rs`).
const FAILED: &str = "rust-checks: test FAILED on ";

// The most crates the line names, a GUESS knob: the block stays under the prefix guard's 2,000 characters, and the count says the rest.
// PROCESS: GUESS
const NAMED: usize = 3;

// The crates the log at `path` names red.
fn red(path: &Path) -> Vec<String> {
    let bytes = std::fs::read(path).unwrap_or_default();
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|l| l.trim().strip_prefix(FAILED))
        .map(str::to_owned)
        .collect()
}

// Is `name` the log of a search's run for the snapshot whose log is `<stem>.log`: `<stem>-p<k>.log`?
fn searched(name: &str, stem: &str) -> bool {
    name.strip_prefix(stem)
        .and_then(|n| n.strip_prefix("-p"))
        .and_then(|n| n.strip_suffix(".log"))
        .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

// The brief's line for repair `r`: the crates red in its promotion's search and not in the log it names. None for any repair but one put
// out of a promotion by a red, or where the search met no other.
pub(super) fn line(r: &Repair) -> Option<String> {
    if r.kind != "fix" || r.why != "red" || !r.batch.starts_with("check-") {
        return None;
    }
    let log = Path::new(&r.attempt);
    let (dir, stem) = (log.parent()?, log.file_stem()?.to_str()?);
    let own = red(log);
    // each crate with the first log, by name, that holds it
    let mut beside: BTreeMap<String, String> = BTreeMap::new();
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| searched(n, stem))
        .collect();
    names.sort();
    for name in names {
        for c in red(&dir.join(&name)) {
            if !own.contains(&c) {
                beside.entry(c).or_insert_with(|| name.clone());
            }
        }
    }
    let named: Vec<String> = beside
        .iter()
        .take(NAMED)
        .map(|(c, log)| format!("{c} ({log})"))
        .collect();
    let more = match beside.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!(" (+{n} more)"),
    };
    (!named.is_empty()).then(|| {
        format!(
            "RED TOO in the search's logs beside it, by this change or another: {}{more}.\n",
            named.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_os::tempdir::TempDir;

    // The attempts' folder holding each log of `logs`, the crates it names red given, and a repair of check-7.
    fn attempts(tag: &str, logs: &[(&str, &[&str])]) -> (TempDir, Repair) {
        let dir = TempDir::new(tag);
        for (name, crates) in logs {
            let said: String = crates.iter().map(|c| format!("{FAILED}{c}\n")).collect();
            std::fs::write(dir.path().join(name), format!("ran\n{said}make: ***\n")).unwrap();
        }
        let r = Repair {
            kind: "fix".to_owned(),
            why: "red".to_owned(),
            batch: "check-7".to_owned(),
            attempt: dir
                .path()
                .join("check-7.log")
                .to_string_lossy()
                .into_owned(),
            ..Repair::default()
        };
        (dir, r)
    }

    // Catches r739 again: a crate the search met red, unsaid to the repair, that turns the next promotion red.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion.
    #[test]
    fn a_crate_red_only_in_the_search_is_named_with_its_log() {
        let (_dir, r) = attempts(
            "brief-beside",
            &[
                ("check-7.log", &["rust/a"]),
                ("check-7-p19.log", &["rust/a", "rust/b"]),
                ("check-7-p20.log", &["rust/b"]),
                // develop's own run, a run alone and another promotion's search say nothing of this change
                ("check-7-develop.log", &["rust/x"]),
                ("check-7-p0-alone.log", &["rust/x"]),
                ("check-70-p1.log", &["rust/x"]),
            ],
        );
        let want = "RED TOO in the search's logs beside it, by this change or another: rust/b (check-7-p19.log).\n";
        assert_eq!(line(&r).as_deref(), Some(want));
        let many: &[&str] = &["rust/b", "rust/c", "rust/d", "rust/e", "rust/f"];
        let (_dir, r) = attempts("brief-beside-many", &[("check-7-p1.log", many)]);
        let said = line(&r).unwrap();
        let end = "rust/d (check-7-p1.log) (+2 more).\n";
        assert!(said.ends_with(end), "{said}");
    }

    // Catches a line said where the search met nothing more, or to another kind of repair.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion.
    #[test]
    fn a_repair_with_nothing_more_red_is_told_nothing() {
        let same: &[&str] = &["rust/a"];
        let (_dir, r) = attempts(
            "brief-beside-same",
            &[("check-7.log", same), ("check-7-p2.log", same)],
        );
        assert_eq!(line(&r), None);
        let (_dir, r) = attempts("brief-beside-other", &[("check-7-p2.log", same)]);
        assert!(line(&r).is_some());
        for other in [
            Repair {
                kind: "fixup".to_owned(),
                ..r.clone()
            },
            Repair {
                why: "develop".to_owned(),
                ..r.clone()
            },
            Repair {
                batch: "lane-7".to_owned(),
                ..r.clone()
            },
            Repair {
                attempt: "/no/such/check-7.log".to_owned(),
                ..r.clone()
            },
        ] {
            assert_eq!(line(&other), None);
        }
    }
}
