// The steps a builder goes through as the tree holds them: the default recipe of `make builder-checks`, the hand-in's sources, the
// brief's sources, the files a builder reads and the files the brief points one to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_rustc_base::blanked;

const HAND_IN: &str = "rust/gate/crates/land_hand_in/src";
const BRIEF: &str = "rust/gate/crates/task_brief/src/builder_brief";
// What a task's procedure says reaches the builders of that kind alone, in place of the default's steps, so a document it names is no step
// of the others.
const OF_A_KIND: &str = "procedure.rs";
// Where the recipe of `make builder-checks` may stand.
const RECIPES: [&str; 2] = ["Makefile", "scripts/make/builder-checks.mk"];
const READ: &str = "docs/instructions/builder";
// A page named here by its path goes in two landings: promotion judges with `develop`'s build of this file, which opens the page still. First
// this stops naming it, then the page is deleted (check-4595).
const AGENT: &str = ".claude/agents/builder.md";

// A document a builder is given: the make targets it names, and the bytes of what it tells: a line citing a process decision names the
// rule beside it and adds none, so it is not counted (check-3923, 2026-12-25: five such citations made the batch red).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    pub commands: BTreeSet<String>,
    pub bytes: Option<u64>,
    pub points: BTreeMap<String, Pointed>,
}

// A file the brief points a builder to: a document it names, by its path, or one it writes for the builder, by the source under `BRIEF`
// that writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pointed {
    // the bytes a document tells
    Document(u64),
    // the letters of the source's own words, spaces not counted: the file itself is made anew for each builder
    Written(u64),
}

impl Pointed {
    fn size(self) -> u64 {
        match self {
            Self::Document(n) | Self::Written(n) => n,
        }
    }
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
    let of = karo_text::regex::build(pattern).expect("a pattern of this file");
    of.captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .collect()
}

// Where the text of a builder's steps is read: the tree as it stands or, with `old`, as it stood at a revision, given every file that
// has moved since.
#[derive(Clone, Copy)]
struct Tree<'a> {
    root: &'a Path,
    old: Option<(&'a str, &'a [String])>,
}

impl Tree<'_> {
    // A file the revision lacked says nothing.
    fn text(&self, rel: &str) -> Result<String, String> {
        match self.old {
            Some((rev, moved)) if moved.iter().any(|m| m == rel) => {
                Ok(karo_gate_core::record::repo::git_show(self.root, rev, rel).unwrap_or_default())
            }
            _ => read(&self.root.join(rel)),
        }
    }

    // The files under `dir` ending in `ext`, tests left out, those taken out since the revision too.
    fn files(&self, dir: &str, ext: &str) -> Vec<String> {
        let held = files(&self.root.join(dir), ext).into_iter();
        let named = |f: PathBuf| {
            f.strip_prefix(self.root)
                .unwrap_or(&f)
                .display()
                .to_string()
        };
        let mut out: BTreeSet<String> = held.map(named).collect();
        let moved = self.old.map_or(&[][..], |(_, moved)| moved);
        let ours = |m: &&String| {
            let within = m.strip_prefix(dir).and_then(|r| r.strip_prefix('/'));
            within
                .is_some_and(|r| r.ends_with(ext) && !r.split('/').any(|p| p.starts_with("tests")))
        };
        out.extend(moved.iter().filter(ours).cloned());
        out.into_iter().collect()
    }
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
    let tree = Tree { root, old: None };
    let mut ran = Ran {
        steps: recipe(&expanded(root)?),
        told: BTreeMap::new(),
    };
    let handed = hand_ins(tree)?;
    if ran.steps.is_empty() || handed.is_empty() {
        return Err(format!("no step was found in the recipe of make builder-checks, or none under {HAND_IN}: what is read there has moved, so mend {}\n", file!()));
    }
    ran.steps.extend(handed);
    ran.told.insert("brief".to_owned(), brief(tree)?);
    let mut docs = files(&root.join(READ), ".md");
    if docs.is_empty() {
        return Err(format!("no file a builder reads was found under {READ}: what is read there has moved, so mend {}\n", file!()));
    }
    let agent = root.join(AGENT);
    if !agent.exists() {
        return Err(format!("{AGENT} is gone, and the tool that judges opens it by name: put it back, land {} without the name, and delete the page once develop holds that\n", file!()));
    }
    docs.push(agent);
    for f in docs {
        let text = read(&f)?;
        let name = f.strip_prefix(root).unwrap_or(&f).display().to_string();
        ran.told.insert(format!("read: {name}"), page(&text));
    }
    Ok(ran)
}

// The hand-in's steps, all its sources together.
fn hand_ins(tree: Tree) -> Result<BTreeSet<String>, String> {
    let mut sources = Vec::new();
    for f in tree.files(HAND_IN, ".rs") {
        sources.push((spoken(&tree.text(&f)?), f.ends_with("/hand_in.rs")));
    }
    // a function of one source is called in another, so all are read for them first
    let timers: BTreeSet<String> = sources.iter().flat_map(|(s, _)| timers(s)).collect();
    let steps = sources
        .iter()
        .flat_map(|(s, asks)| hand_in(s, &timers, *asks));
    Ok(steps.collect())
}

