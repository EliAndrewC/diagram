// A close-out as its own task: a conversion's hand-in files a task tagged `[procedure: close-out]`, `the close-out of <feature> T<n>,
// ...` - `the close-out of standalone S<n>, ...` where the conversion is a standalone task -, and every tool that asks which conversion a close-out closes reads that line here.

use std::path::{Path, PathBuf};

use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

use crate::features::lookup::{feature as found, At};
use crate::features::{successors, tasks::open_text};

use super::{of, tagged};

// The procedure a close-out task runs.
pub const NAME: &str = "close-out";
// The words that name the conversion on the task's line.
const WORDS: &str = "the close-out of ";

// The line, with its tag, of the close-out of `task` of feature `feature`, the conversion of decision `ident`.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task
#[must_use]
pub fn title(feature: &str, task: &str, ident: &str) -> String {
    tagged(
        &format!("[kind: docs/tooling] {WORDS}{feature} {task}, the conversion of `{ident}`: its checks, fix rounds and record, by docs/process/procedures/{NAME}.md"),
        NAME,
    )
}

// The conversion `line` closes, its feature and task; none where the line is no close-out's or names none.
#[must_use]
pub fn closes(line: &str) -> Option<(String, String)> {
    if of(line) != Some(Ok(NAME.to_owned())) {
        return None;
    }
    let mut words = line.split_once(WORDS)?.1.split_whitespace();
    let feature = words.next()?;
    let task = words.next()?.trim_end_matches([',', ':', '.']);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let named = if feature == STANDALONE {
        is_standalone(task)
    } else {
        digits(feature) && task.strip_prefix('T').is_some_and(digits)
    };
    named.then(|| (feature.to_owned(), task.to_owned()))
}

// The open close-out task of `task` of feature `feature` in `text`, a tasks.md's.
#[must_use]
pub fn task_for(text: &str, feature: &str, task: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .find(|l| closes(l).is_some_and(|(f, t)| f == feature && t == task))
        .and_then(|l| l.split_whitespace().next())
        .map(str::to_owned)
}

// The features a close-out of one of `feature`'s conversions may stand in: its own, first, then the successors its spec under `root`
// names, theirs and so on, nearest first, each once: a successor at its own task cap names the next.
#[must_use]
pub fn keys(root: &Path, feature: &str) -> Vec<String> {
    let mut all = vec![feature.to_owned()];
    let mut read = 0;
    while let Some(key) = all.get(read).cloned() {
        let spec = at(root, &key)
            .and_then(|d| std::fs::read_to_string(d.join("spec.md")).ok())
            .unwrap_or_default();
        for next in successors(&spec) {
            if !all.contains(&next) {
                all.push(next);
            }
        }
        read += 1;
    }
    all
}

// The directory of feature `key` under `root`.
fn at(root: &Path, key: &str) -> Option<PathBuf> {
    let f = found(At::Tree(root), key).ok()?;
    Some(root.join(f.path))
}

// [`keys`], each with its directory; one with none left out.
#[must_use]
pub fn homes(root: &Path, feature: &str) -> Vec<(String, PathBuf)> {
    let keys = keys(root, feature).into_iter();
    keys.filter_map(|k| at(root, &k).map(|d| (k, d))).collect()
}

