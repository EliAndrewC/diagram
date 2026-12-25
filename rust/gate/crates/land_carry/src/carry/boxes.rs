// A conflicted `specs/open/features/*/tasks.md` keeps every open box's lines under it: the lines following a box - its `      research: rendering`,
// or a physical task's five boxes - stay with that box.
//
// The same words stand under every box, so git's own conflict block can end between a box and the line under it, and keeping both sides
// of the block then leaves the box bare. The carry's own merge of a tasks.md keeps theirs by block (`super::both`). What this adds:
// after the merge, an open box left bare that either side holds with lines under it takes them back, the clone's first ([`restored`]).
// That includes a box whose lines the clone had already lost, where the builder's tree still has them. It is asked of the tasks.md the
// carry resolved and of one git merged cleanly, beside a conflict or in a pick with none (`super::clean_boxes`).
//
// Don't merge the sides with a box and its lines joined as one line: that stops merges the line merge resolves, because an edit of a
// box on one side then meets an added box on the other as a hunk both sides changed.

// Does `line` continue the list line over it?
fn under(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

// The lines under each open box of `text`: `(the box's line, the lines under it)`, a bare box left out.
fn held(text: &str) -> Vec<(&str, String)> {
    let mut out: Vec<(&str, String)> = Vec::new();
    let mut open = false;
    for line in text.split_inclusive('\n') {
        match out.last_mut() {
            Some(last) if open && under(line) => last.1.push_str(line),
            _ => {
                open = line.starts_with("- [ ] ");
                if open {
                    out.push((line, String::new()));
                }
            }
        }
    }
    out.retain(|(_, lines)| !lines.is_empty());
    out
}

// `merged` with each bare open box given the lines a side holds under it, the first side's first.
pub(super) fn restored(merged: &str, sides: [&str; 2]) -> String {
    let known: Vec<(&str, String)> = sides.iter().flat_map(|s| held(s)).collect();
    let mut out = String::new();
    let mut lines = merged.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        out.push_str(line);
        let bare = line.starts_with("- [ ] ") && !lines.peek().is_some_and(|next| under(next));
        if let Some((_, under)) = known
            .iter()
            .find(|(open, _)| bare && open.trim_end() == line.trim_end())
        {
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(under);
        }
    }
    out
}
