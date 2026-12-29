// THE FEATURES' FORMS, KEPT OUTSIDE GIT: which feature ranks over the others is status, not a rule, so its lines stand in [`FILE`] of the
// git common directory, beside the run list, and `make feature-rank` writes them:
//
// ```text
// <key> first|all|floor <n>|share note=<the GM's words, dated>
// ```
//
// A line that does not read is said and left out, the others kept: one bad line must not put every feature back to `share`.

use std::collections::BTreeMap;
use std::path::Path;

use super::Form;

// The forms' file, in the git common directory.
pub const FILE: &str = "pool-features.txt";

// The form `words` (`first`, `floor 2`) name.
//
// # Errors
// Why they name none.
pub fn form(words: &str) -> Result<Form, String> {
    match words.split_whitespace().collect::<Vec<_>>()[..] {
        ["all"] => Ok(Form::All),
        ["first"] => Ok(Form::First),
        ["share"] => Ok(Form::Share),
        ["floor", n] => {
            let n = n.parse().ok().filter(|n| *n > 0);
            let n =
                n.ok_or_else(|| format!("`{words}`: a floor is a count of builders, 1 or more"));
            Ok(Form::Floor(n?))
        }
        _ => Err(format!(
            "`{words}` is no form (all, first, floor <n>, share)"
        )),
    }
}

// One line of the file, read: its feature's key and form.
fn line(raw: &str) -> Result<(String, Form), String> {
    let (head, note) = raw.split_once(" note=").unwrap_or((raw, ""));
    if note.trim().is_empty() {
        return Err("it carries no note=<the GM's words, dated>".to_owned());
    }
    let (key, words) = head.split_once(' ').unwrap_or((head, ""));
    if !karo_text::names::is_key(key) {
        return Err(format!("`{key}` is no feature's number"));
    }
    Ok((key.to_owned(), form(words.trim())?))
}

// The lines recorded under `common`, as written.
#[must_use]
pub fn lines(common: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let kept = text.lines().map(str::trim).filter(|l| !l.is_empty());
    kept.map(str::to_owned).collect()
}

// Each feature's form under `common`, the later of two lines for one feature, and each line that does not read with why ("" for none).
#[must_use]
pub fn read(common: &Path) -> (BTreeMap<String, Form>, String) {
    let (mut out, mut why) = (BTreeMap::new(), Vec::new());
    for l in lines(common) {
        match line(&l) {
            Ok((key, form)) => {
                out.insert(key, form);
            }
            Err(e) => why.push(format!(
                "{FILE}: {e}: {l} (left out; make feature-rank mends it)"
            )),
        }
    }
    (out, why.join("\n"))
}

// The form of the feature keyed `key` set under `common` to `said` (its form's words and the GM's), or taken away where none; whether
// anything changed.
//
// # Errors
// The file's path and the write's error.
pub fn set(common: &Path, key: &str, said: Option<(&str, &str)>) -> Result<bool, String> {
    let _lists = karo_lane::pool_hold::lock::taken(common)?;
    let old = lines(common);
    let own = |l: &String| l.split(' ').next() == Some(key);
    let mut new: Vec<String> = old.iter().filter(|l| !own(l)).cloned().collect();
    new.extend(said.map(|(form, words)| {
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        format!("{key} {form} note={words}")
    }));
    let text: String = new.iter().map(|l| format!("{l}\n")).collect();
    let path = common.join(FILE);
    // through a scratch file and a rename, so no reader meets a torn file
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::write(&scratch, text)
        .and_then(|()| std::fs::rename(&scratch, &path))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(new != old)
}

#[cfg(test)]
mod tests;
