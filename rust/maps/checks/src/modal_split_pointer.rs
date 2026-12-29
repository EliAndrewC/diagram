// The map pop-ups' (modals') checks count the pointer a split leaves as a listing. When a research page is split, the text that moves
// leaves an `<a class="moved">` pointer on the page it left, and a page reached through a listed page's pointer counts as listed (guideline
// M14, on a pop-up's references). So an `Entry:` line that names the page the text left is clean, and a split makes no work on the pop-ups.
// Without the rule, `modal-research` reports every such pop-up as a fault.
//
// An agent file is prose, so what this proves is that the rule is written where each agent reads it. M14 stands in its source
// (`map-data/interactive/modals/references.md`), in `modal-research`'s generated copy (`make agent-sync`) and in that agent's own REFERENCES
// contract. Guideline D5, on the drawing pages a pop-up links, stands in its source (`map-data/interactive/modals/depiction.md`), in
// `modal-depiction`'s copy and in that agent's LINKS contract. Each check carries only the rules it judges by, so `modal-form`, which
// judges neither, has neither.
//
// D5 carries the split's rule for the `Drawing:` line. A split adds its target page to each pop-up whose `Drawing:` names the source and
// whose Depiction states a moved block, mechanically and owing nothing (`make modal-triage`, `record::modals::split_links`). Without the
// rule, `modal-depiction` would read the target as a link that is missing.

use std::path::Path;

use karo_gate_tree::scans::read;

#[cfg(test)]
mod tests;

// The files whose M14 must carry the split pointer's rule, and those whose D5 must.
pub(super) const M14: [&str; 2] = [
    "map-data/interactive/modals/references.md",
    ".claude/agents/modal-research.md",
];
pub(super) const D5: [&str; 2] = [
    "map-data/interactive/modals/depiction.md",
    ".claude/agents/modal-depiction.md",
];

// The paragraph of `text` opening `head`, from it to the next blank line.
fn para<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    let at = text.find(head)?;
    let rest = &text[at..];
    Some(rest.find("\n\n").map_or(rest, |end| &rest[..end]))
}

// The M14 guideline's paragraph in `text`.
fn m14(text: &str) -> Option<&str> {
    para(text, "**M14.")
}

// Each of `texts` ((path, text)) whose M14 does not count a `moved` pointer as a listing, naming its fix.
pub(super) fn missing(texts: &[(&str, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    for (path, text) in texts {
        let holds = |part: &str| part.contains("<a class=\"moved\"") && part.contains("split");
        if M14.contains(path) && !m14(text).is_some_and(holds) {
            bad.push(format!("{path}: its M14 does not count a split's `<a class=\"moved\">` pointer as a listing - restore the clause in map-data/interactive/modals/references.md's M14 and run make agent-sync (451 T184, ask:t184-split-entry-references)"));
        }
        if D5.contains(path) && !para(text, "**D5.").is_some_and(holds) {
            bad.push(format!("{path}: its D5 does not say a split adds its `<a class=\"moved\">` target to the `Drawing:` line - restore the clause in map-data/interactive/modals/depiction.md's D5 and run make agent-sync (451 T234)"));
        }
        if path.ends_with("modal-depiction.md") && !para(text, "**LINKS** (D5").is_some_and(holds) {
            bad.push(format!("{path}: its LINKS contract does not say a split adds its `<a class=\"moved\">` target to the `Drawing:` line - restore the clause (451 T234)"));
        }
        if path.ends_with("modal-research.md") {
            let contract = text.find("**REFERENCES** (M14)").map(|at| &text[at..]);
            let para = contract.map(|c| c.find("\n\n").map_or(c, |end| &c[..end]));
            if !para.is_some_and(holds) {
                bad.push(format!("{path}: its REFERENCES contract does not count a split's `<a class=\"moved\">` pointer as a listing - restore the clause (451 T184)"));
            }
        }
    }
    bad
}

// The scan over the guidelines and the agents' files.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let texts: Vec<(&str, String)> = M14
        .iter()
        .chain(&D5)
        .map(|f| (*f, read(&root.join(f))))
        .collect();
    missing(&texts)
}
