// Where check 2 reads the tree (495 T82): the working tree, or a commit's when the lint runs at a delta's base. WHY: `at_base` linted
// the base's spec directory against the CURRENT tree, so withdrawn text the change itself put back was counted as held at base and
// subtracted, where SPEC_LINTED_BEFORE_REVIEW's `landed_spec_delta` judges a landed spec on the findings a change adds.

use std::path::{Path, PathBuf};

use super::super::git_text;
use super::{scanned, scanned_files};

pub(super) enum Tree<'a> {
    // the working tree at this root: what git tracks or would keep, or, off a git tree, a walk
    Now(&'a Path),
    // the tree of `base` in the repository at `root`; `own` is the withdrawing research.md's path there, never scanned
    At {
        root: &'a Path,
        base: &'a str,
        own: String,
    },
}

impl Tree<'_> {
    // Every file check 2 reads, with its bytes, but `research` (the marks' own file); at a commit, only those holding a marker.
    // PROCESS: SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone
    pub(super) fn files(
        &self,
        research: &Path,
        marked: &[(String, usize)],
    ) -> Vec<(PathBuf, Vec<u8>)> {
        match self {
            Tree::Now(root) => scanned_files(root)
                .into_iter()
                .filter(|p| p != research)
                .map(|p| {
                    let data = std::fs::read(&p).unwrap_or_default();
                    (p, data)
                })
                .collect(),
            Tree::At { root, base, own } => {
                let mut args = vec!["grep", "-l", "-z", "-F", "--no-color"];
                for (text, _) in marked {
                    args.extend(["-e", text.as_str()]);
                }
                args.extend([*base, "--"]);
                let prefix = format!("{base}:");
                git_text(root, &args)
                    .split('\0')
                    .filter_map(|n| n.strip_prefix(prefix.as_str()))
                    .filter(|n| *n != own && scanned(Path::new(n)))
                    .map(|n| {
                        let body = git_text(root, &["show", &format!("{base}:{n}")]);
                        (root.join(n), body.into_bytes())
                    })
                    .collect()
            }
        }
    }
}
