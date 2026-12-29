// A change to what tooling refuses is written into its process decision, in the same work: otherwise the decision and the code
// drift apart unseen. Read from the delta alone, so nothing standing is refused.
//
// An exit is a line that refuses: in the Rust that `settings.rs` reads, outside test files, a function's code line opening a refusal
// ([`REFUSES`]); in the root `Makefile` and under `scripts/`, a line of shell with `exit 1` or `exit 2`. It is changed where the
// delta adds or removes that line, or one of the condition it stands under, to the nearest `if`, `else`, `while` or `match` arm
// around it (in shell `if`, `elif`, `else`, `while`, `until`, a `case` arm or a line ending in `|| {` or `&& {`, and the lines a `\`,
// `&&`, `||` or `|` joins to the exit's own) - a removed line read in the base's text; a line both added and removed is a line moved, no change. A setting is
// `settings.rs`'s, changed where no file of the delta held its name and initializer at the base, or none holds its name now.
//
// An exit's decisions are the idents its own citations name (in the comments above the function or make target, and inside it;
// for a script's, in the comments above its line, else above the nearest condition around it that has any);
// where it has none, those its file's opening comments name. A setting is governed by its own citation alone. Two things are asked
// where one of them is a new-layout ident (an old-layout one names no rules):
//
// - `--delta` refuses it, where it still stands, cited bare: `<IDENT>.<rule>` is wanted, which `rules.rs` refuses until the rule
//   stands on the decision's card, its directory's CLAUDE.md.
// - The hand-in asks which rule it adds or changes ([`owed`]): the decision's history.md in the same work, naming the task, or the
//   message's line `Rule unchanged: <IDENT> - <why>`. A Rust exit citing nothing, in a file whose opening cites nothing, is asked
//   of every new-layout ident the file cites.
//
// Not seen: a refusal whose words are none of [`REFUSES`]', a condition worked out in another function or by an earlier line that leaves
// (`[ -z "$x" ] && exit 0`), and an exit of a file citing no decision.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::diff::{Reader, Row};

use super::cite::{self, Citation};
use super::settings::Setting;
use super::{capture, changed_since, history, review, rules, settings, streamed, DIR};
use crate::checks::delta_base;
use karo_gate_core::record::repo::cat_blobs;

// A Rust line that refuses: a refusal built or returned, a guard's block, a check's problem, an exit's code.
static REFUSES: LazyLock<Regex> = LazyLock::new(|| {
    build(r"\brefus\w*\s*\(|\bBLOCKED\b|\brefused\b|\bproblems\.push\(|\bprocess::exit\(")
});
static SHELL_EXIT: LazyLock<Regex> = LazyLock::new(|| build(r"\bexit [12]\b"));
// A line opening a condition.
static CONDITION: LazyLock<Regex> =
    LazyLock::new(|| build(r"^(?:\} )?(?:else\b|if\b|while\b|match\b)|=> \{?$|\bif .*=>"));
// A shell line opening a condition its `then` or `do` ends, then one that is whole on its line.
static SHELL_IF: LazyLock<Regex> = LazyLock::new(|| build(r"^[@+-]*(?:if|elif|while|until)\b"));
static SHELL_WHOLE: LazyLock<Regex> =
    LazyLock::new(|| build(r"^else\b|(?:\|\||&&) \{$|^\(?[^\s()][^()]*\)(?:\s|$)"));
static SHELL_THEN: LazyLock<Regex> = LazyLock::new(|| build(r"(?:^|[;\s])(?:then|do)\b"));

// What a shell line's exit is called.
const SHELL: &str = "its exit";
// The message's line answering that no rule changed.
const UNCHANGED: &str = "Rule unchanged:";

