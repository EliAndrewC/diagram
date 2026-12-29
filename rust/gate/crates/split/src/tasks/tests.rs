use karo_os::tempdir::TempDir;

use super::place;
use crate::sides::{Lists, Side};

const LISTS: &str = r#"{
  "factory": ["tools/", "docs/process/", "specs/open/features/7-ovens/"],
  "map project": ["cakes/", "tools/icing/", "docs/process/ICING_IS_WHITE/"],
  "project settings": ["set/"]
}"#;
const HOME: &str = "specs/open/standalone-tasks";
const FILES: [&str; 9] = [
    "tools/a.rs",
    "tools/b.rs",
    "tools/tests.rs",
    "tools/icing/white.rs",
    "tools/icing/tests.rs",
    "cakes/plum.rs",
    "docs/process/ICING_IS_WHITE/why.md",
    "docs/process/OVENS_ARE_HOT/why.md",
    "set/words.json",
];

// The side found of each of `headers`, a standalone task's title and further fields.
fn sides(headers: &[(&str, &str)]) -> Vec<Option<Side>> {
    let texts: Vec<(String, String)> = (1..)
        .zip(headers)
        .map(|(n, (title, more))| {
            let text =
                format!("---\nid: S{n}\ntitle: {title}\ntype: Check\n{more}---\n\n### S{n}\n");
            (format!("{HOME}/S{n}.md"), text)
        })
        .collect();
    let (lists, open) = placed(&texts);
    assert_eq!(open.len(), headers.len());
    texts.iter().map(|(path, _)| lists.side(path)).collect()
}

// The lists with the task files `texts` placed, and the open ones among these.
fn placed(texts: &[(String, String)]) -> (Lists, Vec<String>) {
    let tree = TempDir::new("split-tasks");
    for (path, text) in texts {
        let at = tree.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let mut lists = Lists::of(LISTS, "[]").unwrap();
    let tracked: Vec<String> = FILES
        .iter()
        .map(|f| (*f).to_owned())
        .chain(texts.iter().map(|(path, _)| path.clone()))
        .filter(|path| !path.contains("S99"))
        .collect();
    let open = place(&mut lists, tree.path(), &tracked).unwrap();
    (lists, open)
}

// Would catch a research tool's task sent to the factory by its kind, a file named by its last part passed over, a name that many files of
// both sides share taken for one of them, a folder counted beside the file in it, and a file nobody has a side for counted as a vote.
#[test]
fn a_task_is_on_the_side_of_most_of_the_files_its_header_names() {
    let tooling = "kind: local/tooling\n";
    let found = sides(&[
        ("the icing is lumpy (tools/icing/white.rs:12)", tooling),
        ("`white.rs` is lumpy", tooling),
        ("lumpy", "touches: cakes, tools/a.rs, tools/icing\n"),
        ("tools/icing/white.rs is lumpy", "touches: tools\n"),
        ("ICING_IS_WHITE says nothing of plums.", tooling),
        ("tests.rs is red, see gone/plum.rs", tooling),
        ("the words of set/words.json", tooling),
        ("tools as a whole", "touches: tools/\n"),
    ]);
    let (factory, maps) = (Some(Side::Factory), Some(Side::MapProject));
    let settings = Some(Side::Settings);
    assert_eq!(
        found,
        [maps, maps, maps, maps, maps, factory, settings, factory]
    );
}

// Would catch a guess where the files are split evenly or nothing tells, and a kind read from one of its two places alone.
#[test]
fn a_task_that_names_no_file_goes_by_its_kind_and_an_even_split_by_nothing() {
    let found = sides(&[
        ("the plums are sour", "kind: local/map\n"),
        ("(moved) [kind: docs/tooling] the oven is cold", ""),
        ("the baker is late", ""),
        ("the baker is late", "kind: baking\n"),
        ("cakes/plum.rs and tools/a.rs", "kind: local/map\n"),
    ]);
    let (factory, maps) = (Some(Side::Factory), Some(Side::MapProject));
    assert_eq!(found, [maps, factory, None, None, None]);
}

// Would catch a task counted on another side than its file, a finished one counted as open, one that git does not track yet counted, and a
// malformed one lost.
#[test]
fn a_task_and_its_file_have_one_side_and_only_the_open_are_counted_open() {
    let task = |id: &str, more: &str| {
        format!("---\nid: {id}\ntitle: cakes/plum.rs\ntype: Check\n{more}---\n\n### x\n")
    };
    let texts = [
        (
            "specs/open/features/7-ovens/tasks/F7.T01.md",
            task("F7.T01", ""),
        ),
        (
            "specs/closed/features/8-plums/tasks/closed/F8.T02.md",
            task("F8.T02", ""),
        ),
        ("specs/closed/standalone-tasks/S3.md", task("S3", "")),
        (
            "specs/open/standalone-tasks/S4.md",
            task("S4", "withdrawn: 2026-12-28, no use\n"),
        ),
        ("specs/open/standalone-tasks/S5.md", "no header".to_owned()),
        ("specs/open/standalone-tasks/S99.md", task("S99", "")),
    ]
    .map(|(path, text)| (path.to_owned(), text));
    let (lists, open) = placed(&texts);
    assert_eq!(open, [texts[4].0.clone(), texts[0].0.clone()]);
    let found: Vec<Option<Side>> = texts.iter().map(|(path, _)| lists.side(path)).collect();
    let maps = Some(Side::MapProject);
    assert_eq!(found, [Some(Side::Factory), maps, maps, maps, None, None]);
}
