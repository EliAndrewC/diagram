// A task lands with the files it names. A landing whose cherry-pick was never begun, or was begun and backed out, would push a
// HEAD that lacks the task's code ([`super::unfinished`] refuses only a pick that still stands). So the first pass refuses a task
// whose own words name a file the landing tree's HEAD does not hold, naming each file and the carry to look for, at the cost of
// one `git ls-tree` a landing.
//
// The words read, and why only these:
// - its own line of the `## Occasions` section (`- none: T<n> - ...`, a bundle's `- none: T<a>, T<b> - ...`, a declaration's tag
//   after its subject, `- <kind>: <subject> - T<n>: ...`; a wrapped continuation joined on): every backquoted path under `rust/`,
//   `scripts/` or `tests/`, and every backquoted `.rs`, `.sh`, `.py` or `.toml` name. Such a line lists the files a task touched,
//   never one it only read. A short name (`audit/held.rs`, `tests/idle.rs`) is held where any file under those three ends with it
//   by whole components, so a line's relative names are not refused falsely.
// - its plan sections (`### T<n> ...`, a bundle's `### T<a>, T<b> ...`) only where they name a path as new: "`<path>`, new" or
//   "(`<path>` (new", or "a new module|file|test|suite|crate|script|guard|binary `<path>`" (`::item` dropped). A section also
//   names files the task read, deleted or moved and other tasks' files, so any other path in it proves nothing: some 6% of the
//   paths one feature's done sections name are rightly absent from HEAD.
//
// There is no escape. A false refusal comes from a line that misnames a file, and restating the line answers it: where a claim
// and the code differ, the claim is what is mended (`docs/process/feature-work/part-2.md`).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::splitlines;

use super::Land;

// The trees a full path names.
const TREES: [&str; 3] = ["rust/", "scripts/", "tests/"];
// A path a line or section names: under one of `TREES`, an item after `::` left off.
const PATH: &str = r"`((?:rust|scripts|tests)/[^`\s*<>{}]+?)(?:::[^`]*)?`";

static SECTION: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?ms)^## Occasions\s*$(?P<body>.*?)(?=^## |\z)"));
static LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^- [a-z-]+:\s*(?P<arg>.*)$"));
static TOKEN: LazyLock<Regex> = LazyLock::new(|| re(r"`([^`\s*<>{}$=]+)`"));
static SOURCE: LazyLock<Regex> = LazyLock::new(|| re(r"\.(?:rs|sh|py|toml)$"));
static NEW: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        re(&format!(r"{PATH},? \(?new\b")),
        re(&format!(
            r"\b[Nn]ew (?:module|file|test file|test|suite|crate|script|guard|binary)s?,? (?:\w+ )?{PATH}"
        )),
    ]
});

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The files of a tree, and every directory above them.
pub struct Held {
    pub files: BTreeSet<String>,
    pub dirs: BTreeSet<String>,
}

impl Held {
    // From `git ls-tree -r --name-only -z`'s output.
    pub fn of(listing: &str) -> Self {
        let files: BTreeSet<String> = listing
            .split('\0')
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .collect();
        let dirs = files
            .iter()
            .flat_map(|f| f.match_indices('/').map(|(i, _)| f[..i].to_owned()))
            .collect();
        Self { files, dirs }
    }

    // Whether `named` is a file or directory of the tree, or the end, by whole components, of a file under one of `TREES`.
    fn holds(&self, named: &str) -> bool {
        let named = named.trim_end_matches('/');
        let tail = format!("/{named}");
        self.files.contains(named)
            || self.dirs.contains(named)
            || self
                .files
                .iter()
                .any(|f| TREES.iter().any(|t| f.starts_with(t)) && f.ends_with(&tail))
    }
}

// Whether `text` opens with a list of task ids holding `task` (`T299, T282 - ...`).
fn leads_with(text: &str, task: &str) -> bool {
    text.split_whitespace()
        .map(|w| w.trim_end_matches([',', ':', ';', '.']))
        .take_while(|w| {
            w.len() > 1 && w.starts_with(['T', 'S']) && w[1..].chars().all(|c| c.is_ascii_digit())
        })
        .any(|w| w == task)
}

// The `## Occasions` section of `text`, a line's end before it; "" where it has none.
pub(super) fn occasions(text: &str) -> String {
    let found = SECTION.captures(text).ok().flatten();
    found.map_or_else(String::new, |c| format!("\n{}", &c[0]))
}

