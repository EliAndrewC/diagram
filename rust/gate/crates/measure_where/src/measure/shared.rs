// What the task times share with the reports beside them: a task's name, a time as text, and in the modules below the names a minute is
// booked under, the class of a command, the holds of the builder pool, the ticks of the task lists, the `SINCE=last` marker and the
// samples' files. They stand apart from the task times so that a report that reads one of them is not compiled again with those.

pub mod asked;
pub mod cats;
pub mod held;
pub mod program;
pub mod samples;
pub mod ticked;

use std::path::{Path, PathBuf};

use l7r_base::layout;

use super::events::Raised;

// (feature, task), since two features can both have a task of the same number.
pub type Key = (String, String);

// A path's last part: a tree's directory name.
#[must_use]
pub fn dir_name(path: &str) -> String {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_owned()
}

// The start of the window: `<N>h` is that many hours before `now`, anything else is taken as an ISO time.
//
// # Errors
//
// The hour count is no number.
pub fn since_of(text: &str, now: f64) -> Result<String, Raised> {
    match text.strip_suffix('h') {
        Some(n) => {
            let h: f64 = n
                .parse()
                .map_err(|_| format!("task-time: SINCE={text}: <N>h or an ISO time"))?;
            Ok(iso_of(now - h * 3600.0))
        }
        None => Ok(text.to_owned()),
    }
}

#[must_use]
pub fn iso_of(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since the epoch, after it"
    )]
    let (y, mo, d, h, mi, sec) = l7r_base::log::civil(t.max(0.0) as u64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}Z")
}

// A task listed as `<number>:T<n>`, split into (number, `T<n>`); none for a plain id.
#[must_use]
pub fn split_own(task: &str) -> Option<(&str, &str)> {
    let (number, id) = task.split_once(':')?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some((number, id))
}

// The trees whose logs are read. That is `root` alone: every tree of the repository shares one git common directory, so its log holds the
// lines of them all.
#[must_use]
pub fn bases(root: &Path) -> Vec<PathBuf> {
    repos(root).into_iter().map(|(tree, _)| tree).collect()
}

// [`bases`], each with its git common directory; none where `root` stands in no repository. The directory is resolved and not taken to be
// `<root>/.git`, which is a file in a linked worktree.
#[must_use]
pub fn repos(root: &Path) -> Vec<(PathBuf, PathBuf)> {
    layout::common_dir(root)
        .map(|c| (root.to_path_buf(), c))
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests;