// The open close-out task of `task` of feature `feature` in the tree `root`, with the feature it stands in ([`homes`]).
#[must_use]
pub fn open_task(root: &Path, feature: &str, task: &str) -> Option<(String, String)> {
    homes(root, feature).into_iter().find_map(|(home, d)| {
        let own = task_for(&open_text(&d).ok()?, feature, task)?;
        Some((home, own))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_close_out_is_found_in_its_conversion_s_feature_and_in_the_successors_that_stand() {
        let dir = karo_os::tempdir::TempDir::new("close-out-homes");
        let put = |p: &str, text: &str| {
            let to = dir.join("specs").join(p);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        };
        let own = |t: &str| title("500", t, "SOME_RULE");
        put("open/features/500-x/spec.md", "**Successors**: 503, 504\n");
        let tasks = |name: &str, list: String| {
            karo_os::testkit::tasks::put(&dir.join("specs/open/features").join(name), list)
        };
        tasks("500-x", format!("- [ ] T7 {}\n", own("T1")));
        tasks("504-y", format!("- [ ] T3 {}\n", own("T2")));
        let open = |t: &str| open_task(&dir, "500", t);
        assert_eq!(open("T1"), Some(("500".into(), "T7".into())));
        assert_eq!(open("T2"), Some(("504".into(), "T3".into())));
        assert_eq!(open("T4"), None);
        assert_eq!(keys(&dir, "500"), ["500", "503", "504"]);
        assert_eq!(keys(&dir, "777"), ["777"]);
        assert_eq!(homes(&dir, "500").len(), 2);
    }

    // 502 named 511, 511 named 516 and 516 named 519, where the close-out of 502 T61 stood unfound (2026-12-24)
    #[test]
    fn a_close_out_is_found_at_the_end_of_a_chain_of_successors_and_a_ring_of_them_ends() {
        let dir = karo_os::tempdir::TempDir::new("close-out-chain");
        let put = |p: &str, text: &str| {
            let to = dir.join("specs").join(p);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        };
        put("open/features/502-a/spec.md", "**Successors**: 511\n");
        put("open/features/511-b/spec.md", "**Successors**: 516\n");
        put("open/features/516-c/spec.md", "**Successors**: 502, 519\n");
        let own = title("502", "T61", "SOME_RULE");
        karo_os::testkit::tasks::put(
            &dir.join("specs/open/features/519-d"),
            format!("- [ ] T39 {own}\n"),
        );
        assert_eq!(keys(&dir, "502"), ["502", "511", "516", "519"]);
        assert_eq!(
            open_task(&dir, "502", "T61"),
            Some(("519".into(), "T39".into()))
        );
    }

    #[test]
    fn a_close_outs_line_names_its_conversion_and_no_other_line_does() {
        let own = title("500", "T50", "SOME_RULE");
        assert_eq!(closes(&own), Some(("500".into(), "T50".into())));
        assert!(own.contains("[kind: docs/tooling]"), "{own}");
        assert_eq!(closes("the close-out of 500 T50"), None);
        for bad in [
            "the close-out of x T50",
            "the close-out of 500 T",
            "the close-out of 500",
            "a close-out",
            "the close-out of standalone T50",
            "the close-out of 500 S50",
        ] {
            assert_eq!(closes(&tagged(bad, NAME)), None, "{bad}");
        }
    }

    // Catches the close-out of a standalone conversion read as none, or unfound among the standalone tasks' files (S1010, 2026-12-25).
    #[test]
    fn a_standalone_conversion_s_close_out_is_found_among_the_standalone_tasks() {
        let own = title(STANDALONE, "S50", "SOME_RULE");
        assert_eq!(closes(&own), Some((STANDALONE.into(), "S50".into())));
        let dir = karo_os::tempdir::TempDir::new("close-out-standalone");
        let home = dir.join("specs/open/standalone-tasks");
        assert_eq!(open_task(&dir, STANDALONE, "S50"), None);
        std::fs::create_dir_all(&home).unwrap();
        crate::features::task_view::open_new(&home, "S51", &own, "Rule text").unwrap();
        assert_eq!(
            open_task(&dir, STANDALONE, "S50"),
            Some((STANDALONE.into(), "S51".into()))
        );
        assert_eq!(open_task(&dir, STANDALONE, "S5"), None);
        assert_eq!(homes(&dir, STANDALONE), [(STANDALONE.to_owned(), home)]);
    }

    #[test]
    fn the_open_close_out_of_a_conversion_is_found_and_a_ticked_one_is_not() {
        let own = title("500", "T50", "SOME_RULE");
        let text = format!("- [ ] T50 a conversion\n- [x] T70 {own}\n- [ ] T71 {own}\n");
        assert_eq!(task_for(&text, "500", "T50").as_deref(), Some("T71"));
        assert_eq!(task_for(&text, "500", "T51"), None);
    }
}
