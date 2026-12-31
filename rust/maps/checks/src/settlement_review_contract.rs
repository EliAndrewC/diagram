// The first stage and the verdict record of the three checks that review a map (`settlement-review`, `fix-check` and `glyph-check`), found
// in their own files.
//
// An agent file is prose, so what a test can prove is that the contract is written where the agent reads it, in the order it must run, and
// that the two commands it must run exist. Whether an agent obeys is held by its hook and by the verdict's writer: `make review-verdict`
// reads the gate again itself.

use std::path::Path;

use karo_gate_tree::scans::{makefile, re, read};

const CHECKS: [&str; 3] = ["settlement-review", "fix-check", "glyph-check"];
// The files that must stand: the three contracts and the Makefile, whose targets the contracts name.
const READ: &[&str] = &[
    ".claude/agents/settlement-review.md",
    ".claude/agents/fix-check.md",
    ".claude/agents/glyph-check.md",
    "Makefile",
];

// The `## <heading>` section of `text`, to the next `## ` heading.
fn section<'t>(heading: &str, text: &'t str) -> Option<&'t str> {
    let m = re(&format!(
        r"(?sm)^## {}.*?(?=^## )",
        fancy_regex::escape(heading)
    ))
    .find(text)
    .ok()??;
    Some(m.as_str())
}

fn absent(name: &str, heading: &str) -> String {
    format!("{name}.md has no '## {heading}' section followed by another - restore the section")
}

// The texts by name, and a problem for each file that is gone. The Makefile's holds the targets of the tools' running build, at `tools`, too:
// this project's Makefile includes that build's.
fn load(root: &Path, tools: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let mut texts = Vec::new();
    let mut bad = Vec::new();
    for &path in READ {
        let full = root.join(path);
        if full.is_file() {
            let name = path
                .trim_start_matches(".claude/agents/")
                .trim_end_matches(".md");
            let text = if path == karo_text::makefile::ROOT {
                makefile(root) + "\n" + &makefile(tools)
            } else {
                read(&full)
            };
            texts.push((name.to_owned(), text));
        } else {
            bad.push(format!(
                "{path} is gone - the review contract lives there; restore it"
            ));
        }
    }
    (texts, bad)
}

fn text<'a>(texts: &'a [(String, String)], name: &str) -> &'a str {
    texts
        .iter()
        .find(|(n, _)| n == name)
        .map_or("", |(_, t)| t.as_str())
}

fn first_stage_first(texts: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    for name in CHECKS {
        let t = text(texts, name);
        let (Some(first), Some(output)) = (t.find("## First stage"), t.find("## Output")) else {
            bad.push(format!(
                "{name}.md needs both '## First stage' and '## Output' - restore them"
            ));
            continue;
        };
        if first > output || t.find("## Inputs").is_some_and(|inputs| first > inputs) {
            bad.push(format!("{name}.md: '## First stage' must come before '## Inputs' and '## Output' - move it up, so it runs before any map is read"));
        }
    }
    bad
}

// PROCESS: REVIEW_ON_GREEN_GATE.reviewer_rereads
// A check is dispatched only on a green gate, so its first stage reads the gate once, and again before the verdict.
fn paired_gate(texts: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    for name in CHECKS {
        let Some(stage) = section("First stage", text(texts, name)) else {
            bad.push(absent(name, "First stage"));
            continue;
        };
        for needle in [
            "make review-paired-gate",
            "`green`",
            "NOT-REVIEWABLE",
            "immediately before",
        ] {
            if !stage.contains(needle) {
                bad.push(format!("{name}.md's First stage lost `{needle}` - it reads the paired gate (`make review-paired-gate`), proceeds only on `green`, else answers NOT-REVIEWABLE, and reads it again immediately before the verdict"));
            }
        }
    }
    bad
}

// The canopy's worked example stands beside the question it answers: did a fix's record read the thing complained of.
fn canopy_example(texts: &[(String, String)]) -> Vec<String> {
    let Some(judged) = section("What you judge", text(texts, "fix-check")) else {
        return vec![absent("fix-check", "What you judge")];
    };
    ["proxy", "`source`", "CROWNS", "16.3 ft", "R2"]
        .iter()
        .filter(|t| !judged.contains(**t))
        .map(|t| format!("fix-check.md's What you judge lost `{t}` of the canopy's worked example (feature 240) - put it back"))
        .collect()
}

