// The files merged by key: each kind's records from three sides, where each stops, git's driver, and the real files read back whole.

use super::{driver, kind, merged, Kind, BLOCKS, INDEX, MAP};

mod git;
mod tree;

const MESSAGES: &str = ".tooling/logs/guard-messages.tsv";
const VARIANTS: &str = "research/assets/glossary-variants.txt";
const GLOSSARY: &str = "ledgers/interactive/assets/glossary.json";
const LOCK: &str = "rust/Cargo.lock";

fn done(path: &str, sides: [&str; 3]) -> Result<String, String> {
    merged(path, sides).unwrap()
}

fn differ(key: &str) -> Result<String, String> {
    Err(format!("both sides changed a record differently: {key}"))
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_file_is_of_its_kind_and_no_other_is_merged_by_key() {
    karo_project::testkit::shop();
    assert_eq!(kind(MESSAGES), Some(Kind::Rows { heading: true }));
    assert_eq!(kind("specs/task-map.tsv/notes.md"), None);
    let glossary = "ledgers/interactive/assets/glossary.json";
    assert_eq!(kind(glossary), Some(Kind::Object));
    assert_eq!(merged("task-map.tsv", ["", "", ""]), None);
}

// Both claims' indexes go by the claims' own rule, and a store alone is both sides' entries. B6's shape: two sides each add a block at a
// neighboring digest.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_claims_files_go_by_the_claims_own_rules() {
    karo_project::testkit::shop();
    let row = |day: &str| format!("{{\n \"k\": {{\n  \"date\": \"{day}\"\n }}\n}}\n");
    // and the two files the project names of its own
    let own = |key| karo_project::here().file(key).unwrap();
    for index in [INDEX, own("claims-index")] {
        let sides = [&*row("2026-12-01"), &row("2026-12-03"), &row("2026-12-02")];
        assert_eq!(done(index, sides), Ok(row("2026-12-03")));
    }
    for store in [BLOCKS, own("claims-pages")] {
        let sides = ["{}", "{\"a1\": \"A\"}", "{\"a2\": \"B\"}"];
        let both = "{\n\"a1\": \"A\",\n\"a2\": \"B\"\n}\n";
        assert_eq!(done(store, sides), Ok(both.to_owned()));
    }
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_tables_rows_are_each_the_side_that_changed_it() {
    let table = |rows: &str| format!("key\tverdict\n{rows}");
    let base = table("a\tPASS\nc\tBASELINE\ne\tPASS\n");
    // ours adds b and drops e; theirs changes c and adds d
    let ours = table("a\tPASS\nb\tPASS\nc\tBASELINE\n");
    let theirs = table("a\tPASS\nc\tPASS\nd\tPASS\ne\tPASS\n");
    let both = table("a\tPASS\nb\tPASS\nc\tPASS\nd\tPASS\n");
    assert_eq!(done(MESSAGES, [&base, &ours, &theirs]), Ok(both.clone()));
    assert_eq!(done(MESSAGES, [&base, &theirs, &ours]), Ok(both));
    let other = table("a\tFAIL\nc\tFAIL\ne\tPASS\n");
    assert_eq!(done(MESSAGES, [&base, &theirs, &other]), differ("c"));
    // a row one side dropped and the other changed
    assert_eq!(
        done(MESSAGES, [&base, "key\tverdict\n", &other]),
        differ("a, c")
    );
    let said = done(MESSAGES, [&base, &ours, "key\tnew\n"]);
    assert_eq!(
        said,
        Err("a side changed the lines above the records".to_owned())
    );
    let twice = table("a\tPASS\na\tFAIL\n");
    let said = done(MESSAGES, [&base, &twice, &base]);
    assert_eq!(
        said,
        Err("a side holds two records of one key: a".to_owned())
    );
    // no heading: the first line is a row as any other
    let rows = done(VARIANTS, ["b\tb\n", "a\ta\nb\tb\n", "b\tb\nc\tc\n"]);
    assert_eq!(rows, Ok("a\ta\nb\tb\nc\tc\n".to_owned()));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn an_objects_records_are_merged_and_one_both_changed_stops() {
    karo_project::testkit::shop();
    let sides = [
        "{}",
        "{\"b\": {\"def\": \"B\"}}",
        "{\"a\": {\"def\": \"\u{e9}\"}}",
    ];
    // the file's own order, ours first, and each record in the layout it was written in
    let both = "{\"b\": {\"def\": \"B\"},\"a\": {\"def\": \"\u{e9}\"}}";
    assert_eq!(done(GLOSSARY, sides), Ok(both.to_owned()));
    let figures = "specs/open/features/493-x/measurements.json";
    let base = "{\n \"a\": {\"said\": \"x, \\\"}\\\\\"}\n}\n";
    let ours = "{\n \"a\": {\"said\": \"x, \\\"}\\\\\"},\n \"c\": [1, 2]\n}\n";
    let theirs = "{\n \"b\": 3\n}\n";
    let both = "{\n \"c\": [1, 2],\n \"b\": 3\n}\n";
    assert_eq!(done(figures, [base, ours, theirs]), Ok(both.to_owned()));
    assert_eq!(done(figures, ["{}", "{}", theirs]), Ok(theirs.to_owned()));
    let twice = done(figures, ["{}", "{\"a\": 1, \"a\": 2}", "{}"]);
    assert_eq!(
        twice,
        Err("a side holds two records of one key: a".to_owned())
    );
    assert_eq!(
        done(GLOSSARY, ["{}", "{\"a\": 1}", "{\"a\": 2}"]),
        differ("a")
    );
    assert!(done(GLOSSARY, ["{}", "<<<<<<<", "{}"]).is_err());
}

fn lock(packages: &[(&str, &str, &str)]) -> String {
    let tables = packages.iter().map(|(name, version, more)| {
        format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n{more}")
    });
    format!("# generated\nversion = 4\n{}", tables.collect::<String>())
}

// Catches versions sorted as text, by which 0.10 would stand before 0.9 and cargo would write the file again.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_locks_packages_are_merged_in_cargos_order() {
    let base = lock(&[("b", "0.9.0", "")]);
    let ours = lock(&[("a", "1.0.0", ""), ("b", "0.9.0", "")]);
    let theirs = lock(&[("b", "0.9.0", ""), ("b", "0.10.0", "source = \"r\"\n")]);
    let both = lock(&[
        ("a", "1.0.0", ""),
        ("b", "0.9.0", ""),
        ("b", "0.10.0", "source = \"r\"\n"),
    ]);
    assert_eq!(done(LOCK, [&base, &ours, &theirs]), Ok(both));
    let with = |dep: &str| lock(&[("b", "0.9.0", &format!("dependencies = [\n \"{dep}\",\n]\n"))]);
    assert_eq!(
        done(LOCK, [&base, &with("x"), &with("y")]),
        differ("b 0.9.0")
    );
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_map_s_lines_keep_their_order_and_both_sides_additions() {
    let base = "T1\tfix\nT2\tfix\nT3\tfix\n";
    let ours = "T2\tfix\nT3\tfix\nT4\tfix\n";
    let theirs = "T1\tfix\nT2\tfix moved\nT3\tfix\nT5\tfix\nT6\tfix\n";
    let both = "T2\tfix moved\nT3\tfix\nT4\tfix\nT5\tfix\nT6\tfix\n";
    assert_eq!(done(MAP, [base, ours, theirs]), Ok(both.to_owned()));
    // an entry both added alike stands once; one put first stays first; one after a line ours dropped keeps its place
    let same = done(MAP, ["T1\ta\n", "T1\ta\nT2\tb\n", "T0 z\nT1\ta\nT2\tb\n"]);
    assert_eq!(same, Ok("T0 z\nT1\ta\nT2\tb\n".to_owned()));
    let gone = done(MAP, ["T1\ta\nT2\tb\n", "T2\tb\n", "T1\ta\nT3\tc\nT2\tb\n"]);
    assert_eq!(gone, Ok("T3\tc\nT2\tb\n".to_owned()));
}

// Catches a stop where one side alone put its entries in another order, or that order lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn an_order_one_side_changed_is_taken_with_the_other_sides_additions() {
    let (base, moved) = ("T1\ta\nT2\tb\n", "T2\tb\nT1\ta\n");
    let grown = "T1\ta\nT4\td\nT2\tb\nT3\tc\n";
    let both = Ok("T2\tb\nT3\tc\nT1\ta\nT4\td\n".to_owned());
    assert_eq!(done(MAP, [base, moved, grown]), both);
    assert_eq!(done(MAP, [base, grown, moved]), both);
    assert_eq!(done(MAP, [base, moved, moved]), Ok(moved.to_owned()));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn an_entry_both_changed_and_two_new_orders_stop() {
    let said = done(MAP, ["T1\ta\n", "T1\tb\n", "T1\tc\n"]);
    assert_eq!(said, differ("T1"));
    let three = "T1\ta\nT2\tb\nT3\tc\n";
    let moved = done(
        MAP,
        [three, "T2\tb\nT1\ta\nT3\tc\n", "T3\tc\nT1\ta\nT2\tb\n"],
    );
    let why = "the two sides put the entries in two orders";
    assert_eq!(moved, Err(why.to_owned()));
    // the map's key is its first column whole, the feature and the task: two tasks of one feature are no one entry
    let (ours, theirs) = ("477 T1\t489 T1\td\n", "477 T2\t489 T2\td\n");
    let both = format!("{ours}{theirs}");
    assert_eq!(done(MAP, ["", ours, theirs]), Ok(both));
    let other = "477 T1\t490 T9\td\n";
    assert_eq!(done(MAP, ["", ours, other]), differ("477 T1"));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_driver_writes_the_merge_and_leaves_ours_where_it_stops() {
    let dir = karo_os::tempdir::TempDir::new("karo-keyed-driver");
    let at = |name: &str| dir.join(name).to_string_lossy().into_owned();
    let run = |path: &str, sides: [&str; 3]| {
        let files = [at("o"), at("a"), at("b")];
        for (file, text) in files.iter().zip(sides) {
            std::fs::write(file, text).unwrap();
        }
        let r = driver(&words(&[&files[0], &files[1], &files[2], path]));
        (
            r.code,
            r.stderr,
            std::fs::read_to_string(&files[1]).unwrap(),
        )
    };
    let clean = run(MAP, ["", "T1\ta\n", "T2\tb\n"]);
    assert_eq!(clean, (0, String::new(), "T1\ta\nT2\tb\n".to_owned()));
    let (code, said, left) = run(MAP, ["T1\ta\n", "T1\tb\n", "T1\tc\n"]);
    assert_eq!((code, &*left), (1, "T1\tb\n"));
    let why =
        "is left unmerged, our side's text in it - both sides changed a record differently: T1.";
    assert!(said.contains(why), "{said}");
    // calls it cannot answer, after which the driver line runs git's text merge
    let (code, said, left) = run("notes.txt", ["", "ours", ""]);
    assert_eq!((code, &*left), (2, "ours"));
    let why = "notes.txt is no file merged by key";
    assert!(said.contains(why), "{said}");
    assert_eq!(driver(&words(&["o"])).code, 2);
    let missing = driver(&words(&[&at("none"), &at("a"), &at("b"), MAP]));
    assert_eq!(missing.code, 1);
}

// Would catch: a plan section written in one tree and a ruling recorded in another stopping the hand-in, or either of them lost; and two
// edits of one line of the plan taken for one.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_task_s_file_merges_its_plan_as_text_and_its_rulings_by_row() {
    const TASK: &str = "specs/open/standalone-tasks/S5.md";
    let file = |top: &str, middle: &str, end: &str| {
        format!("---\nid: S5\ntitle: a\ntype: Lane\n---\n\n{top}\n\n{middle}\n\nc\n\nd\n\n{end}\n")
    };
    let ruled = |rows: &[&str]| format!("\n## Rulings\n\n```jsonl\n{}\n```\n", rows.join("\n"));
    let base = file("Why.", "b", "e");
    let (one, two) = ("{\"trigger\":\"ask:S5-a\"}", "{\"trigger\":\"ask:S5-b\"}");
    // a plan edit, and a ruling
    let ours = file("Why.", "b", "The plan.");
    let theirs = base.clone() + &ruled(&[one]);
    let both = ours.clone() + &ruled(&[one]);
    assert_eq!(done(TASK, [&base, &ours, &theirs]), Ok(both.clone()));
    assert_eq!(done(TASK, [&base, &theirs, &ours]), Ok(both));
    // both texts edited, at places apart, and a ruling on each side
    let top = file("Why it is.", "b", "e");
    let merged_text = file("Why it is.", "b", "The plan.");
    assert_eq!(
        done(
            TASK,
            [
                &base,
                &(ours.clone() + &ruled(&[one])),
                &(top + &ruled(&[two]))
            ]
        ),
        Ok(merged_text + &ruled(&[one, two]))
    );
    // one line edited two ways
    let other = file("Why.", "b", "Another plan.") + &ruled(&[one]);
    let stop = "both sides changed the task's text in one place";
    assert_eq!(done(TASK, [&base, &ours, &other]), Err(stop.to_owned()));
    // with no ruling it keeps the rule of any page of words
    assert!(merged(TASK, [&base, &ours, &base]).is_none());
}

fn steps(rows: &[&str]) -> String {
    let rows: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({ "steps": rows })).unwrap() + "\n"
}

// Catches a hand-in stopped where each side changed rows of its own or fields of its own in one row, and a field or a row lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_builders_steps_are_merged_by_row_and_by_field() {
    const STEPS: &str = "rust/gate/crates/checks/builder-steps.json";
    let a = r#"{"step": "a", "seen": "1", "task": "S1"}"#;
    let (b, c) = (r#"{"step": "b"}"#, r#"{"step": "c"}"#);
    let base = steps(&[a]);
    let ours = steps(&[r#"{"step": "a", "seen": "2", "task": "S1"}"#, b]);
    let theirs = steps(&[r#"{"step": "a", "seen": "1", "later": "x"}"#, c]);
    let both = steps(&[r#"{"step": "a", "seen": "2", "later": "x"}"#, b, c]);
    assert_eq!(done(STEPS, [&base, &ours, &theirs]), Ok(both));
    let other = steps(&[r#"{"step": "a", "seen": "3", "task": "S1"}"#]);
    assert_eq!(done(STEPS, [&base, &ours, &other]), differ("a"));
    let none = Err("a side holds no list of steps".to_owned());
    assert_eq!(done(STEPS, [&base, &ours, "{}"]), none);
}

// Catches a hand-in stopped where two tasks took out or changed rows beside each other, as S2314 and S2415 did, a comment parted from its row,
// and two numbers of one module settled by nobody.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_list_of_git_tests_is_merged_by_crate_and_module() {
    const LIST: &str = "rust/gate/crates/rustc/src/rustc/git_starts_standing.txt";
    let head = "# what the list is\n* * 5\n# whole batches\nflow * 99\n";
    let list = |rows: &str| format!("{head}{rows}");
    let base = list("a x 6\na y 7\nb x 8\n");
    // ours drops a's x and adds b's w; theirs lowers a's y, drops b's x and rewords the head
    let ours = list("a y 7\nb w 9\nb x 8\n");
    let theirs = list("a x 6\na y 6\n").replace("what", "why");
    let both = list("a y 6\nb w 9\n").replace("what", "why");
    assert_eq!(done(LIST, [&base, &ours, &theirs]), Ok(both.clone()));
    assert_eq!(done(LIST, [&base, &theirs, &ours]), Ok(both));
    let bare = done(LIST, [&base, &base, "* * 5\na x 6\na y 7\nb x 8\n"]);
    assert_eq!(bare, Ok("* * 5\na x 6\na y 7\nb x 8\n".to_owned()));
    let other = list("a x 6\na y 5\nb x 8\n");
    assert_eq!(done(LIST, [&base, &theirs, &other]), differ("a y"));
    let twice = done(LIST, [&base, &list("a x 6\na x 7\n"), &base]);
    let said = "a side holds two records of one key: a x";
    assert_eq!(twice, Err(said.to_owned()));
    let loose = done(LIST, [&base, &(base.clone() + "# of no row\n"), &base]);
    let said = "a side ends in a comment with no row below it";
    assert_eq!(loose, Err(said.to_owned()));
}

// Catches a hand-in stopped where two tasks each took out a setting's name of their own, one beside the other, as S1776's did.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_settings_names_are_merged_by_name() {
    const KNOBS: &str = "rust/guard/shared/lane_facts/src/knobs/built_in.json";
    let names = |rows: &[&str]| format!("{{\n  {}\n}}\n", rows.join(",\n  "));
    let row = |name: &str| format!("\"{name}\": {{\"takes\": \"count\"}}");
    let (a, b, c) = (row("a"), row("b"), row("c"));
    let sides = [names(&[&a, &b, &c]), names(&[&a, &c]), names(&[&b, &c])];
    let left = done(KNOBS, [&sides[0], &sides[1], &sides[2]]);
    assert_eq!(left, Ok(names(&[&c])));
    // two agents next to each other, each set by one side
    let (low, low_b) = (a.replace("count", "low"), b.replace("count", "low"));
    let sides = [names(&[&a, &b]), names(&[&low, &b]), names(&[&a, &low_b])];
    let set = done(super::AGENT_MODELS, [&sides[0], &sides[1], &sides[2]]);
    assert_eq!(set, Ok(names(&[&low, &low_b])));
}
