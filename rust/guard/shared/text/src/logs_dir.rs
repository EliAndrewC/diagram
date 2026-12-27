// The logs that tools write and read, `.tooling/logs/`: each one's path from the tree's top, held here once. They stood in
// `docs/records/` until 503 T67. A commit made before that, and a tree that still stands on one, names a log by its old path, so what
// compares a path that git gave, or that a session typed, asks [`today`] first.

use std::borrow::Cow;

pub const DIR: &str = ".tooling/logs";
// The review ledger's folder of month files (`l7r_records::ledger::folder`), and its rows before feature 294, kept as data.
pub const LEDGER: &str = ".tooling/logs/review-ledger";
pub const LEDGER_R0: &str = ".tooling/logs/review-ledger-r0.json";
pub const DEFERRED_REVIEWS: &str = ".tooling/logs/deferred-reviews.jsonl";
pub const SECTION_WORDS: &str = ".tooling/logs/claims-section-words.jsonl";
pub const TRIAGE_SKIPS: &str = ".tooling/logs/claims-triage-skips.jsonl";
pub const REFINGERPRINT: &str = ".tooling/logs/claims-refingerprint.jsonl";
pub const GUARD_MESSAGES: &str = ".tooling/logs/guard-messages.tsv";
pub const RULED_OUT: &str = ".tooling/logs/measurement-ruled-out.jsonl";
pub const BUDGET_CHANGES: &str = ".tooling/logs/work-budget-changes.jsonl";
pub const BUDGET_RUNS: &str = ".tooling/logs/work-budget";
// What each trial of a setting showed. It never stood in the old folder, but beside the settings' sheets, where it is until its move
// (`settings_dir`).
pub const SETTING_TRIALS: &str = ".tooling/logs/setting-trials.jsonl";

const OLD_DIR: &str = "docs/records";
const LOGS: [&str; 10] = [
    LEDGER,
    LEDGER_R0,
    DEFERRED_REVIEWS,
    SECTION_WORDS,
    TRIAGE_SKIPS,
    REFINGERPRINT,
    GUARD_MESSAGES,
    RULED_OUT,
    BUDGET_CHANGES,
    BUDGET_RUNS,
];

// Whether `path`, from the tree's top, is the logs' folder or lies in it.
#[must_use]
pub fn holds(path: &str) -> bool {
    path.strip_prefix(DIR)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

// Where the log at the old path `path` stands now; None for any other path.
#[must_use]
pub fn moved(path: &str) -> Option<String> {
    let new = format!("{DIR}{}", path.strip_prefix(OLD_DIR)?);
    let of = |log: &str| {
        new.strip_prefix(log)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    LOGS.iter().any(|log| of(log)).then_some(new)
}

// `path` as it is named today: a log's old path as its new one, any other as it is.
#[must_use]
pub fn today(path: &str) -> Cow<'_, str> {
    moved(path).map_or(Cow::Borrowed(path), Cow::Owned)
}

// The path a log at `path` had before the move; None for a path that is no log's.
#[must_use]
pub fn before(path: &str) -> Option<String> {
    let old = format!("{OLD_DIR}{}", path.strip_prefix(DIR)?);
    moved(&old).map(|_| old)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a log left out of the list, a file beside the logs taken for one, and a name that only begins like a log's.
    #[test]
    fn a_log_is_known_by_its_old_path_and_nothing_else_is() {
        for log in LOGS {
            let old = before(log).unwrap();
            assert!(old.starts_with("docs/records/") && holds(log), "{log}");
            assert_eq!(moved(&old).as_deref(), Some(log));
            assert_eq!(today(&old), log);
            assert_eq!(today(log), log);
        }
        let part = "docs/records/review-ledger/2026-12.md";
        assert_eq!(today(part), ".tooling/logs/review-ledger/2026-12.md");
        for other in [
            "docs/records",
            "docs/records/CLAUDE.md",
            "docs/records/measurements/2026-12-01/a/b.md",
            "docs/records/review-ledger-old/a.md",
            "x/docs/records/review-ledger",
            "docs/a.md",
        ] {
            assert_eq!(moved(other), None, "{other}");
            assert_eq!(today(other), other);
        }
        assert_eq!(before("docs/a.md"), None);
        assert_eq!(before(".tooling/logs/new.jsonl"), None);
        assert!(!holds(".tooling/logs-old/a") && !holds(".tooling/affects.json"));
    }
}