fn build(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// How many of the delta's files are read of git at once, which bounds the texts held.
// PROCESS: GUESS
const AT_ONCE: usize = 50;

// One changed exit or setting.
pub(super) struct Exit {
    // `<file>:<line>` and what stands there.
    pub at: String,
    // Its file and its function, setting or line's text, whatever its line's number.
    item: (String, String),
    // Whether it is the base's: taken out, or changed by a removed line alone.
    gone: bool,
    // The new-layout idents it is governed by, each with whether a rule of it is named.
    pub idents: BTreeMap<String, bool>,
}

// The numbers of a side's changed lines, by file.
type Lines = BTreeMap<String, Vec<usize>>;

// The lines the delta adds and, numbered in the base's files, those it removes, by file, a line only moved in neither.
fn moved_apart(root: &Path, base: &str, files: &[String]) -> (Lines, Lines) {
    let mut diff = Diff::of(root, base, files);
    let untracked = karo_base::untracked::under(root, &[]);
    let shown: HashSet<usize> = diff.added.iter().map(|l| l.file).collect();
    let shown: HashSet<String> = shown.into_iter().map(|f| diff.files[f].clone()).collect();
    for file in files.iter().filter(|f| tooling(f) && !shown.contains(*f)) {
        // an untracked file, which no diff shows, is new whole
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        if !text.is_empty() && untracked.contains(file) {
            diff.files.push(file.clone());
            let file = diff.files.len() - 1;
            let all = text.lines().enumerate();
            diff.added
                .extend(all.map(|(n, l)| Line::at(file, n + 1, l)));
        }
    }
    let Diff {
        files,
        added,
        mut removed,
    } = diff;
    // the removed lines of one text side by side, in the diff's order: each added line of that text takes the first not yet taken
    removed.sort_by_key(|l| l.text);
    let mut taken = vec![false; removed.len()];
    let mut next: HashMap<u64, usize> = HashMap::new();
    let (mut new, mut old) = (Lines::new(), Lines::new());
    // asked once a file: a diff has over a million lines
    let read: Vec<bool> = files.iter().map(|f| tooling(f)).collect();
    let keep = |out: &mut Lines, l: &Line| {
        if read[l.file] {
            out.entry(files[l.file].clone()).or_default().push(l.n);
        }
    };
    for l in &added {
        let at = next
            .entry(l.text)
            .or_insert_with(|| removed.partition_point(|r| r.text < l.text));
        if removed.get(*at).is_some_and(|r| r.text == l.text) {
            taken[*at] = true;
            *at += 1;
        } else {
            keep(&mut new, l);
        }
    }
    for (l, _) in removed.iter().zip(&taken).filter(|(_, taken)| !**taken) {
        keep(&mut old, l);
    }
    (new, old)
}

// One line of a side of the diff: its file, its number there and its text's hash, trimmed.
struct Line {
    file: usize,
    n: usize,
    text: u64,
}

impl Line {
    fn at(file: usize, n: usize, text: &str) -> Self {
        let mut h = std::hash::DefaultHasher::new();
        text.trim().hash(&mut h);
        Self {
            file,
            n,
            text: h.finish(),
        }
    }
}

// The tracked files' added lines and removed ones.
//
// EACH LINE'S HASH ALONE IS HELD, and the diff read as git writes it: a long-lived branch stands thousands of commits from its base, and
// the texts of its whole diff took over 300 MB in every builder's checks.
#[derive(Default)]
struct Diff {
    files: Vec<String>,
    added: Vec<Line>,
    removed: Vec<Line>,
}

// The most files named to git, whose command line has a bound (GUESS); past it the diff is of the whole tree.
// PROCESS: NONE - a bound of the operating system's, no process decision lies behind it.
const NAMED_AT_MOST: usize = 1_000;

impl Diff {
    // The diff of `files`, all that changed, named to git so that it looks at no other file.
    fn of(root: &Path, base: &str, files: &[String]) -> Self {
        let mut out = Self::default();
        // each side's file
        let (mut old, mut new) = (0_usize, 0_usize);
        let mut reader = Reader::default();
        let mut args = vec![
            "--literal-pathspecs",
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            base,
            "--",
        ];
        if files.len() <= NAMED_AT_MOST {
            args.extend(files.iter().map(String::as_str));
        }
        let ended = streamed::git_each(root, &args, &mut |raw| match reader.read(raw) {
            Row::Old(path) => {
                out.files.push(path.unwrap_or_default().to_owned());
                old = out.files.len() - 1;
            }
            Row::New(path) => {
                out.files.push(path.unwrap_or_default().to_owned());
                new = out.files.len() - 1;
            }
            Row::Added(at, text) => out.added.push(Line::at(new, at, text)),
            Row::Removed(at, text) => out.removed.push(Line::at(old, at, text)),
            _ => {}
        });
        // a diff git broke off is read as none
        if ended {
            out
        } else {
            Self::default()
        }
    }
}

// A file whose exits are read.
fn tooling(file: &str) -> bool {
    settings::read_here(file)
}

// Whether `line` is code: neither blank nor a comment of either form.
fn code(line: &str) -> bool {
    let t = line.trim_start();
    !t.is_empty() && !t.starts_with("//") && !t.starts_with('#')
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

// The first line index of the condition the exit at index `at` stands under, down to its opener's last line: walked up the lesser
// indents to the first that opens one, none past the function's first line `top`.
fn condition(lines: &[&str], top: usize, at: usize) -> Option<std::ops::RangeInclusive<usize>> {
    let (mut deep, mut end) = (indent(lines[at]), None);
    for n in (top..at).rev().filter(|&n| code(lines[n])) {
        let (here, text) = (indent(lines[n]), lines[n].trim());
        // a condition over several lines: its last line, `{` alone, stands at its first's indent
        let opens = CONDITION.is_match(text).unwrap_or(false);
        if here < deep || (end.is_some() && here == deep) {
            if opens {
                return Some(n..=end.unwrap_or(n));
            }
            if here < deep {
                (deep, end) = (here, (text == "{").then_some(n));
            }
        }
    }
    None
}

// A shell line's words, with neither its indent nor the `\` that carries a recipe on.
fn words(line: &str) -> &str {
    line.trim().trim_end_matches('\\').trim_end()
}

// The first line index of the shell statement that index `at` ends, none before `top`: a recipe's `; \` ends one.
fn statement(lines: &[&str], top: usize, at: usize) -> usize {
    let joins = |line: &str| {
        let text = words(line);
        let last = text.split_whitespace().last().unwrap_or("");
        let done = text.ends_with([';', '{'])
            || matches!(last, "then" | "do" | "else")
            || SHELL_WHOLE.is_match(text).unwrap_or(false);
        code(line) && (text.ends_with(['&', '|']) || (line.trim_end().ends_with('\\') && !done))
    };
    (top..at)
        .rev()
        .take_while(|&n| joins(lines[n]))
        .last()
        .unwrap_or(at)
}

// The lines of the condition the shell statement at index `at` stands under, as [`condition`] finds a Rust one's.
fn shell_condition(
    lines: &[&str],
    top: usize,
    at: usize,
) -> Option<std::ops::RangeInclusive<usize>> {
    let first = statement(lines, top, at);
    // `then` or `do` alone on its line stands at its `if`'s indent
    let (mut deep, mut alone) = (indent(lines[first]), false);
    for n in (top..first).rev().filter(|&n| code(lines[n])) {
        let (here, text) = (indent(lines[n]), words(lines[n]));
        if here < deep || (alone && here == deep) {
            let is = |r: &Regex, text: &str| r.is_match(text).unwrap_or(false);
            if is(&SHELL_IF, text) {
                let end = (n..first).find(|&k| is(&SHELL_THEN, words(lines[k])));
                return Some(n..=end.unwrap_or(n));
            }
            if is(&SHELL_WHOLE, text) {
                return Some(statement(lines, top, n)..=n);
            }
            if here < deep {
                (deep, alone) = (here, text == "then" || text == "do");
            }
        }
    }
    None
}

// The comment and attribute lines directly above index `first`: the first one's index.
fn above(lines: &[&str], first: usize) -> usize {
    let mut top = first;
    while top > 0 && {
        let t = lines[top - 1].trim_start();
        t.starts_with("//") || t.starts_with('#')
    } {
        top -= 1;
    }
    top
}

// The new-layout idents of `cited`, each with whether any of them names a rule of it.
fn governed<'a>(root: &Path, cited: impl Iterator<Item = &'a Citation>) -> BTreeMap<String, bool> {
    let mut out: BTreeMap<String, bool> = BTreeMap::new();
    for c in cited {
        for name in c.names.iter().filter(|n| review::new_layout(root, n)) {
            let ruled = c.rules.iter().any(|r| r.split('.').next() == Some(name));
            *out.entry(name.clone()).or_default() |= ruled;
        }
    }
    out
}

// One file read for its exits: its lines, its citations and where its opening comments end.
struct Source<'a> {
    root: &'a Path,
    file: &'a str,
    lines: Vec<&'a str>,
    cited: Vec<Citation>,
}

