// The plan section taken back with the tick. A task's tick archives its plan section, so an untick that left it there would have the
// repair's own tick refused for want of a `### T<n> Approach` block in plan.md. Where the tick took the task's own sections out of
// the open plan, each one that the archive holds goes to the end of the open plan, as the archive holds it now, so that an edit made
// since is kept. It is taken out of the archive: a part left with no section is removed, and the index and note are written again
// (`archive::take_out`). The archive's markers stay where they stood. An open plan that grows past the size limit is split into parts,
// as every writer of it does (`plan_parts::write`).

use std::path::Path;

use karo_os::plan_text::{leading_tasks, section_places};
use karo_records::features::archive::{self, plan_parts};

use super::{put, show};

// How the archive's marker lines open. One stands in the open plan where a run of sections was taken out, and one in the archive before
// each run it took in.
const MARKER: &str = "<!-- plan-archive:";

// The byte spans of `id`'s own sections in `text`: from a heading that `id` leads to the next heading at its level or above, without
// the archive markers that close it.
fn own(text: &str, id: &str) -> Vec<(usize, usize)> {
    section_places(text, id)
        .into_iter()
        .filter(|(a, _)| {
            let title = text[*a..]
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#');
            leading_tasks(title.trim()).contains(&id)
        })
        .map(|(a, mut b)| {
            while let Some(start) = text[a..b.saturating_sub(1)].rfind('\n').map(|n| a + n + 1) {
                if !text[start..b].starts_with(MARKER) {
                    break;
                }
                b = start;
            }
            (a, b)
        })
        .collect()
}

// Whether the open plan of `dir` (`specs/open/features/<name>/`), plan.md with its parts, holds a section of `id`'s own at `rev`. The text of
// the task's own file is no section here: its tick moves that file, and would read as having archived a section that it did not.
fn open_at(tree: &Path, rev: &str, dir: &str, id: &str) -> bool {
    let read = |rel: &str| show(tree, rev, &format!("{dir}{rel}"));
    !own(&plan_parts::full_with(&read), id).is_empty()
}

// Moves `id`'s plan sections of the spec directory `name` from the archive back to the open plan of the tree, where its tick `k`
// archived them. Returns whether any moved.
pub fn back(tree: &Path, name: &str, k: &str, id: &str) -> Result<bool, String> {
    let dir = format!("{}/", karo_gate_core::spec_dir::rel(tree, name));
    let d = tree.join(&dir);
    if !d.join(plan_parts::PLAN).is_file()
        || !open_at(tree, &format!("{k}^1"), &dir, id)
        || open_at(tree, k, &dir, id)
    {
        return Ok(false);
    }
    let index: serde_json::Value = std::fs::read_to_string(d.join(archive::INDEX))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let parts: Vec<String> = index["tasks"][archive::PLAN_DONE][id]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|p| p.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let mut moved = String::new();
    for (rel, part) in parts
        .iter()
        .map(|p| (format!("{}/{p}", archive::DIR), Some(p)))
        .chain([(archive::PLAN_DONE.to_owned(), None)])
    {
        let Ok(mut text) = std::fs::read_to_string(d.join(&rel)) else {
            continue;
        };
        let spans = own(&text, id);
        if spans.is_empty() {
            continue;
        }
        for (a, b) in &spans {
            moved += &text[*a..*b];
        }
        for (a, b) in spans.into_iter().rev() {
            text.replace_range(a..b, "");
        }
        put(tree, &format!("{dir}{rel}"), &text)?;
        if let Some(part) = part {
            archive::take_out(&d, archive::PLAN_DONE, part, id)?;
        }
    }
    if moved.is_empty() {
        return Ok(false);
    }
    let path = format!("{dir}{}", plan_parts::PLAN);
    let mut plan = std::fs::read_to_string(tree.join(&path)).unwrap_or_default();
    while !plan.is_empty() && !plan.ends_with("\n\n") {
        plan.push('\n');
    }
    plan += &moved;
    put(tree, &path, &plan)?;
    plan_parts::write(&d)?;
    Ok(true)
}