fn measures_independently(texts: &[(String, String)]) -> Vec<String> {
    match section("First stage", text(texts, "settlement-review")) {
        None => vec![absent("settlement-review", "First stage")],
        Some(s) if !s.contains("right to measure independently") => {
            vec!["settlement-review.md's First stage lost the reviewer's \"right to measure independently\" - put it back".to_owned()]
        }
        Some(_) => Vec::new(),
    }
}

fn verdict_last(texts: &[(String, String)]) -> Vec<String> {
    let tail = |name: &str| {
        let t = text(texts, name);
        t.find("## Output").map_or("", |at| &t[at..])
    };
    let mut bad: Vec<String> = CHECKS
        .iter()
        .filter(|n| !tail(n).contains("make review-verdict UNIT="))
        .map(|n| format!("{n}.md's Output does not write the verdict record - name `make review-verdict UNIT=` there"))
        .collect();
    if !tail("settlement-review")
        .to_lowercase()
        .contains("last act")
    {
        bad.push(
            "settlement-review.md's Output must say the verdict record is the \"last act\""
                .to_owned(),
        );
    }
    for target in ["review-paired-gate", "review-verdict"] {
        if !re(&format!("(?m)^{target}:"))
            .is_match(text(texts, "Makefile"))
            .unwrap_or(false)
        {
            bad.push(format!("neither the Makefile nor the tools' running build has a `{target}:` target, which the review contracts name - restore it"));
        }
    }
    bad
}

// The scan: the contracts stand, each in the order it must run.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let (texts, mut bad) = load(root, &crate::tree_scans::running());
    let asks = [
        first_stage_first,
        paired_gate,
        canopy_example,
        measures_independently,
        verdict_last,
    ];
    bad.extend(asks.iter().flat_map(|ask| ask(&texts)));
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts REVIEW_ON_GREEN_GATE.reviewer_rereads.
    #[test]
    fn a_seeded_contract_is_caught() {
        let dir = crate::scratch("review-contract");
        crate::tests::put(
            &dir,
            ".claude/agents/settlement-review.md",
            "## Output\nx\n## First stage\nmake review-paired-gate\n## End\n",
        );
        crate::tests::put(
            &dir,
            ".claude/agents/glyph-check.md",
            "## Inputs\n## First stage\n## Output\n",
        );
        crate::tests::put(&dir, "Makefile", "include $(MAKE_PARTS)x.mk\n");
        crate::tests::put(&dir, "scripts/make/x.mk", "review-verdict:\n");
        let (texts, gone) = load(&dir, Path::new(""));
        assert_eq!(
            gone,
            [".claude/agents/fix-check.md is gone - the review contract lives there; restore it"]
        );
        let order = first_stage_first(&texts);
        assert!(
            order[0].starts_with("settlement-review.md: '## First stage' must come before")
                && order[1].starts_with("fix-check.md needs both")
        );
        assert!(order[2].starts_with("glyph-check.md: '## First stage' must come before"));
        let gate = paired_gate(&texts);
        assert!(
            gate[0].contains("lost ``green``")
                && gate[3].starts_with("fix-check.md has no '## First stage'")
        );
        assert!(gate[4].starts_with("glyph-check.md's First stage lost `make review-paired-gate`"));
        assert_eq!(
            canopy_example(&texts),
            [absent("fix-check", "What you judge")]
        );
        let judged = vec![(
            "fix-check".to_owned(),
            "## What you judge\nproxy `source` CROWNS R2\n## Output\n".to_owned(),
        )];
        assert_eq!(canopy_example(&judged), ["fix-check.md's What you judge lost `16.3 ft` of the canopy's worked example (feature 240) - put it back"]);
        assert!(measures_independently(&texts)[0].contains("right to measure independently"));
        assert_eq!(
            measures_independently(&[]),
            [absent("settlement-review", "First stage")]
        );
        let last = verdict_last(&texts);
        assert_eq!(last.len(), 5, "{last:?}");
        assert!(last[3].contains("\"last act\"") && last[4].contains("`review-paired-gate:`"));
        // a target of the running build's Makefile counts
        let tools = crate::scratch("review-contract-running");
        crate::tests::put(&tools, "Makefile", "include $(MAKE_PARTS)reviews.mk\n");
        crate::tests::put(&tools, "scripts/make/reviews.mk", "review-paired-gate:\n");
        let served = verdict_last(&load(&dir, &tools).0);
        assert_eq!(served, last[..4]);
    }
}