impl Source<'_> {
    // The idents governing an item: those cited in the first of `spans` (lines, 1 on) that cites any, else in the file's opening comments, else - of a Rust
    // file, where nothing nearer cites - anywhere in it, no rule asked of a citation that is another item's.
    fn idents(&self, spans: &[(usize, usize)]) -> BTreeMap<String, bool> {
        let within = |a: usize, b: usize| {
            let found: Vec<&Citation> = self
                .cited
                .iter()
                .filter(|c| (a..=b).contains(&c.line))
                .collect();
            (!found.is_empty()).then(|| governed(self.root, found.into_iter()))
        };
        let opening = self
            .lines
            .iter()
            .take_while(|l| !code(l) && !l.trim().is_empty());
        spans
            .iter()
            .find_map(|&(from, to)| within(from, to))
            .or_else(|| within(1, opening.count()))
            .unwrap_or_else(|| {
                let all = governed(self.root, self.cited.iter());
                let rust = has_rs(self.file);
                all.into_keys()
                    .filter(|_| rust)
                    .map(|i| (i, true))
                    .collect()
            })
    }

    // The Rust functions' changed exits, `new` the lines the delta adds.
    fn functions(&self, text: &str, new: &[usize], out: &mut Vec<Exit>) {
        for (name, kind, first, last, ..) in karo_gate_process_claims::items::rust_items(text) {
            if kind != "function" && kind != "method" {
                continue;
            }
            let changed = |n: usize| new.contains(&(n + 1)) && code(self.lines[n]);
            let last = last.min(self.lines.len());
            let hit = (first - 1..last).find(|&n| {
                code(self.lines[n])
                    && REFUSES.is_match(self.lines[n]).unwrap_or(false)
                    && (changed(n)
                        || condition(&self.lines, first, n).is_some_and(|mut c| c.any(changed)))
            });
            if let Some(n) = hit {
                let from = above(&self.lines, first - 1) + 1;
                found(
                    (self.file, n + 1),
                    &format!("`{name}`"),
                    None,
                    self.idents(&[(from, last)]),
                    out,
                );
            }
        }
    }

    // The shell's changed exits: a make target's recipe line's by the target, a script's by its nearest comments.
    // Those of the base, `gone`, are said by their words, of two alike the later first.
    fn shell(&self, changed: &[usize], gone: bool, out: &mut Vec<Exit>) {
        let exits = |n: &usize| {
            let line = self.lines[n - 1];
            code(line) && SHELL_EXIT.is_match(line).unwrap_or(false)
        };
        let mut all: Vec<usize> = (1..=self.lines.len()).filter(exits).collect();
        if gone {
            all.sort_by_key(|&n| (self.lines[n - 1].trim(), std::cmp::Reverse(n)));
        }
        for n in all {
            let line = self.lines[n - 1];
            // the recipe's target; a script's exit stands under its own line's comments
            let head = (0..n)
                .rev()
                .find(|&k| !line.starts_with('\t') || !self.lines[k].starts_with('\t'))
                .unwrap_or(0);
            let top = if line.starts_with('\t') { head } else { 0 };
            let under = |at: usize| shell_condition(&self.lines, top, at);
            let mut near =
                (statement(&self.lines, top, n - 1)..n).chain(under(n - 1).into_iter().flatten());
            if !near.any(|k| changed.contains(&(k + 1)) && code(self.lines[k])) {
                continue;
            }
            // its earlier lines (`pool-hold: export ...`), whose comments stand above the first
            let target = self.lines[head]
                .split_once(':')
                .map(|(t, _)| format!("{t}:"));
            let same = |k: &usize| {
                line.starts_with('\t')
                    && target
                        .as_ref()
                        .is_some_and(|t| self.lines[*k].starts_with(t.as_str()))
            };
            let head = (0..head).rev().take_while(same).last().unwrap_or(head);
            let mut spans = vec![(above(&self.lines, head) + 1, n)];
            // the comments above each condition around it, the nearest first
            let around = std::iter::successors(under(n - 1), |c| under(*c.start()));
            spans.extend(around.map(|c| (above(&self.lines, *c.start()) + 1, c.end() + 1)));
            let idents = self.idents(&spans);
            // two exits of one text under two decisions are two
            let named: Vec<&str> = idents.keys().map(String::as_str).collect();
            let item = format!("{line}\n{}", named.join(" "));
            found((self.file, n), SHELL, Some(&item), idents, out);
        }
    }
}

