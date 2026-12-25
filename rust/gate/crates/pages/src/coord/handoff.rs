// A FEATURE'S HANDOFF ROLLED OVER BY SESSION. Each write and check session of a research feature's queue appends its `## Session <name>`
// section to `specs/open/features/<feature>/briefs/handoff.md` with `make append`, so the file grows a section a session, and past the md-size bar the
// queue's filing is refused at its end. So an append that would take the handoff to [`BAR`] first moves its whole earlier sections -
// every one before the last `## ` heading, or every one where the line itself opens the next - into the next numbered part,
// `handoff-<n>.md`, and leaves a pointer line naming them where they stood. The session's own section stays whole in the head, the file
// its readers are sent to. One session alone past the bar has nothing earlier to move and is appended, for md-size to name. The head and
// the part are staged, so a session's commit takes both.

use std::path::{Path, PathBuf};

use l7r_records::features::py_parent;

// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
// The md-size bar (`l7r_gate_tree::checks::MD_SIZE_CAP`), which the handoff is held within.
pub const BAR: usize = 20_000;

// Whether `path` is a feature's handoff, `specs/open/features/<feature>/briefs/handoff.md`.
#[must_use]
fn is_handoff(path: &Path) -> bool {
    // the feature's directory in either layout of `specs/`, `specs/open/features/<feature>` or `specs/open/features/<feature>`
    let text = path.to_string_lossy();
    l7r_gate_core::spec_dir::read_in(&text).is_some_and(|r| {
        matches!(r.unit, l7r_records::features::lookup::Unit::Feature(_))
            && r.file == "briefs/handoff.md"
    })
}

// The next part's number: one past the highest `handoff-<n>...md` beside the head.
fn next_number(dir: &Path) -> u32 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let rest = name.strip_prefix("handoff-")?.strip_suffix(".md")?;
            rest.split('-').next()?.parse::<u32>().ok()
        })
        .max()
        .unwrap_or(0)
        + 1
}

// The byte offset of each line of `text` opening `## `.
fn headings(text: &str) -> Vec<usize> {
    let mut at = 0;
    let mut out = Vec::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") {
            out.push(at);
        }
        at += line.len();
    }
    out
}

// Roll the handoff at `path` over before `line` is appended, where the append would take it to [`BAR`]: the part written, or
// none where nothing moved.
//
// # Errors
//
// What the part's or the head's write raised.
pub fn roll(path: &Path, line: &str) -> Result<Option<PathBuf>, String> {
    if !is_handoff(path) {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).unwrap_or_default();
    if text.len() + line.len() < BAR {
        return Ok(None);
    }
    let marks = headings(&text);
    let Some(&first) = marks.first() else {
        return Ok(None);
    };
    let keep = if line.starts_with("## ") {
        text.len()
    } else {
        marks.last().copied().unwrap_or(first)
    };
    if keep == first {
        return Ok(None);
    }
    let dir = py_parent(path);
    let name = format!("handoff-{}.md", next_number(&dir));
    let part = dir.join(&name);
    let moved = &text[first..keep];
    let named: Vec<String> = moved
        .lines()
        .filter(|l| l.starts_with("## "))
        .map(|l| format!("`{l}`"))
        .collect();
    let verb = if named.len() == 1 { "is" } else { "are" };
    let pointer = format!(
        "{} {verb} in [`{name}`]({name}), rolled over under the md-size bar by `make append` (477 T527).\n",
        named.join(", ")
    );
    let fail = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::write(&part, moved).map_err(|e| fail(&part, e))?;
    std::fs::write(
        path,
        format!("{}{pointer}{}", &text[..first], &text[keep..]),
    )
    .map_err(|e| fail(path, e))?;
    // staged where the head stands in a tree, so the session's commit takes the part with the head; outside one, nothing to stage
    let _ = l7r_gate_core::record::repo::git(&dir, &["add", "--", "handoff.md", &name]);
    Ok(Some(part))
}
