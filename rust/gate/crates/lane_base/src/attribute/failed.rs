// The failed tests of a run of the crates' tests (`rust-changed`, `rust-test`), each with what it said, and whether `develop` fails them
// alike. The correctness tier promotes a batch whose every failure `develop` has too
// (`rust/gate/crates/lane_tier/src/snapshot/red/shared.rs`), so nothing may be missed here: an output is read whole or not at all.
//
// It is whole where each crate it says failed is one that failed its tests, the runner's own count of them is theirs, and each names as
// many failed tests as its result counts. A crate that did not build, a run that died and a message that looks like a result
// each break one of these.
//
// A test is known by its name and by what it said, figures aside ([`alike`]): a test over a list of files fails on both sides, and
// the batch may have added a file to it. What a second run of the same failure would say otherwise is left out too ([`lasting`]).

use super::alike::alike;
use super::plain;

// What the runner writes before each of its own lines.
const OURS: &str = "rust-checks: ";
// What it writes between a crate's step and the crate.
const ON: &str = " FAILED on ";
// The end of a red crate's output.
const KEPT: &str = "the red run's output is kept: ";
// Its count of the red crates, and the step they failed.
const COUNT: &str = " crate(s) failed ";
const TEST: &str = "test";
// The step whose red is reported and holds no batch (the correctness tier's `REPORTED_STEPS`), so none of the failures.
const LINT: &str = "lint";
// The harness's own: the head of the messages and of the names, a name's indent, and the result.
const FAILURES: &str = "failures:";
const NAME: &str = "    ";
const RESULT: &str = "test result: FAILED. ";
// Said by whichever test of a run fails first, so no part of what failed.
const HINT: &str = "note: run with `RUST_BACKTRACE";

// A failed test: its crate's directory, its name, and what it said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub dir: String,
    pub name: String,
    pub said: String,
}

// The failed tests of `output`; none where it cannot be read whole (the module's doc).
#[must_use]
pub fn failed(output: &str) -> Option<Vec<Failed>> {
    let text = plain(output);
    let mut crates: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut counted = 0;
    let mut within = false;
    for line in text.lines() {
        let own = line.strip_prefix(OURS).unwrap_or_default();
        if let Some((step, dir)) = own.split_once(ON) {
            within = step == TEST;
            if within {
                crates.push((dir.trim(), Vec::new()));
            } else if step != LINT {
                return None;
            }
        } else if let Some((count, step)) = own.split_once(COUNT) {
            within = false;
            if step.starts_with(TEST) {
                counted += count.parse::<usize>().ok()?;
            } else if !step.starts_with(LINT) {
                return None;
            }
        } else if own.starts_with(KEPT) {
            within = false;
        } else if let Some((_, lines)) = crates.last_mut().filter(|_| within) {
            lines.push(line);
        }
    }
    if crates.is_empty() || counted != crates.len() {
        return None;
    }
    let read = crates.iter().map(|(dir, lines)| of_crate(dir, lines));
    read.collect::<Option<Vec<_>>>().map(|all| all.concat())
}

// The failed tests of the crate `dir`, whose output is `lines`; none where they are not as many as its results count.
fn of_crate(dir: &str, lines: &[&str]) -> Option<Vec<Failed>> {
    let mut said: Vec<(&str, String)> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    let mut count = 0;
    // whether a message is being read, and whether the names are
    let (mut message, mut listed) = (false, false);
    for line in lines {
        let head = line.strip_prefix("---- ");
        if let Some(name) = head.and_then(|h| h.strip_suffix(" stdout ----")) {
            said.push((name, String::new()));
            (message, listed) = (true, false);
        } else if *line == FAILURES {
            (message, listed) = (false, true);
        } else if let Some(result) = line.strip_prefix(RESULT) {
            let failed = result.split("; ").find_map(|p| p.strip_suffix(" failed"));
            count += failed?.parse::<usize>().ok()?;
            (message, listed) = (false, false);
        } else if let Some(name) = line.strip_prefix(NAME).filter(|_| listed) {
            names.push(name);
        } else if let Some((_, text)) = said.last_mut().filter(|_| message) {
            if !line.starts_with(HINT) {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    let failed = |name: &&str| Failed {
        dir: dir.to_owned(),
        name: (*name).to_owned(),
        said: said
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(String::new, |(_, text)| text.clone()),
    };
    (count > 0 && names.len() == count).then(|| names.iter().map(failed).collect())
}

// What a test `said` without what each run makes anew: a moment (`2026-12-26T01:12Z`) is `#`, and a path outside the clones, a scratch
// directory's or the toolchain's, is its last name.
fn lasting(said: &str) -> String {
    let apart = |c: char| c.is_whitespace() || "()[]\"'`,;".contains(c);
    let word = |piece: &str| {
        let word = piece.trim_end_matches(apart);
        let end = &piece[word.len()..];
        let word = undated(word);
        let outside = word.starts_with('/') && !word.contains("/.worktrees/");
        let last = word.rsplit('/').next().filter(|_| outside);
        format!("{}{end}", last.unwrap_or(&word))
    };
    // `23.18->47.37` is two figures
    let said = said.replace("->", " -> ");
    said.split_inclusive(apart).map(word).collect()
}

// `word` with `#` for the moment it opens with; as it stands where it opens with none. A day alone is part of a name.
fn undated(word: &str) -> String {
    const FORM: &str = "0000-00-00T00:00";
    let digits = |c: char| if c.is_ascii_digit() { '0' } else { c };
    let shape: String = word.chars().map(digits).collect();
    let Some(rest) = shape.strip_prefix(FORM) else {
        return word.to_owned();
    };
    let rest = rest.trim_start_matches(['0', ':', '.', 'Z']);
    format!("#{}", &word[word.len() - rest.len()..])
}

// How `develop`'s failed tests answer one of a batch's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum There {
    // It fails there and says the same.
    Same,
    // It fails there and says something else.
    Else,
    // It does not fail there.
    Not,
}

impl Failed {
    // How `develop`'s failed tests answer this one. A test that said nothing is known by its name alone.
    // PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted
    #[must_use]
    pub fn there(&self, develop: &[Self]) -> There {
        let same = |d: &&Self| d.dir == self.dir && d.name == self.name;
        match develop.iter().find(same) {
            None => There::Not,
            Some(d)
                if self.said.trim().is_empty()
                    || alike(&lasting(&self.said), &lasting(&d.said)) =>
            {
                There::Same
            }
            Some(_) => There::Else,
        }
    }
}

#[cfg(test)]
mod tests;