fn has_rs(file: &str) -> bool {
    Path::new(file).extension().is_some_and(|e| e == "rs")
}

// One side's changed exits and settings, `gone` where it is the base's, `texts` giving each tooling file of the delta with its text there, one held at a time.
fn side<'a>(
    root: &Path,
    (lines, gone): (&Lines, bool),
    texts: impl Iterator<Item = (&'a String, String)>,
) -> (Vec<Exit>, Vec<Setting>) {
    let (mut out, mut held) = (Vec::new(), Vec::new());
    for (file, text) in texts {
        settings::of_file(file, &text, &mut held);
        let Some(lines) = lines.get(file) else {
            continue;
        };
        let source = Source {
            root,
            file,
            lines: text.lines().collect(),
            cited: cite::of(file, &text),
        };
        if has_rs(file) {
            source.functions(&text, lines, &mut out);
        } else {
            source.shell(lines, gone, &mut out);
        }
    }
    (out, held)
}

// The settings of `these` that `keeps` says did not change left out, each as an exit. A setting's own citation alone governs it: one
// with none is the settings rule's.
fn set(root: &Path, these: &[Setting], keeps: impl Fn(&Setting) -> bool) -> Vec<Exit> {
    let mut out = Vec::new();
    for s in these.iter().filter(|s| !keeps(s)) {
        let idents = governed(root, s.by.iter());
        found(
            (&s.file, s.line),
            &format!("the setting {}", s.name),
            None,
            idents,
            &mut out,
        );
    }
    out
}