// `task`'s own lines of a feature's `## Occasions`, each with its wrapped continuation joined on.
fn own_lines(text: &str, task: &str) -> Vec<String> {
    let Some(c) = SECTION.captures(text).ok().flatten() else {
        return Vec::new();
    };
    let mut lines: Vec<String> = Vec::new();
    let mut open = false;
    for line in splitlines(c.name("body").map_or("", |m| m.as_str())) {
        if line.starts_with("- ") {
            lines.push(line.to_owned());
            open = true;
        } else if open && line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push(' ');
                last.push_str(line.trim());
            }
        } else {
            open = false;
        }
    }
    lines
        .into_iter()
        .filter(|l| {
            let arg = LINE
                .captures(l)
                .ok()
                .flatten()
                .map_or(String::new(), |c| c["arg"].to_owned());
            leads_with(&arg, task)
                || arg
                    .split_once(" - ")
                    .is_some_and(|(_, tag)| leads_with(tag, task))
        })
        .collect()
}

// `task`'s own sections of a plan.md: each `### ` heading whose ids hold it, to the next `### ` heading.
fn own_sections(plan_md: &str, task: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut ours = false;
    for line in splitlines(plan_md) {
        if let Some(heading) = line.strip_prefix("### ") {
            ours = leads_with(heading, task);
            if ours {
                out.push(String::new());
            }
        }
        if let Some(section) = out.last_mut().filter(|_| ours) {
            section.push_str(line);
            section.push('\n');
        }
    }
    out
}

// The files `task`'s own words name that `held` does not hold, in order, each once: its Occasions line's, then its sections' new ones.
pub(super) fn missing(tasks_md: &str, plan_md: &str, task: &str, held: &Held) -> Vec<String> {
    // the section stands in the plan; a feature of before S1536 has it in its tasks.md
    let lines = [plan_md, tasks_md].map(|text| own_lines(text, task));
    let lined = lines.into_iter().flatten().flat_map(|l| {
        TOKEN
            .captures_iter(&l)
            .map_while(Result::ok)
            .map(|c| c[1].trim_end_matches([':', ',', ';', '.']).to_owned())
            .filter(|t| {
                TREES.iter().any(|p| t.starts_with(p)) || SOURCE.is_match(t).unwrap_or(false)
            })
            .collect::<Vec<_>>()
    });
    let sections = own_sections(plan_md, task);
    let new = NEW.iter().flat_map(|r| {
        sections.iter().flat_map(|s| {
            r.captures_iter(s)
                .map_while(Result::ok)
                .map(|c| c[1].to_owned())
                .collect::<Vec<_>>()
        })
    });
    let mut out: Vec<String> = Vec::new();
    for named in lined.chain(new) {
        if !held.holds(&named) && !out.contains(&named) {
            out.push(named);
        }
    }
    out
}

// The refusal's words for `files` missing, '' where none.
pub fn refusal(files: &[String]) -> String {
    if files.is_empty() {
        return String::new();
    }
    let shown: Vec<String> = files.iter().map(|f| format!("`{f}`")).collect();
    format!(
        "its Occasions line or plan section names {} that the landing tree's HEAD does not hold - its code is not carried \
         (451 T270 landed so): `make builder-trees` lists each done commit not carried with its `make carry`; a line that \
         misnames a file is restated",
        shown.join(", ")
    )
}

impl Land {
    // The files of the landing tree's HEAD, read once a landing. At hand-in they are the files of the tree as applied, staged or
    // not, since HEAD is then the base, which lacks every file the work adds.
    pub fn held(&self) -> Result<Held, String> {
        let args: &[&str] = if self.hand_in.borrow().is_some() {
            &["ls-files", "-z", "-co", "--exclude-standard"]
        } else {
            &["ls-tree", "-r", "--name-only", "-z", "HEAD"]
        };
        let (rc, out) = super::unfinished::git(&self.root, args)?;
        if rc != 0 {
            return Err(format!("git ls-tree HEAD: {out}"));
        }
        Ok(Held::of(&out))
    }
}

// The whole plan of the feature `d`, its rolled-over parts and each open task's own file too.
pub(super) fn plan_of(d: &Path) -> String {
    karo_records::features::archive::plan_parts::full(d)
}

// Why `task` of the feature whose whole plan is `plan` may not land for a file it names that HEAD lacks; '' where it may.
pub fn refused(plan: &str, tasks_md: &str, task: &str, held: &Held) -> String {
    refusal(&missing(tasks_md, plan, task, held))
}

#[cfg(test)]
pub mod tests;
