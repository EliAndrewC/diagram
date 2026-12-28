// The steps a builder goes through as the tree holds them: the default recipe of `make builder-checks`, the hand-in's sources, the
// brief's sources and the files a builder reads.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const HAND_IN: &str = "rust/gate/crates/land_hand_in/src";
const BRIEF: &str = "rust/gate/crates/task_brief/src/builder_brief";
const READ: &str = "docs/instructions/builder";
const AGENT: &str = ".claude/agents/builder.md";
const REPORT: &str = "docs/instructions/builder-report-format.md";

// A document a builder is given: the make targets it names, and the bytes of what it tells: a line citing a process decision names the
// rule beside it and adds none, so it is not counted (check-3923, 2026-12-25: five such citations made the batch red).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    pub commands: BTreeSet<String>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Default)]
pub(super) struct Ran {
    // The steps of the two commands, as the list names them.
    pub steps: BTreeSet<String>,
    // The brief and the files, by the list's name.
    pub told: BTreeMap<String, Told>,
}

// Each first group `pattern` captures in `text`.
fn found(pattern: &str, text: &str) -> Vec<String> {
    let of = l7r_text::regex::build(pattern).expect("a pattern of this file");
    of.captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .collect()
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

// The files under `dir` ending in `ext`, tests left out.
fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if name.starts_with("tests") {
            continue;
        }
        if path.is_dir() {
            out.extend(files(&path, ext));
        } else if name.ends_with(ext) {
            out.push(path);
        }
    }
    out.sort();
    out
}

// Every step the tree at `root` holds.
//
// # Errors
//
// A source that cannot be read, or none of a kind found: a check that finds no step would be green over anything.
pub(super) fn steps(root: &Path) -> Result<Ran, String> {
    let mut ran = Ran {
        steps: recipe(&expanded(root)?),
        told: BTreeMap::new(),
    };
    let checks = ran.steps.len();
    for f in files(&root.join(HAND_IN), ".rs") {
        ran.steps
            .extend(hand_in(&read(&f)?, f.ends_with("hand_in.rs")));
    }
    if checks == 0 || ran.steps.len() == checks {
        return Err(format!("no step was found in the recipe of make builder-checks, or none under {HAND_IN}: what is read there has moved, so mend {}\n", file!()));
    }
    let mut brief = read(&root.join(format!("{BRIEF}.rs")))?;
    for f in files(&root.join(BRIEF), ".rs") {
        brief += &read(&f)?;
    }
    let spoken: String = brief
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .fold(String::new(), |a, l| a + l + "\n");
    let told = Told {
        commands: commands(&spoken),
        bytes: None,
    };
    ran.told.insert("brief".to_owned(), told);
    let mut docs = files(&root.join(READ), ".md");
    if docs.is_empty() {
        return Err(format!("no file a builder reads was found under {READ}: what is read there has moved, so mend {}\n", file!()));
    }
    docs.extend([root.join(AGENT), root.join(REPORT)]);
    for f in docs {
        let text = read(&f)?;
        let name = f.strip_prefix(root).unwrap_or(&f).display().to_string();
        ran.told.insert(format!("read: {name}"), page(&text));
    }
    Ok(ran)
}

// Whether `rel` is a page every builder reads.
pub(super) fn is_read(rel: &str) -> bool {
    let within = |p: &str| p.starts_with('/') && !p.starts_with("/tests") && rel.ends_with(".md");
    rel == AGENT || rel == REPORT || rel.strip_prefix(READ).is_some_and(within)
}

// What a page tells a builder.
pub(super) fn page(text: &str) -> Told {
    Told {
        commands: commands(text),
        bytes: Some(told_bytes(text)),
    }
}

// The bytes of `text` without its lines that only cite a process decision.
fn told_bytes(text: &str) -> u64 {
    let cites = |l: &str| l.starts_with("<!-- PROCESS: ") && l.trim_end().ends_with("-->");
    let told = text.split_inclusive('\n').filter(|l| !cites(l));
    told.map(|l| l.len() as u64).sum()
}

