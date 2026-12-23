// THE PLAN SECTION TAKEN BACK WITH THE TICK (477 T380): a task's tick archives its plan section (the plan crate's `task::archive`,
// into `plan-done.md` and then the archive's `plan-done/` parts), so an untick that left it there left the repair's re-tick refused
// "no `### T<n> Approach` block in plan.md" (2026-12-10: 477 T363 under r450, T373 under r451). Where the tick took the task's own
// section out of the open plan, every own section of the task the archive holds goes back to the end of the open plan, as the
// archive holds it (an edit since kept), and out of the archive - a part left holding no section removed, the index and note
// written again (`archive::take_out`); the archive's markers stay where they stood. The open plan is rolled over at the md-size
// bar as its other writers do (`plan_parts::write`).

use std::path::Path;

use l7r_base::plan_text::{leading_tasks, section_places};
use l7r_records::features::archive::{self, plan_parts};

use super::{put, show};

// A line the archive writes before each run of sections it takes in.
const MARKER: &str = "<!-- plan-archive:";

// The byte spans of `id`'s own sections in `text` (a heading it leads, to the next heading at its level or above), each ended
// before the archive markers that close it.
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

// Whether the open plan of `dir` (feature-relative, `specs/<name>/`) holds `id`'s own section at `rev`.
fn open_at(tree: &Path, rev: &str, dir: &str, id: &str) -> bool {
    let read = |rel: &str| show(tree, rev, &format!("{dir}{rel}"));
    !own(&plan_parts::full_at(&read, tree, rev, dir), id).is_empty()
}

// `id`'s plan sections of spec directory `name` moved back from the archive to the open plan of the tree (the module's doc), where
// its tick `k` archived them: whether any moved.
pub fn back(tree: &Path, name: &str, k: &str, id: &str) -> Result<bool, String> {
    let dir = format!("{}/", l7r_gate_core::spec_dir::rel(tree, name));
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
