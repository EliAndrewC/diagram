// WHAT A MAKE FILE ADDS, AGAINST THE LISTS BESIDE IT: each target has its row in `scripts/make/CLAUDE.md`, and each form of a gate command
// that a recipe runs either asks whether make started it (`via_make::OPERATIONS`) or stands in `make-forms.json`, which says who starts it
// without one.
//
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder
// `l7r-gate check make-lists` asks this of the lines a builder's change adds, compiling nothing: four promotions in three days had gone
// red for a line missing from one of the lists. So the lists are read from the tree as text, never from what is compiled in here, since
// the build that answers may be older than the change. The tests hold every make file, whole, to the same.

use std::collections::BTreeMap;
use std::path::Path;

// Where the lists stand in the repository.
const INDEX: &str = "scripts/make/CLAUDE.md";
const FORMS: &str = "rust/gate/crates/core/make-forms.json";
const ASKING: &str = "rust/gate/crates/core/src/via_make.rs";

// The option of a recipe that names its repository, which the list reads past.
const ROOTS: [&str; 2] = ["--root \"$$(git rev-parse --show-toplevel)\" ", "--root . "];

// How a recipe names the gate's launcher.
const CALLS: [&str; 4] = ["l7r-gate.sh\" ", "l7r-gate.sh ", "\"$$g\" ", "\"$$gate\" "];

// The lists as the tree holds them.
struct Lists {
    index: String,
    // The first words of each command that asks for make.
    asking: Vec<String>,
    // The forms that ask nothing.
    forms: Vec<String>,
}

// The first words of each row of the table `via_make.rs` holds, read from its text.
fn asking(source: &str) -> Vec<String> {
    let table = source
        .split_once("pub const OPERATIONS")
        .map_or("", |s| s.1);
    let table = table.split_once("\n];").map_or("", |s| s.0);
    let rows = table.lines().filter_map(|l| l.trim().strip_prefix("(\""));
    rows.filter_map(|l| l.split_once('"'))
        .map(|(words, _)| words.to_owned())
        .collect()
}

fn forms(json: &str) -> Option<Vec<String>> {
    let groups: BTreeMap<String, Vec<String>> = serde_json::from_str(json).ok()?;
    Some(groups.into_values().flatten().collect())
}

impl Lists {
    fn read(root: &Path) -> Result<Self, String> {
        let text = |path: &str| {
            std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
        };
        let asking = asking(&text(ASKING)?);
        if asking.is_empty() {
            return Err(format!("{ASKING}: no row of OPERATIONS found"));
        }
        let forms = forms(&text(FORMS)?)
            .ok_or_else(|| format!("{FORMS}: not a list of forms under each reason"))?;
        Ok(Self {
            index: text(INDEX)?,
            asking,
            forms,
        })
    }

    // Whether an operation is told from the other forms of `two`, a verb and its second word, by a third word.
    fn by_third(&self, two: &str) -> bool {
        self.asking.iter().any(|w| {
            w.strip_prefix(two)
                .and_then(|rest| rest.strip_prefix(' '))
                .is_some_and(plain)
        })
    }

    // The form of each gate command in the recipe lines of `text` whose second word is a plain one: the verb, that word, and the third
    // where an operation is told by one.
    fn run_by(&self, text: &str) -> Vec<String> {
        let text = ROOTS.iter().fold(text.to_owned(), |t, r| t.replace(r, ""));
        let mut out = Vec::new();
        for line in text.lines().filter(|l| l.starts_with('\t')) {
            for rest in CALLS.iter().flat_map(|call| line.split(call).skip(1)) {
                let words: Vec<&str> = rest.split([' ', ';', ')']).take(3).collect();
                let word = |at: usize| words.get(at).copied().filter(|w| plain(w));
                if let Some(second) = word(1) {
                    let two = format!("{} {second}", words[0]);
                    let third = word(2).filter(|_| self.by_third(&two));
                    out.push(third.map_or(two.clone(), |w| format!("{two} {w}")));
                }
            }
        }
        out
    }

    // Is `form` one of a verb that is an operation in part, and on neither side, or on both?
    fn stray(&self, form: &str) -> bool {
        let verb = form.split(' ').next().unwrap_or(form);
        let in_part = self
            .asking
            .iter()
            .any(|w| w.split(' ').next() == Some(verb));
        let asks = self.asking.iter().any(|w| w == form || w == verb);
        // `rust`'s own commands are read in the `rustc` crate
        verb != "rust" && in_part && asks == self.forms.iter().any(|f| f == form)
    }

    // The files whose row's third column names `target`, whole or by a `<prefix>*`.
    fn rows_of(&self, target: &str) -> Vec<&str> {
        let names = |word: &str| {
            word.strip_suffix('*')
                .map_or(word == target, |p| target.starts_with(p))
        };
        let rows = self.index.lines();
        rows.filter_map(|l| l.strip_prefix("| `")?.split_once("` |"))
            .filter(|(_, rest)| {
                let last = rest.trim_end_matches(" |").rsplit('|').next();
                last.is_some_and(|c| c.split_whitespace().any(names))
            })
            .map(|(file, _)| file)
            .collect()
    }
}

// Whether `word` is one of a command's own words: no option, no value, no make expression.
fn plain(word: &str) -> bool {
    !word.is_empty()
        && !word.starts_with('-')
        && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

// The target a make file's line makes, if it makes one.
fn target(line: &str) -> Option<&str> {
    let (name, rest) = line.split_once(':')?;
    let opens = name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_');
    // a line of two targets (`static format test: | guard`) makes neither, and `x := 1` is a variable
    (opens && !name.contains([' ', '=']) && !rest.starts_with('=')).then_some(name)
}

// What `added`, each make file's name under `scripts/make/` with lines of it, holds that the lists do not, each with what mends it; or the
// list that cannot be read.
pub fn unlisted(root: &Path, added: &[(String, String)]) -> Result<Vec<String>, String> {
    let lists = Lists::read(root)?;
    let mut out = Vec::new();
    for (file, text) in added {
        for name in text.lines().filter_map(target) {
            let rows = lists.rows_of(name);
            if rows != [file.as_str()] {
                let now = if rows.is_empty() {
                    "no row".to_owned()
                } else {
                    rows.join(", ")
                };
                out.push(format!("scripts/make/{file}: the target `{name}` belongs in the third column of {file}'s own row of {INDEX}, and there alone; it is in: {now}"));
            }
        }
        let mut strays = lists.run_by(text);
        strays.retain(|f| lists.stray(f));
        strays.sort();
        strays.dedup();
        out.extend(strays.iter().map(|form| format!("scripts/make/{file}: a recipe runs `l7r-gate {form}`, which belongs in one list: OPERATIONS of {ASKING} where only make may start it (it writes, compiles or tests), else {FORMS} under the reason that fits")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
