// The tasks one `make decide` judges together.

// The tasks `T=` names, split at commas and spaces, each once (the form `make land` takes too).
pub(super) fn bundle_members(words: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in words.split([',', ' ', '\t']).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    }
    out
}

// Why `members` cannot be decided as one bundle, or None: a member whose section is not the first's - its own headings, the template `make
// task-add` wrote, standing apart - or a `T=` that is not the list its bundle heading names.
pub(super) fn bundle_refusal(
    members: &[String],
    section: &str,
    sections: &std::collections::BTreeMap<String, String>,
    feature: &str,
) -> Option<String> {
    if members.len() < 2 {
        return None;
    }
    let shown = members.join(", ");
    for t in &members[1..] {
        if sections.get(t).map(String::as_str) != Some(section) {
            return Some(format!("{t}'s section is not the bundle's: a bundle's tasks share one section - put every task's decisions under `### {shown} (bundle)` and `### {shown} Approach (checklist part A)`, and delete {t}'s own headings (`### {t} (...)`, `### {t} Approach`), the template `make task-add` wrote"));
        }
    }
    let heading = section.lines().next().unwrap_or_default();
    let title = heading.trim_start_matches('#').trim();
    let listed = karo_os::plan_text::leading_tasks(title);
    let same =
        listed.len() == members.len() && listed.iter().all(|t| members.iter().any(|m| m == t));
    if !same {
        return Some(format!(
            "the bundle's heading lists {}: make decide F={feature} T={}",
            listed.join(", "),
            listed.join(",")
        ));
    }
    None
}
