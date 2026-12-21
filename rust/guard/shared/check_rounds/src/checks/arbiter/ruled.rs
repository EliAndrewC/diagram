// 494 T75: the tasks a ruling is about, which its open tooling fix holds whoever works the fix.

// GUARD_EDIT_OK: feature 494 T75 - a new operation: a ruling's own tasks, read by the tick's hold and the queue's wait alike

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{re, text, TASK};
use l7r_records::features::{moved::moved_to, tasks::id_key};

// A task an ask's question names, with its feature's number where it gives one: `490 T92`, `T92`.
static ASKED: LazyLock<Regex> = LazyLock::new(|| re(r"\b(?:(\d{3})[ :-])?(T\d+[a-z]?)\b"));

// The tasks of feature `home` (its number) that the ruling `trigger`, its fix open in `rows`, is about, each as [`id_key`] reads it:
// every task its trigger names (`ask:t92-...`, `round:...#T24@3`), else the first its question names. None where neither names a
// task of `home`: a ruling on a lane batch or a tool is about no task. A trigger copied here with a moved task (489 T05) names that
// task by its old id, read through the map under `root`.
#[must_use]
pub fn ruled_tasks(root: &Path, home: &str, rows: &str, trigger: &str) -> Vec<String> {
    let row = rows
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|r| text(r, "trigger") == trigger && text(r, "fix") == "open")
        .unwrap_or_default();
    let here = |feature: &str, id: &str| {
        if feature == home {
            return Some(id_key(id));
        }
        let (f, t) = moved_to(root, feature, id)?;
        (f == home).then(|| id_key(&t))
    };
    let named: Vec<String> = TASK
        .captures_iter(trigger)
        .map_while(Result::ok)
        .map(|c| format!("T{}", c[1].to_ascii_lowercase()))
        .collect();
    if named.is_empty() {
        let asked = ASKED.captures(text(&row, "asked")).ok().flatten();
        return asked
            .and_then(|c| here(c.get(1).map_or(home, |m| m.as_str()), &c[2]))
            .into_iter()
            .collect();
    }
    let from = row["moved_from"]["feature"].as_str().unwrap_or(home);
    let from = from.split('-').next().unwrap_or(home);
    named.iter().filter_map(|id| here(from, id)).collect()
}

#[cfg(test)]
mod tests;