// The recipe of `make builder-checks` as make would run it, with no knob set: a step behind a knob that is off is not in it.
fn expanded(root: &Path) -> Result<String, String> {
    let mut make = Command::new("make");
    make.args(["-n", "--no-print-directory", "builder-checks", "CRATE=x"])
        .current_dir(root);
    for (k, _) in std::env::vars_os() {
        let name = k.to_string_lossy();
        if name.starts_with("BUILDER_")
            || ["MAKEFLAGS", "MFLAGS", "MAKELEVEL", "MAKEFILES"].contains(&&*name)
        {
            make.env_remove(&k);
        }
    }
    let done = make
        .output()
        .map_err(|e| format!("make -n builder-checks: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "make -n builder-checks failed: {}\n",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

// The steps of an expanded recipe: each verb it asks of the gate, those of its `for step in` list, and each other script.
fn recipe(text: &str) -> BTreeSet<String> {
    // the gate is asked by its path, or through a function of the recipe that hands its words on to it
    let mut askers = vec![r#""\$g""#.to_owned()];
    askers.extend(
        found(r#"\b(\w+)\(\) *\{[^}]*"\$g" "\$@""#, text)
            .iter()
            .map(|f| format!(r"\b{f}")),
    );
    let asked = format!("(?:{}) ((?:rust|check) [a-z][a-z-]*)", askers.join("|"));
    let mut out: BTreeSet<String> = found(&asked, text)
        .into_iter()
        .map(|s| format!("builder-checks: {s}"))
        .collect();
    for listed in found(r#"for step in ((?:"[^"]*" *|[a-z-]+ *)+);"#, text) {
        for step in found(r#""([^"]+)""#, &listed)
            .into_iter()
            .chain(bare(&listed))
        {
            out.insert(format!("builder-checks: rust {step}"));
        }
    }
    for script in found(r"(scripts/[\w./-]+\.sh)", text) {
        if script != "scripts/gates/l7r-gate.sh" {
            out.insert(format!("builder-checks: {script}"));
        }
    }
    out
}

// The words of a `for` list that stand outside quotes.
fn bare(listed: &str) -> Vec<String> {
    let outside: String = listed.split('"').step_by(2).collect::<Vec<_>>().join(" ");
    outside.split_whitespace().map(str::to_owned).collect()
}

// The hand-in's steps one source holds: each it times, each part of one, and, in the file that asks them (`asks`), each refusal.
fn hand_in(text: &str, asks: bool) -> BTreeSet<String> {
    let code: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .fold(String::new(), |a, l| a + l + "\n");
    let mut out = BTreeSet::new();
    for step in found(
        r#"\b(?:stepped|lined|hand_in_line)\([^";{]*"([a-z-]+)""#,
        &code,
    ) {
        out.insert(format!("builder-done: {step}"));
    }
    for part in found(r#"\.part\(\s*"([a-z-]+)""#, &code) {
        out.insert(format!("builder-done: part {part}"));
    }
    if asks {
        for ask in found(r"\b([a-z_]+)::refusals?\(", &code) {
            out.insert(format!("builder-done: ask {ask}"));
        }
    }
    out
}

// The make targets a text names as commands: in a code span, or after a `timeout`'s seconds.
fn commands(text: &str) -> BTreeSet<String> {
    found(r"(?:`|timeout \d+\s+)make\s+([a-z][a-z0-9-]+)", text)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(words: &[&str]) -> BTreeSet<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn a_recipe_s_verbs_its_listed_steps_and_its_other_scripts_are_its_steps() {
        let text = "g=\"$top/scripts/gates/l7r-gate.sh\"; \"$g\" rust format --changed; X=1 \"$g\" check file-scale .; \\\n\
            for step in \"test --reaching\" \"check --dependents\" lint ; do \"$g\" rust $step; done; bash scripts/new/step.sh";
        let want = set(&[
            "builder-checks: rust format",
            "builder-checks: check file-scale",
            "builder-checks: rust test --reaching",
            "builder-checks: rust check --dependents",
            "builder-checks: rust lint",
            "builder-checks: scripts/new/step.sh",
        ]);
        assert_eq!(recipe(text), want);
    }

    #[test]
    fn a_hand_in_s_timed_steps_parts_and_refusals_are_its_steps_and_a_comment_s_are_not() {
        let text = "// stepped(f, \"told\", began, 0);\nsuper::stepped(hand.f, \"carry\", began, 0);\nlined(f, \"base\", || x)\n\
            f.part(\"sweep\", began);\nphase::hand_in_line(&root, (&feature, &tasks), \"lane-start\", began, 0);\nreasons.extend(md_size::refusal(own));";
        let timed = [
            "builder-done: carry",
            "builder-done: base",
            "builder-done: part sweep",
            "builder-done: lane-start",
        ];
        assert_eq!(hand_in(text, false), set(&timed));
        assert!(hand_in(text, true).contains("builder-done: ask md_size"));
    }

    #[test]
    fn a_text_s_commands_are_those_in_code() {
        let text = "Run `make decide`, `timeout 170 make\nplan-delta F=1`, and make none of it.";
        assert_eq!(commands(text), set(&["decide", "plan-delta"]));
    }
}
