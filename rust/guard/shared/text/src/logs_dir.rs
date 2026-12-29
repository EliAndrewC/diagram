// The logs that tools write and read, `.tooling/logs/`: each one's path from the tree's top, held here once. They stood in
// `docs/records/` until 503 T67. A commit made before that, and a tree that still stands on one, names a log by its old path, so what
// compares a path that git gave, or that a session typed, asks [`today`] first.

use std::borrow::Cow;

pub const DIR: &str = ".tooling/logs";
// The review ledger's folder of month files (`karo_records::ledger::folder`), and its rows before feature 294, kept as data.
pub const LEDGER: &str = ".tooling/logs/review-ledger";
pub const LEDGER_R0: &str = ".tooling/logs/review-ledger-r0.json";
pub const GUARD_MESSAGES: &str = ".tooling/logs/guard-messages.tsv";
pub const RULED_OUT: &str = ".tooling/logs/measurement-ruled-out.jsonl";
// What each trial of a setting showed. Its old place is the settings folder's, not this one's (`settings_dir`).
pub const SETTING_TRIALS: &str = ".tooling/logs/setting-trials.jsonl";

const OLD_DIR: &str = "docs/records";
// The tools' own logs that moved; [`logs`] adds the project's.
const LOGS: [&str; 4] = [LEDGER, LEDGER_R0, GUARD_MESSAGES, RULED_OUT];

// Every log that moved, the project's among them, which its settings name.
fn logs() -> impl Iterator<Item = &'static str> {
    LOGS.into_iter().chain(karo_project::here().list("logs"))
}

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
    logs().any(of).then_some(new)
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
        karo_project::testkit::shop();
        assert!(logs().count() > LOGS.len());
        for log in logs() {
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
