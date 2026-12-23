// Which open claims findings a Rust stage's landing answers for: a finding in a changed Rust file is the landing's own, and one in any
// other changed file is left.

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::record::units::re;

static FINDING: LazyLock<Regex> =
    LazyLock::new(|| re(r"\A\s+([A-Z][A-Z-]+)\s+(\S[^:]*?)::(\S+?)#"));
// This module's patterns, for the command's start to compile side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 1] = [&FINDING];

// The open findings the landing answers for, and the rest in the files it changes, each a report line.
pub fn split(report: &str, changed: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut own, mut left) = (Vec::new(), Vec::new());
    for ln in super::units::splitlines(report) {
        let Some(m) = FINDING.captures(&ln).ok().flatten() else {
            continue;
        };
        let path = &m[2];
        if !changed.iter().any(|c| c == path) {
            continue;
        }
        let line = l7r_base::py_text::strip(&ln).to_owned();
        if path.starts_with("rust/") {
            own.push(line);
        } else {
            left.push(line);
        }
    }
    (own, left)
}

#[cfg(test)]
mod tests;