// The functions of a source of the hand-in that are given the name of a step, by their parameter `step: &str`: each writes that step's line,
// or hands it on to one that does. A method is another log's (`Steps::begin`). They are found and not listed, since a line moved into a new one (`after_end`, S2403) went unread.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn timers(code: &str) -> Vec<String> {
    found(r"\bfn (\w+)(?:<\w+>)?\((?!&self)[^{;]*?\bstep: &str", code)
}

// The lines of a source that are no comment.
fn spoken(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .fold(String::new(), |a, l| a + l + "\n")
}

// What the brief tells a builder: the commands it names and the files it points to.
fn brief(tree: Tree) -> Result<Told, String> {
    let mut all = tree.text(&format!("{BRIEF}.rs"))?;
    let mut points = pointed(tree, &all);
    for f in tree.files(BRIEF, ".rs") {
        let text = tree.text(&f)?;
        if !f.ends_with(OF_A_KIND) {
            points.extend(pointed(tree, &text));
        }
        points.extend(written(tree, &f, &text));
        all += &text;
    }
    Ok(Told {
        commands: commands(&spoken(&all)),
        bytes: None,
        points,
    })
}

// What the change since `rev` itself adds to the two commands and to the brief: the steps, the commands and the files pointed to that
// `rev` lacked, and each of those files that grew. Pages are not among them: [`page`] is asked of each.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
pub(super) fn added(root: &Path, rev: &str) -> Result<Ran, String> {
    use karo_gate_core::record::repo::{git_out, git_show};
    let brief_top = format!("{BRIEF}.rs");
    let specs = [HAND_IN, BRIEF, &brief_top, "docs", RECIPES[0], RECIPES[1]];
    let since = karo_base::untracked::since(root, rev);
    let mut args = vec!["diff", "--name-only", "--no-renames"];
    args.extend(since.iter().map(String::as_str));
    args.push("--");
    args.extend(specs);
    let named = git_out(root, &args);
    let mut moved: Vec<String> = named.lines().map(str::to_owned).collect();
    moved.extend(karo_base::untracked::under(root, &specs));
    let mut ran = Ran::default();
    if moved.is_empty() {
        return Ok(ran);
    }
    let now = Tree { root, old: None };
    let was = Tree {
        root,
        old: Some((rev, &moved)),
    };
    if moved.iter().any(|m| m.starts_with(HAND_IN)) {
        ran.steps = &hand_ins(now)? - &hand_ins(was)?;
    }
    if moved.iter().any(|m| RECIPES.contains(&m.as_str())) {
        let old = RECIPES.map(|f| git_show(root, rev, f).unwrap_or_default());
        ran.steps
            .extend(&recipe(&expanded(root)?) - &recipe(&unexpanded(&old.join("\n"))));
    }
    let (mut told, before) = (brief(now)?, brief(was)?);
    told.commands = &told.commands - &before.commands;
    told.points
        .retain(|f, p| before.points.get(f).is_none_or(|b| p.size() > b.size()));
    ran.told.insert("brief".to_owned(), told);
    Ok(ran)
}

// The recipe of `make builder-checks` as `text`, a makefile, writes it, a shell's `$` given back: what a knob holds off is in it too, so
// it says what a revision had, whatever its knobs, without its tree.
fn unexpanded(text: &str) -> String {
    let from = text
        .lines()
        .skip_while(|l| !l.starts_with("builder-checks:"));
    let own = from.skip(1).take_while(|l| l.starts_with('\t'));
    own.collect::<Vec<_>>().join("\n").replace("$$", "$")
}

// Whether `rel` is a page every builder reads.
pub(super) fn is_read(rel: &str) -> bool {
    let within = |p: &str| p.starts_with('/') && !p.starts_with("/tests") && rel.ends_with(".md");
    rel == AGENT || rel.strip_prefix(READ).is_some_and(within)
}

// What a page tells a builder.
pub(super) fn page(text: &str) -> Told {
    Told {
        commands: commands(text),
        bytes: Some(told_bytes(text)),
        points: BTreeMap::new(),
    }
}

// The code of a source, its comments and the tests at its end left out.
fn code(text: &str) -> String {
    let own = text.split("#[cfg(test)]\nmod tests {").next();
    karo_gate_comments::comment_form::strip(own.unwrap_or_default()).unwrap_or_default()
}

// The documents a source of the brief names, but for the pages every builder reads, which have rows of their own.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn pointed(tree: Tree, text: &str) -> BTreeMap<String, Pointed> {
    let named = found(r"\b(docs/[\w/.-]+?\.md)\b", &code(text));
    let ours = named.into_iter().filter(|p| !is_read(p));
    ours.map(|p| {
        let text = tree.text(&p).unwrap_or_default();
        (p, Pointed::Document(told_bytes(&text)))
    })
    .collect()
}