// Each exit and setting the delta adds or changes that a new-layout ident governs, in file order, then each it takes out or changes
// by a removed line alone, which stands `gone`: read in the base's text, and left out where the new text's own reading has it. `files` is
// what the delta changes against `base`.
pub(super) fn changed(root: &Path, base: &str, files: &[String]) -> Vec<Exit> {
    let read: Vec<String> = files.iter().filter(|f| tooling(f)).cloned().collect();
    if read.is_empty() {
        return Vec::new();
    }
    let (new, old) = moved_apart(root, base, files);
    let now = read.iter().map(|f| {
        let text = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        (f, text)
    });
    let was = read.chunks(AT_ONCE).flat_map(|part| {
        let asks: Vec<String> = part.iter().map(|f| format!("{base}:{f}")).collect();
        part.iter().zip(cat_blobs(root, &asks))
    });
    let (mut out, set_now) = side(root, (&new, false), now);
    let (mut gone, set_was) = side(root, (&old, true), was);
    out.extend(set(root, &set_now, |s| {
        set_was.iter().any(|h| h.name == s.name && h.init == s.init)
    }));
    gone.extend(set(root, &set_was, |s| {
        set_now.iter().any(|h| h.name == s.name)
    }));
    out.sort_by(|a, b| a.item.0.cmp(&b.item.0));
    gone.retain(|g| !out.iter().any(|e| e.item == g.item));
    for mut g in gone {
        g.gone = true;
        g.at += " at the base, a line of it taken out";
        out.push(g);
    }
    out
}

// [`changed`] of the whole delta of `root`, and the files it changes.
pub(super) fn work(root: &Path) -> (Vec<Exit>, Vec<String>) {
    let base = delta_base(root);
    // a renamed file by both its paths, or its lines would stand as new
    let files = changed_since(root, &base).map_or_else(|_| Vec::new(), |(all, _)| all);
    (changed(root, &base, &files), files)
}

// An exit or setting at `(file, line)` kept where an ident governs it; `line`, a shell exit's own text and its decisions, names it apart in its file.
fn found(
    (file, n): (&str, usize),
    what: &str,
    line: Option<&str>,
    idents: BTreeMap<String, bool>,
    out: &mut Vec<Exit>,
) {
    if !idents.is_empty() {
        out.push(Exit {
            at: format!("{file}:{n} ({what})"),
            item: (file.to_owned(), line.unwrap_or(what).to_owned()),
            idents,
            gone: false,
        });
    }
}

// Each changed exit citing a new-layout ident bare, refused.
// PROCESS: DECISION_RECORDED_WHERE_MADE.changed_exit_cites_rule
pub(super) fn bare(root: &Path, exits: &[Exit]) -> Vec<String> {
    let mut out = Vec::new();
    for e in exits.iter().filter(|e| !e.gone) {
        for (ident, _) in e.idents.iter().filter(|(_, ruled)| !**ruled) {
            out.push(format!("{} is an exit or setting this work changes, and cites {ident} bare - name the rule it carries out above it, PROCESS: {ident}.<rule>: {} (483 T19)", e.at, card(root, ident)));
        }
    }
    out
}

// `ident`'s rules as a refusal lists them, and what a new one takes.
fn card(root: &Path, ident: &str) -> String {
    let names: Vec<String> = rules::card(root, ident, &mut Vec::new())
        .into_iter()
        .map(|(r, _)| r)
        .collect();
    let its = if names.is_empty() {
        "it names none yet".to_owned()
    } else {
        names.join(", ")
    };
    format!("{its}; or a new one, added to {DIR}/{ident}/CLAUDE.md")
}

