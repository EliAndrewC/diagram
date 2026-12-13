//! A unit a rolled file holds twice, kept once (477 T465): two trees that each rolled the file over from one base move the same
//! oldest units into parts of different names (one moving T450 to T453 into `plan/50-t450-to-t453.md`, the other T450 and T451
//! into `plan/50-t450-to-t451.md` and T453 on into `plan/51-t453-to-t442.md`), and the merge of the file's opening keeps both lists'
//! lines as sets (`land`'s `carry/sections/opening.rs`, 477 T427), so each unit both moved is read twice: 477 T453's stub stood at
//! the end of one part and the start of the next after the filing's merge f1580214d7 (2026-12-13), and its tick archived one copy.
//!
//! THE RULE: the units are read in the file's reading order - each listed part's, then the file's own after the list's end. A unit
//! whose words (its heading and text, the lines a taken-out unit leaves behind and the blank space aside) an earlier unit already
//! said is taken out; so is an unfilled stub (the caller's `stub`) of a task another unit holds filled, wherever each stands - the
//! filled copy loses no words. A unit taken out leaves its left-behind lines (archive markers) where it stood, and a part so emptied
//! is dropped with its line ([`Series::tidy`]). Two filled copies whose words differ are both kept: which plan to keep no file says,
//! and a tool that picked one could drop a written Approach.
// GUARD_EDIT_OK: 477 T465 a rolled file's duplicate units kept once after a merge, adding no refusal

use std::path::Path;

use super::{after_end, body, io, Series};

/// A unit's words: its lines but the left-behind ones and the blank ones, each trimmed.
fn words(series: &Series, unit: &str) -> String {
    unit.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !(series.left)(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A text as what stands before its first unit and its units in order.
fn units<'a>(series: &Series, text: &'a str) -> (&'a str, Vec<&'a str>) {
    let starts = (series.cuts)(text, 0);
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    let lead = &text[..starts.first().copied().unwrap_or(text.len())];
    (
        lead,
        starts.iter().zip(ends).map(|(a, b)| &text[*a..b]).collect(),
    )
}

/// Which of `all` (every file's units in reading order) are taken out (the module's rule).
fn dropped(series: &Series, all: &[&str], stub: fn(&str) -> bool) -> Vec<bool> {
    let said: Vec<String> = all.iter().map(|u| words(series, u)).collect();
    let mut out: Vec<bool> = (0..all.len())
        .map(|i| said[..i].contains(&said[i]))
        .collect();
    for i in 0..all.len() {
        let filled = |j: usize| {
            j != i && !out[j] && !stub(all[j]) && (series.name)(all[j]) == (series.name)(all[i])
        };
        if !out[i] && stub(all[i]) && (0..all.len()).any(filled) {
            out[i] = true;
        }
    }
    out
}

impl Series {
    /// Each unit feature directory `d`'s split file holds twice kept once (the module's rule, `stub` telling an unfilled unit), and
    /// a part so emptied dropped with its line: the files changed, feature-relative, staged; none where the file is not split or
    /// holds no unit twice.
    ///
    /// # Errors
    /// A file or part that cannot be written or removed.
    pub fn once(&self, d: &Path, stub: fn(&str) -> bool) -> Result<Vec<String>, String> {
        let at = d.join(self.file);
        let Ok(text) = std::fs::read_to_string(&at) else {
            return Ok(Vec::new());
        };
        let Some(end) = text.find(self.end) else {
            return Ok(Vec::new());
        };
        // each file in reading order: its path, its whole text and the bytes before its units' text
        let mut files: Vec<(String, String, usize)> = Vec::new();
        for part in self.listed(&text) {
            if let Ok(whole) = std::fs::read_to_string(d.join(&part)) {
                let head = whole.len() - body(&whole).len();
                files.push((part, whole, head));
            }
        }
        let tail = text.len() - after_end(&text, end).len();
        files.push((self.file.to_owned(), text.clone(), tail));
        let split: Vec<(&str, Vec<&str>)> = files
            .iter()
            .map(|(_, whole, head)| units(self, &whole[*head..]))
            .collect();
        let all: Vec<&str> = split
            .iter()
            .flat_map(|(_, us)| us.iter().copied())
            .collect();
        let mut out = dropped(self, &all, stub).into_iter();
        let mut changed = Vec::new();
        for ((path, whole, head), (lead, us)) in files.iter().zip(&split) {
            let mut left = format!("{}{lead}", &whole[..*head]);
            let mut moved = false;
            for unit in us {
                if out.next().unwrap_or(false) {
                    moved = true;
                    left.extend(
                        unit.split_inclusive('\n')
                            .filter(|l| (self.left)(l.trim_start())),
                    );
                } else {
                    left += unit;
                }
            }
            if moved {
                let file = d.join(path);
                io(&file, std::fs::write(&file, left))?;
                changed.push(path.clone());
            }
        }
        if changed.is_empty() {
            return Ok(changed);
        }
        if self.tidy(d)? && !changed.iter().any(|c| c == self.file) {
            changed.push(self.file.to_owned());
        }
        let _ = super::super::git(d, &["add", "-A", "--", self.file, self.dir]);
        Ok(changed)
    }
}

// GUARD_EDIT_OK: 477 T465 its tests
#[cfg(test)]
mod tests;
