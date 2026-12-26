// The files merged by key: each kind's records from three sides, where each stops, git's driver, and the real files read back whole.

use super::{driver, kind, merged, Kind, BLOCKS, INDEX, MAP, RESEARCH, STORE};

mod git;
mod tree;

const MESSAGES: &str = "docs/records/guard-messages.tsv";
const VARIANTS: &str = "research/assets/glossary-variants.txt";
const GLOSSARY: &str = "l7r/diagram/interactive/assets/glossary.json";
const LOCK: &str = "rust/Cargo.lock";
const QUEUE: &str = "specs/open/features/493-x/queue.txt";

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
    assert_eq!(kind(MESSAGES), Some(Kind::Rows { heading: true }));
    assert_eq!(kind("specs/queue.txt/notes.md"), None);
    for folder in ["l7r/diagram", "map-data"] {
        let glossary = format!("{folder}/interactive/assets/glossary.json");
        assert_eq!(kind(&glossary), Some(Kind::Object), "{glossary}");
    }
    assert_eq!(merged("queue.txt", ["", "", ""]), None);
}

// Both claims' indexes go by the claims' own rule, and a store alone is both sides' entries. B6's shape: two sides each add a block at a
// neighboring digest.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_claims_files_go_by_the_claims_own_rules() {
    let row = |day: &str| format!("{{\n \"k\": {{\n  \"date\": \"{day}\"\n }}\n}}\n");
    for index in [INDEX, RESEARCH] {
        let sides = [&*row("2026-12-01"), &row("2026-12-03"), &row("2026-12-02")];
        assert_eq!(done(index, sides), Ok(row("2026-12-03")));
    }
    for store in [BLOCKS, STORE] {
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
    let sides = [
        "{}",
        "{\"b\": {\"def\": \"B\"}}",
        "{\"a\": {\"def\": \"\u{e9}\"}}",
    ];
    // the file's own order, ours first, and each record in the layout it was written in
    let both = "{\"b\": {\"def\": \"B\"},\"a\": {\"def\": \"\u{e9}\"}}";
    assert_eq!(done(GLOSSARY, sides), Ok(both.to_owned()));
    let figures = "specs/493-x/measurements.json";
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
fn a_queues_entries_keep_their_order_and_both_sides_additions() {
    let base = "# the queue\nT1 fix\nT2 fix\nT3 fix\n";
    let ours = "# the queue\nT2 fix\nT3 fix\nT4 fix\n";
    let theirs = "# the queue\nT1 fix\nT2 fix waits=T1\nT3 fix\nT5 fix\nT6 fix\n";
    let both = "# the queue\nT2 fix waits=T1\nT3 fix\nT4 fix\nT5 fix\nT6 fix\n";
    assert_eq!(done(QUEUE, [base, ours, theirs]), Ok(both.to_owned()));
    // an entry both added alike stands once; one put first stays first; one after a line ours dropped keeps its place
    let same = done(QUEUE, ["T1 a\n", "T1 a\nT2 b\n", "T0 z\nT1 a\nT2 b\n"]);
    assert_eq!(same, Ok("T0 z\nT1 a\nT2 b\n".to_owned()));
    let gone = done(QUEUE, ["T1 a\nT2 b\n", "T2 b\n", "T1 a\nT3 c\nT2 b\n"]);
    assert_eq!(gone, Ok("T3 c\nT2 b\n".to_owned()));
}

// Catches a stop where one side alone put its entries in another order, or that order lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn an_order_one_side_changed_is_taken_with_the_other_sides_additions() {
    let (base, moved) = ("T1 a\nT2 b\n", "T2 b\nT1 a\n");
    let grown = "T1 a\nT4 d\nT2 b\nT3 c\n";
    let both = Ok("T2 b\nT3 c\nT1 a\nT4 d\n".to_owned());
    assert_eq!(done(QUEUE, [base, moved, grown]), both);
    assert_eq!(done(QUEUE, [base, grown, moved]), both);
    assert_eq!(done(QUEUE, [base, moved, moved]), Ok(moved.to_owned()));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn an_entry_both_changed_and_two_new_orders_stop() {
    let said = done(QUEUE, ["T1 a\n", "T1 b\n", "T1 c\n"]);
    assert_eq!(said, differ("T1"));
    let three = "T1 a\nT2 b\nT3 c\n";
    let moved = done(QUEUE, [three, "T2 b\nT1 a\nT3 c\n", "T3 c\nT1 a\nT2 b\n"]);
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
    let dir = l7r_os::tempdir::TempDir::new("l7r-keyed-driver");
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
    let clean = run(QUEUE, ["", "T1 a\n", "T2 b\n"]);
    assert_eq!(clean, (0, String::new(), "T1 a\nT2 b\n".to_owned()));
    let (code, said, left) = run(QUEUE, ["T1 a\n", "T1 b\n", "T1 c\n"]);
    assert_eq!((code, &*left), (1, "T1 b\n"));
    let why =
        "is left unmerged, our side's text in it - both sides changed a record differently: T1.";
    assert!(said.contains(why), "{said}");
    // calls it cannot answer, after which the driver line runs git's text merge
    let (code, said, left) = run("notes.txt", ["", "ours", ""]);
    assert_eq!((code, &*left), (2, "ours"));
    let why = "notes.txt is no file merged by key";
    assert!(said.contains(why), "{said}");
    assert_eq!(driver(&words(&["o"])).code, 2);
    let missing = driver(&words(&[&at("none"), &at("a"), &at("b"), QUEUE]));
    assert_eq!(missing.code, 1);
}

// Would catch: a plan section written in one tree and a ruling recorded in another stopping the hand-in, or either of them lost; and two
// edits of one line of the plan taken for one.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_task_s_file_merges_its_plan_as_text_and_its_rulings_by_row() {
    const TASK: &str = "specs/open/standalone-tasks/S5.md";
    let file = |top: &str, middle: &str, end: &str| {
        format!("---\nid: S5\ntitle: a\n---\n\n{top}\n\n{middle}\n\nc\n\nd\n\n{end}\n")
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
