// A process ident's history in parts (477 T695): history.md is held to the md-size bar as any .md is, so once an entry would carry
// it past, its oldest entries move whole - each `## ` heading with its bullets - into `history/<nn>.md`, numbered from 01, oldest
// first, history.md keeping the newest. Every reader of the history (the capture rule, `--history-gaps`, the measurement rule,
// the format check, the process-format bundle and the decision quiz) reads the parts and history.md as one, in that order.
// WHY: 477 T633's required entry took POOL_TREES_KEPT_BUSY/history.md to 21,606 bytes and its hand-in was refused, while every
// one of those readers read history.md alone, so no split was accepted.

use std::path::Path;

// The parts' directory beside history.md.
pub(in crate::checks) const PARTS: &str = "history";

// Each file of `dir`'s history, its path under `dir` and its text: the `.md` parts in name order, then history.md; a file that
// cannot be read is left out.
pub(in crate::checks) fn files(dir: &Path) -> Vec<(String, String)> {
    let mut parts: Vec<String> = std::fs::read_dir(dir.join(PARTS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".md"))
        .map(|n| format!("{PARTS}/{n}"))
        .collect();
    parts.sort();
    parts.push("history.md".to_owned());
    parts
        .into_iter()
        .filter_map(|rel| Some((std::fs::read_to_string(dir.join(&rel)).ok()?, rel)))
        .map(|(text, rel)| (rel, text))
        .collect()
}

// `dir`'s history as one text, the parts first; "" where it has none.
pub(in crate::checks) fn text(dir: &Path) -> String {
    join(files(dir))
}

// The texts of a history's files, each `(path, text)`, joined parts first and history.md last, whatever order they come in.
pub(in crate::checks) fn join(mut files: Vec<(String, String)>) -> String {
    files.sort_by_key(|(rel, _)| {
        (
            rel.ends_with("history.md") && !rel.contains("/history/"),
            rel.clone(),
        )
    });
    files
        .into_iter()
        .map(|(_, t)| t)
        .collect::<Vec<_>>()
        .join("\n")
}

// Whether `rel`, a path under an ident's directory, is of its history: history.md or a part.
pub(in crate::checks) fn holds(rel: &Path) -> bool {
    rel == Path::new("history.md") || rel.starts_with(PARTS)
}