// Whether `message` says, with a reason, that no rule of `ident` changed.
fn unchanged(message: &str, ident: &str) -> bool {
    message
        .lines()
        .filter_map(|l| l.trim().strip_prefix(UNCHANGED)?.split_once(" - "))
        .any(|(names, why)| {
            names
                .split(',')
                .any(|n| n.trim().trim_matches('`') == ident)
                && karo_base::escape::enough(why)
        })
}

// Each decision whose exits the delta changes with neither its history.md naming one of `tasks` in the same work nor `message`
// saying no rule of it changed: its ident, its exits' places.
fn unanswered(
    root: &Path,
    files: &[String],
    exits: &[Exit],
    (feature, tasks): (&str, &[String]),
    message: &str,
) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in exits {
        for ident in e.idents.keys() {
            out.entry(ident.clone()).or_default().push(e.at.clone());
        }
    }
    out.retain(|ident, _| {
        let own = format!("{DIR}/{ident}/history");
        let entry = files.iter().any(|f| f.starts_with(&own))
            && (tasks.is_empty()
                || capture::ids(&history::text(&root.join(DIR).join(ident)))
                    .iter()
                    .any(|(f, _, id)| {
                        f == feature && tasks.iter().any(|t| id.ends_with(&format!(" {t}")))
                    }));
        !entry && !unchanged(message, ident)
    });
    out
}

// The hand-in's question: for each decision whose exits or settings the work in `root` changes, which rule it adds or changes, its
// files owed in the same hand-in; none where each is answered. `feature` is its number; with no `tasks` (a lane's repair) an entry
// of any task answers. `merged` is the other parent of a merge handed in, whose own exits are those neither parent holds.
// PROCESS: DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in
#[must_use]
pub fn owed(
    root: &Path,
    merged: Option<&str>,
    feature: &str,
    tasks: &[String],
    message: &str,
) -> Vec<String> {
    let task = if tasks.is_empty() {
        "the task whose rule it is".to_owned()
    } else {
        format!("{feature} {}", tasks.join(", "))
    };
    // it writes nothing, so all its asks for the untracked files can share one scan
    let (exits, files) = karo_base::untracked::held(|| {
        let (mut exits, files) = work(root);
        if let Some(tip) = merged {
            let (there, _) = karo_gate_core::delta_base::with(tip, || work(root));
            exits.retain(|e| there.iter().any(|t| t.item == e.item));
        }
        (exits, files)
    });
    unanswered(root, &files, &exits, (feature, tasks), message)
        .iter()
        .map(|(ident, at)| format!("this work changes what {ident} governs: {} - which rule of it does it add or change? Its rules: {}. Owed in this hand-in: that rule in {DIR}/{ident}/CLAUDE.md, its reason in why.md where that moves, and a history.md entry naming {task}, PROCESS: {ident}.<rule> above the exit. Where no rule's behavior changed, say so on a line of MSG's body instead: {UNCHANGED} {ident} - <why>. Then run make builder-done again (483 T19)", at.join(", "), card(root, ident)))
        .collect()
}

// The same question as the builder's own checks say it, before any hand-in: a line a decision, never a refusal.
pub(super) fn notice(root: &Path, files: &[String], exits: &[Exit]) -> String {
    unanswered(root, files, exits, ("", &[]), "")
        .iter()
        .map(|(ident, at)| format!("check-process-idents: the hand-in will ask which rule of {ident} this work adds or changes ({}): a history.md entry naming the task, or MSG's line {UNCHANGED} {ident} - <why>\n", at.join(", ")))
        .collect::<Vec<_>>()
        .concat()
}

#[cfg(test)]
mod tests {
    // Would catch the lines of a diff git broke off read as the whole of it.
    #[test]
    fn a_diff_git_could_not_make_holds_no_line() {
        let none = super::Diff::of(std::path::Path::new("/"), "no-such-commit", &[]);
        assert!(none.files.is_empty() && none.added.is_empty() && none.removed.is_empty());
    }

    // An exit under no condition stands under none: the walk up ends at the function's first line.
    #[test]
    fn an_exit_under_no_condition_has_none() {
        let lines = ["fn f() {", "    let a = 1;", "    return a;", "}"];
        assert_eq!(super::condition(&lines, 0, 2), None);
    }
}
