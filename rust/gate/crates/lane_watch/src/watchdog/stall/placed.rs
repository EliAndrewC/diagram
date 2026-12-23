// A RED PLACED (501 T07): on 2026-12-21 the tier-red finding said check-3479 at 12:12Z and again at 13:12Z - after its repair task
// 501 T01 was filed and the round arbiter's ruling `ask:check-3479-frozen` recorded (12:29Z), both naming the snapshot - so a red
// some open task or recorded ruling names is placed, and the watch says it no more. Read from the coordinator's tree, where the
// session files a task and the arbiter records a ruling first.

use std::path::Path;

use l7r_check_rounds::checks::arbiter::{rulings_of, spec_dirs};
use l7r_records::features::archive::tasks_parts;

// Whether `text` names snapshot `id` whole: `check-3479` in `ask:check-3479-frozen` or `(check-3479)`, never in `check-34790`.
#[must_use]
pub fn names(text: &str, id: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(id).any(|(i, _)| {
        !word(text[..i].chars().next_back()) && !word(text[i + id.len()..].chars().next())
    })
}

// What can place a red in tree `tree`: each feature's open boxes (`- [ ] ` lines, its tasks.md's parts read in their place) and the
// trigger of each ruling its `arbiter.jsonl` records (an ask still unruled places nothing).
#[must_use]
pub fn placings(tree: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for d in spec_dirs(tree, "") {
        let tasks = tasks_parts::full(&d);
        out.extend(
            tasks
                .lines()
                .filter(|l| l.starts_with("- [ ] "))
                .map(str::to_owned),
        );
        let ruled = rulings_of(&d)
            .into_iter()
            .filter(|(_, row)| row["ruling"].as_str().is_some_and(|r| !r.trim().is_empty()))
            .map(|(trigger, _)| trigger);
        out.extend(ruled);
    }
    out
}

// The first of `placings` that names snapshot `id`; none for an id the tier's line did not give (`?`).
#[must_use]
pub fn by<'a>(placings: &'a [String], id: &str) -> Option<&'a str> {
    if id == "?" {
        return None;
    }
    placings.iter().map(String::as_str).find(|p| names(p, id))
}

#[cfg(test)]
mod tests;
