// The rows of `.settings/agent-models.json`: each agent's model and effort, why, and what shows that they do.
//
// A row's `tried` is [`TRIAL`] where recorded cases with known faults were run on it or on the cheaper choice beside it, [`LIVE`] where its
// real runs were read, and [`NO`] where neither was done. `when` and `where` are that reading's day and record; under `no`, `where` is the
// task that will read it, if one stands. The file holds a row a line, sorted, so that two changes of two agents meet in no merge.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

// The file, from the tree's root.
pub(super) const FILE: &str = ".settings/agent-models.json";
// no setting: a check runs on one of these by its card's rule, which no setting moves
pub(super) const MODELS: [&str; 2] = ["opus", "sonnet"];
// no setting: every effort Claude Code takes, none of them picked
pub(super) const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
// The model and the effort of an agent that runs on whatever the session runs on: its file carries neither key.
pub(super) const SESSION: &str = "session";
pub(super) const TRIAL: &str = "trial";
pub(super) const LIVE: &str = "live";
pub(super) const NO: &str = "no";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub(super) model: String,
    pub(super) effort: String,
    pub(super) why: String,
    pub(super) tried: String,
    pub(super) when: String,
    #[serde(rename = "where")]
    pub(super) place: String,
}

pub(super) type Rows = BTreeMap<String, Row>;

impl Row {
    pub(super) fn on_session(&self) -> bool {
        self.model == SESSION && self.effort == SESSION
    }

    pub(super) fn same_tier(&self, other: &Self) -> bool {
        (&self.model, &self.effort) == (&other.model, &other.effort)
    }

    // What is wrong with the row, none where nothing is.
    pub(super) fn wrong(&self) -> Option<String> {
        let (m, e) = (self.model.as_str(), self.effort.as_str());
        if !self.on_session() && !(MODELS.contains(&m) && EFFORTS.contains(&e)) {
            return Some(format!(
                "({m}, {e}) is no tier: a model of {} and an effort of {}, or {SESSION} for both",
                MODELS.join(", "),
                EFFORTS.join(", ")
            ));
        }
        if self.why.trim().is_empty() {
            return Some("no why".to_owned());
        }
        let read = [TRIAL, LIVE].contains(&self.tried.as_str());
        if !read && self.tried != NO {
            return Some(format!(
                "tried is {TRIAL}, {LIVE} or {NO}, not {:?}",
                self.tried
            ));
        }
        (read && (self.when.trim().is_empty() || self.place.trim().is_empty())).then(|| {
            format!(
                "tried is {}, so when and where say the day and the record",
                self.tried
            )
        })
    }
}

// The rows `text` holds.
pub(super) fn parsed(text: &str) -> Result<Rows, String> {
    serde_json::from_str(text).map_err(|e| format!("{FILE}: {e}"))
}

// The rows of the tree at `root`.
pub(super) fn read(root: &Path) -> Result<Rows, String> {
    let text = std::fs::read_to_string(root.join(FILE)).map_err(|e| format!("{FILE}: {e}"))?;
    parsed(&text)
}

// The file's text for `rows`.
pub(super) fn written(rows: &Rows) -> String {
    let lines: Vec<String> = rows
        .iter()
        .map(|(agent, row)| format!("  {}: {}", serde_json::json!(agent), serde_json::json!(row)))
        .collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

#[cfg(test)]
pub(super) fn row(model: &str, effort: &str, why: &str) -> Row {
    Row {
        model: model.to_owned(),
        effort: effort.to_owned(),
        why: why.to_owned(),
        tried: NO.to_owned(),
        ..Row::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a tier that is none, a row that gives no reason, and a claim of a trial with no record of it.
    #[test]
    fn a_row_is_refused_for_its_tier_its_reason_and_its_record() {
        let wrong = |r: Row| r.wrong().unwrap_or_default();
        assert_eq!(wrong(row("opus", "high", "judges")), "");
        assert_eq!(wrong(row(SESSION, SESSION, "builds")), "");
        assert!(wrong(row("fable", "high", "judges")).starts_with("(fable, high) is no tier"));
        assert!(wrong(row(SESSION, "high", "judges")).starts_with("(session, high) is no tier"));
        assert_eq!(wrong(row("opus", "high", " ")), "no why");
        let mut tried = row("opus", "high", "judges");
        tried.tried = "yes".to_owned();
        assert_eq!(
            wrong(tried.clone()),
            "tried is trial, live or no, not \"yes\""
        );
        tried.tried = LIVE.to_owned();
        tried.when = "2026-12-28".to_owned();
        assert!(wrong(tried.clone()).starts_with("tried is live, so when and where"));
        tried.place = "results.md".to_owned();
        assert_eq!(wrong(tried), "");
    }

    // Would catch a set that rewrote rows it was not asked for, and two agents' rows on one line.
    #[test]
    fn the_file_is_written_as_it_is_read_a_row_a_line() {
        let rows: Rows = [
            ("b".to_owned(), row("opus", "high", "says \"no\"")),
            ("a".to_owned(), row("sonnet", "low", "reads")),
        ]
        .into();
        let text = written(&rows);
        assert_eq!(parsed(&text), Ok(rows));
        assert_eq!(text.lines().count(), 4);
        assert!(text.contains(r#"  "a": {"model":"sonnet","effort":"low","why":"reads","tried":"no","when":"","where":""},"#), "{text}");
        assert!(parsed("{\"a\": {}}").unwrap_err().starts_with(FILE));
        assert!(read(Path::new("/nowhere")).unwrap_err().starts_with(FILE));
    }
}
