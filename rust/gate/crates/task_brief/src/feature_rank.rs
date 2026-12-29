// `karo-gate feature-rank`: which feature ranks over the others, kept beside the pool (`policy::forms`) and never in git. `make feature-rank
// F=<feature> FORM=<first|all|floor <n>|share> WORDS="<the GM's words, dated>"` sets one, `CLEAR=1` takes it away, and with no `F=` it
// lists them. Only his words set it, so a form with none is refused; they are kept in git too, in the feature's `request.md`, which the
// reply says where that file lacks them.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_queue::builder_queue::policy::forms;
use karo_records::features::lookup::{feature, At};

use crate::builder_tree::{pool, refused, Pool};
use crate::reply;

const USAGE: &str = "usage: make feature-rank F=<feature> FORM=\"first|all|floor <n>|share\" WORDS=\"<the GM's words, dated>\" | F=<feature> CLEAR=1 | with no F=, the features ranked\n";

// The verb from `cwd`, its words read from `FEATURE_RANK_F`, `_FORM`, `_WORDS` and `_CLEAR`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    cli_with(cwd, &|k: &str| {
        std::env::var(format!("FEATURE_RANK_{k}")).unwrap_or_default()
    })
}

// [`cli`] reading its words from `var`.
fn cli_with(cwd: &Path, var: &dyn Fn(&str) -> String) -> Reply {
    let clear = !var("CLEAR").is_empty();
    let (f, form, words) = (var("F"), var("FORM"), var("WORDS"));
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("feature-rank: {no}\n")),
    };
    if f.trim().is_empty() {
        return list(&p.common);
    }
    let done = if clear {
        lift(&p, f.trim())
    } else {
        set(&p, f.trim(), (form.trim(), words.trim()))
    };
    match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => refused(format!("feature-rank: refused - {why}\n{USAGE}")),
    }
}

// Each feature's line, and each that does not read.
fn list(common: &Path) -> Reply {
    let mut out = String::new();
    for l in forms::lines(common) {
        let _ = writeln!(out, "feature-rank: {l}");
    }
    if out.is_empty() {
        out.push_str("feature-rank: no feature is ranked over the others\n");
    }
    let why = forms::read(common).1;
    if !why.is_empty() {
        let _ = writeln!(out, "{why}");
    }
    reply(out, String::new(), 0)
}

fn lift(p: &Pool, f: &str) -> Result<String, String> {
    let key = karo_text::names::key_of(f);
    Ok(if forms::set(&p.common, &key, None)? {
        format!("feature-rank: {key} ranks as every other feature again\n")
    } else {
        format!("feature-rank: {key} was not ranked - nothing changed\n")
    })
}

fn set(p: &Pool, f: &str, (form, words): (&str, &str)) -> Result<String, String> {
    forms::form(form)?;
    if !karo_base::escape::enough(words) {
        return Err("WORDS= gives the GM's words, dated: only they rank a feature".to_owned());
    }
    let found = feature(At::Tree(&p.clone), f).map_err(|m| m.to_string())?;
    let key = karo_text::names::key_of(&found.name);
    // PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
    forms::set(&p.common, &key, Some((form, words)))?;
    let mut said = format!("feature-rank: {key} {form} - nothing to commit\n");
    if !in_request(&p.clone.join(&found.path), words) {
        let _ = writeln!(
            said,
            "  its request.md does not hold these words: add them there, whole and dated"
        );
    }
    Ok(said)
}

// Whether the request of the feature at `dir`, its parts too, holds the words `words` quotes, whatever the wrapping; true where it
// quotes nothing to look for.
fn in_request(dir: &Path, words: &str) -> bool {
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(quote) = words.split('"').nth(1).map(flat) else {
        return true;
    };
    let parts = std::fs::read_dir(dir.join("request"))
        .into_iter()
        .flatten()
        .flatten();
    let files = std::iter::once(dir.join("request.md")).chain(parts.map(|e| e.path()));
    files
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .any(|t| flat(&t.replace("\n> ", "\n")).contains(&quote))
}

#[cfg(test)]
mod tests;
