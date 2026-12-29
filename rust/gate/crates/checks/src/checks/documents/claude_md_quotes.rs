// Every phrase that a guard, a script, an agent file, the settings or the Makefile quotes from a CLAUDE.md is still in that CLAUDE.md. The
// gate's own crates (`rust/gate/`) are not read.
//
// CLAUDE.md is kept to a core that is always loaded and an index, its detail moved into topic documents, so a section can leave it while a
// refusal still sends a session to `CLAUDE.md "Session clones"`. The session would then look for a section that is not there.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use super::{files_in, files_under, re, read, rel};

const QUOTE: &str =
    r#"((?:[\w./-]+/)?CLAUDE\.md)`?[,:]?\s*(?:[-(]\s*)?\\?["']([A-Z][^"'\\\n]{3,80}?)\\?["']"#;
static NESTED: LazyLock<[&str; 4]> = LazyLock::new(|| {
    [
        "research/CLAUDE.md",
        "tests/CLAUDE.md",
        l7r_text::data_dir::path("CLAUDE.md"),
        "scripts/CLAUDE.md",
    ]
});

// The tooling that may quote a CLAUDE.md: the scripts' shell, Python and text files, the agent files, the guard's sources, the
// settings and the Makefile.
fn sources(root: &Path) -> Vec<PathBuf> {
    let scripts = root.join("scripts");
    let mut out: Vec<PathBuf> = [".sh", ".py", ".txt"]
        .iter()
        .flat_map(|s| files_under(&scripts, s))
        .chain(files_in(&root.join(".claude/agents"), ".md"))
        .chain(files_under(&root.join("rust/guard"), ".rs"))
        .filter(|p| !p.components().any(|c| c.as_os_str() == "__pycache__"))
        .chain(
            std::iter::once(".claude/settings.json".to_owned())
                .chain(l7r_text::makefile::files(root))
                .map(|p| root.join(p))
                .filter(|p| p.is_file()),
        )
        .collect();
    out.sort();
    out.dedup();
    out
}

// (the quoting file, the CLAUDE.md it names, the phrase) for each quote in the tooling.
fn quotes(root: &Path) -> Vec<(String, String, String)> {
    let quote = re(QUOTE);
    let mut out = Vec::new();
    for p in sources(root) {
        for caps in quote.captures_iter(&read(&p)).map_while(Result::ok) {
            let name = NESTED
                .iter()
                .find(|n| caps[1].ends_with(*n))
                .unwrap_or(&"CLAUDE.md");
            out.push((
                rel(&p, root),
                (*name).to_owned(),
                l7r_text::py_text::strip(&caps[2]).to_owned(),
            ));
        }
    }
    out
}

fn unresolved(root: &Path) -> Vec<String> {
    quotes(root)
        .into_iter()
        .filter(|(_, name, phrase)| !read(&root.join(name)).to_lowercase().contains(&phrase.to_lowercase()))
        .map(|(src, name, phrase)| format!("{src}: {name} '{phrase}' - a hook or script quotes a CLAUDE.md phrase that file no longer holds; keep the phrase there, or re-aim the quote"))
        .collect()
}

// How many quotes the tooling holds at least: fewer, and the extractor no longer finds them.
// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
const QUOTES_LEAST: usize = 9;

// The scan: the tooling's quotes are found, and each phrase stands in the file it names.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let mut bad = unresolved(root);
    let found = quotes(root).len();
    if found < QUOTES_LEAST {
        bad.push(format!("only {found} quotes of a CLAUDE.md found in the tooling, under {QUOTES_LEAST} - QUOTE no longer matches how they are written: mend it in rust/gate/crates/checks/src/checks/documents/claude_md_quotes.rs"));
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_whose_phrase_moved_out_is_caught() {
        let dir = crate::checks::scratch("claude-md-quotes");
        crate::checks::tests::put(
            &dir,
            "scripts/x-hooks.sh",
            "echo \"(scripts/x-hooks.sh; CLAUDE.md \\\"The worktrees\\\")\"\n",
        );
        crate::checks::tests::put(
            &dir,
            "scripts/__pycache__/y.py",
            "# CLAUDE.md \"The worktrees\"\n",
        );
        crate::checks::tests::put(
            &dir,
            "rust/guard/src/a.rs",
            "// tests/CLAUDE.md \"Running it\"\n",
        );
        // a file the Makefile includes is read as the Makefile is (S1813)
        crate::checks::tests::put(&dir, "Makefile", "include $(MAKE_PARTS)x.mk\n");
        crate::checks::tests::put(&dir, "scripts/make/x.mk", "# CLAUDE.md \"The worktrees\"\n");
        // a crate of the guard's own family is read too
        crate::checks::tests::put(
            &dir,
            "rust/guard/session/src/b.rs",
            "// tests/CLAUDE.md \"Running them\"\n",
        );
        crate::checks::tests::put(
            &dir,
            "tests/CLAUDE.md",
            "## Running it\n\n## Running them\n",
        );
        crate::checks::tests::put(&dir, "CLAUDE.md", "# Project\n\n## The worktrees\n");
        assert_eq!(unresolved(&dir), Vec::<String>::new());
        crate::checks::tests::put(
            &dir,
            "CLAUDE.md",
            "# Project\n\nThe trees moved to docs/layout.md.\n",
        );
        crate::checks::tests::put(&dir, "tests/CLAUDE.md", "## Running it\n");
        let said = unresolved(&dir);
        assert!(said[0].starts_with("rust/guard/session/src/b.rs: "));
        assert!(said[1].starts_with("scripts/make/x.mk: CLAUDE.md 'The worktrees'"));
        assert_eq!(said[2..], ["scripts/x-hooks.sh: CLAUDE.md 'The worktrees' - a hook or script quotes a CLAUDE.md phrase that file no longer holds; keep the phrase there, or re-aim the quote"]);
    }
}