// The file the source at `f` writes for a builder, if it writes one, with the words of the source and of the modules under it.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn written(tree: Tree, f: &str, text: &str) -> Option<(String, Pointed)> {
    let own = code(text);
    if found(r"\b(write\w*|create|rename)\(", &blanked(&own)).is_empty() {
        return None;
    }
    let mut letters = words(&own);
    for part in tree.files(f.trim_end_matches(".rs"), ".rs") {
        letters += words(&code(&tree.text(&part).unwrap_or_default()));
    }
    let name = f.strip_prefix(BRIEF).unwrap_or(f).trim_start_matches('/');
    Some((name.to_owned(), Pointed::Written(letters)))
}

// The letters in the strings of `code`.
fn words(code: &str) -> u64 {
    let blank = blanked(code);
    let said = code.chars().zip(blank.chars()).filter(|(c, b)| c != b);
    said.count() as u64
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

// The line that writes the log the day's costs are read from: this check's own instrument.
const LOG: &str = "measure event-log";

// The steps of an expanded recipe: each verb it asks of the gate, whatever part of the gate answers it, those of its `for step in` list,
// and each other script.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn recipe(text: &str) -> BTreeSet<String> {
    // the gate is asked by its path, or through a function of the recipe that hands its words on to it; a body may hold `}` of its own
    let mut askers = vec![r#""\$g""#.to_owned(), r#"karo-gate\.sh"?"#.to_owned()];
    askers.extend(
        found(r#"\b(\w+)\(\) *\{(?:(?!\(\) *\{).)*?"\$g" "\$@""#, text)
            .iter()
            .map(|f| format!(r"\b{f}")),
    );
    // a verb whose second word is a variable is the `for` list's, below
    let asked = format!(
        r"(?:{}) ([a-z][a-z-]*(?: [a-z][a-z-]*)?)(?![a-z-]| \$)",
        askers.join("|")
    );
    let mut out: BTreeSet<String> = found(&asked, text)
        .into_iter()
        .filter(|s| s != LOG)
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
        if script != "scripts/gates/karo-gate.sh" {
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

// The hand-in's steps one source, its comments left out, holds: each it times, by the event log's own `hand_in_line` or one of `timers`, each
// part of one, and, in the file that asks them (`asks`), each refusal.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn hand_in(code: &str, timers: &BTreeSet<String>, asks: bool) -> BTreeSet<String> {
    let mut names = vec!["hand_in_line"];
    names.extend(timers.iter().map(String::as_str));
    let timed = format!(r#"\b(?:{})\([^";{{]*"([a-z-]+)""#, names.join("|"));
    let mut out = BTreeSet::new();
    for step in found(&timed, code) {
        out.insert(format!("builder-done: {step}"));
    }
    for part in found(r#"\.part\(\s*"([a-z-]+)""#, code) {
        out.insert(format!("builder-done: part {part}"));
    }
    if asks {
        for ask in found(r"\b([a-z_]+)::refusals?\(", code) {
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

    // Asserts BUILDER_STEP_WEIGHED.row_judged.
    #[test]
    fn a_recipe_s_verbs_its_listed_steps_and_its_other_scripts_are_its_steps() {
        let text = "g=\"$top/scripts/gates/karo-gate.sh\"; \"$g\" rust format --changed; X=1 \"$g\" check file-scale .; \\\n\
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

    // Asserts BUILDER_STEP_WEIGHED.row_judged.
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
        let (code, by) = (spoken(text), set(&["stepped", "lined"]));
        assert_eq!(hand_in(&code, &by, false), set(&timed));
        assert!(hand_in(&code, &by, true).contains("builder-done: ask md_size"));
    }

    // Catches a step whose line a function of the hand-in's own writes, one no list names; one given no step's name is none of them.
    // Asserts BUILDER_STEP_WEIGHED.row_judged.
    #[test]
    fn a_function_given_a_step_s_name_is_known_by_its_parameter() {
        let text = "fn lined<T>(\n    f: &Found,\n    step: &str,\n) -> T {}\nfn log_feature(tree: &Path, feature: &str) -> String {}\n\
            fn after_end((tasks, feature): (&str, &str), cwd: &Path, step: &str, began: SystemTime) {}\nfn begin(&self, step: &str) {}";
        assert_eq!(timers(text), ["lined", "after_end"]);
    }

    // Asserts BUILDER_STEP_WEIGHED.row_judged.
    #[test]
    fn a_text_s_commands_are_those_in_code() {
        let text = "Run `make decide`, `timeout 170 make\nplan-delta F=1`, and make none of it.";
        assert_eq!(commands(text), set(&["decide", "plan-delta"]));
    }
}
