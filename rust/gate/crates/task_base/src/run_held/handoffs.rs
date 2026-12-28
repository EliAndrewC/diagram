// Which files of `l7r-handoffs/` a hold's builders left, one reading for the brief that sends a fresh builder on from them and for the
// refusal of a second builder beside the first ([`super::enter`]): read two ways, a handoff that the one names the other passes over,
// and the brief is refused for a builder that has ended.

use std::path::{Path, PathBuf};

use l7r_text::builder_pool::Tree;

use super::not_before;

// How much of a handoff's opening is read for its tree's path: a guess, from handoffs that all named it in their first two lines.
// PROCESS: GUESS
const HEAD: usize = 1_500;

// The files the builders of the hold `held` left under `common`, each with its last write (epoch seconds), no order kept: each `.md`
// of `l7r-handoffs/` written at `since` or later, but a conversion's source notes, named for one of its tasks ([`named`]) or naming
// its tree in its opening. The opening is read because a context cap's exit is named by its session or by the task alone
// (`T<n>-<session>.md`), which another feature's task of the same number shares.
#[must_use]
pub fn written(common: &Path, held: &Tree, since: f64) -> Vec<(f64, PathBuf)> {
    files(&common.join("l7r-handoffs"), since)
        .filter(|(_, p)| {
            let name = name_of(p);
            let kind = name.ends_with(".md") && !name.ends_with("-sources.md");
            kind && (named(&name, held) || opens(p, &held.tree))
        })
        .collect()
}

// Whether a builder of the hold `held` ended at `since` or later: a report of one of its tasks, or a handoff ([`written`]) but its notes
// for a later builder (`-notes.md`), which are written before its end and say none.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
pub(super) fn ended(common: &Path, held: &Tree, since: f64) -> bool {
    let notes = |p: &Path| name_of(p).ends_with("-notes.md");
    files(&common.join("l7r-reports"), since).any(|(_, p)| named(&name_of(&p), held) && !notes(&p))
        || written(common, held, since).iter().any(|(_, p)| !notes(p))
}

// The files of `dir` last written at `since` or later, each with that time.
fn files(dir: &Path, since: f64) -> impl Iterator<Item = (f64, PathBuf)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let at = e.metadata().and_then(|m| m.modified()).ok()?;
            let at = at.duration_since(std::time::UNIX_EPOCH).ok()?;
            Some((at.as_secs_f64(), e.path()))
        })
        .filter(move |(at, _)| not_before(*at, since))
}

fn name_of(p: &Path) -> String {
    let name = p.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// Whether the file name `name` is of one of `held`'s tasks: `<feature>-<task>`, then no further digit, so T01's is not T012's.
fn named(name: &str, held: &Tree) -> bool {
    held.tasks.iter().any(|t| {
        name.strip_prefix(&format!("{}-{t}", held.feature))
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
    })
}

// Whether the file `p` names `tree` in its opening ([`HEAD`]), whole, so b1's is not b11's.
fn opens(p: &Path, tree: &Path) -> bool {
    let tree = tree.display().to_string();
    let bytes = std::fs::read(p).unwrap_or_default();
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(HEAD)]).into_owned();
    let whole = |at: usize| !head[at + tree.len()..].starts_with(|c: char| c.is_alphanumeric());
    head.match_indices(&tree).any(|(at, _)| whole(at))
}

#[cfg(test)]
mod tests {
    use l7r_os::tempdir::TempDir;
    use l7r_text::builder_pool::Tree;

    use super::{ended, written};

    // Catches a builder read as still at work once it wrote its context cap's handoff, named by the task and its session alone; or as
    // ended by a file that says no end or is another's.
    // Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
    #[test]
    fn a_builder_ended_by_a_report_or_by_a_handoff_that_opens_on_its_tree() {
        let t = TempDir::new("run-held-handoffs");
        let common = t.path();
        let held = Tree {
            tree: common.join("b1"),
            feature: "9001".to_owned(),
            tasks: vec!["T01".to_owned()],
            since: String::new(),
        };
        let here = format!("# Handoff: 9001 T01, tree {}\n", held.tree.display());
        let cases = [
            ("l7r-handoffs/T01-cc717185.md", here.clone(), true),
            ("l7r-handoffs/cc717185.md", here.clone(), true),
            ("l7r-handoffs/9001-T01-build.md", String::new(), true),
            ("l7r-handoffs/9001-T01.md", String::new(), true),
            ("l7r-reports/9001-T01-r1.md", String::new(), true),
            // another feature's task of the same number, in b11
            ("l7r-handoffs/T01-dd.md", here.replace("/b1", "/b11"), false),
            // the tree named far past the opening
            ("l7r-handoffs/T01-ee.md", " ".repeat(1_500) + &here, false),
            ("l7r-handoffs/9001-T012.md", String::new(), false),
            ("l7r-handoffs/9001-T01-notes.md", here.clone(), false),
            ("l7r-handoffs/9001-T01-sources.md", here.clone(), false),
            ("l7r-handoffs/T01-cc717185.txt", here.clone(), false),
            ("l7r-reports/T01-cc717185.md", here, false),
        ];
        for (file, text, ends) in cases {
            let at = common.join(file);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            assert!(!ended(common, &held, 0.0));
            std::fs::write(&at, text).unwrap();
            assert_eq!(ended(common, &held, 0.0), ends, "{file}");
            // written before the brief, it is an earlier builder's
            assert!(!ended(common, &held, 9e9));
            std::fs::remove_file(&at).unwrap();
        }
        // its notes say no end, and are handed on to the next builder all the same
        std::fs::write(common.join("l7r-handoffs/9001-T01-notes.md"), "").unwrap();
        assert_eq!(written(common, &held, 0.0).len(), 1);
    }
}
