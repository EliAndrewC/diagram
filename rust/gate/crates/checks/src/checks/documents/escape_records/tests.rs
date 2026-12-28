// The scan on small trees, one fault seeded in each.

use super::*;
use crate::checks::tests::put;

const FILE: &str = "rust/guard/a/src/g.rs";
const OTHER: &str = "scripts/make/b.mk";
const RECORDED: &str = "// NOTE_OK\nfn f() {\n match used(c, \"SEED_OK\") {\n Y(w) => log(\n  \"escaped\",\n  &w,\n  \"seed-ok\",\n ),\n}\nmod tests {\n \"LATER_OK\"\n";
const SILENT: &str =
    "fn f() { if used(c, \"SEED_OK\") { return; } log(\"blocked\", c, \"SEED_OK-no-reason\"); }\n";

// The problems of a tree holding `files`, judged but for the names that are `no_escape`.
fn of(files: &[(&str, &str)], no_escape: &[(&str, &str)]) -> Vec<String> {
    let dir = crate::checks::scratch("escape-records");
    for (name, text) in files {
        put(&dir, name, text);
    }
    judged(&sources(&dir), no_escape)
}

// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_place_that_records_its_token_passes_and_a_silent_one_is_named() {
    assert_eq!(of(&[(FILE, RECORDED)], &[]), Vec::<String>::new());
    let silent = of(&[(FILE, SILENT)], &[]);
    assert_eq!(silent.len(), 1, "{silent:?}");
    assert!(silent[0].starts_with(&format!("SEED_OK is read in {FILE}, which records no")));
    // a recording elsewhere does not cover a second place
    let second = [(FILE, RECORDED), ("rust/gate/x/src/h.rs", SILENT)];
    assert_eq!(of(&second, &[]).len(), 1);
    // a test's file is no place
    let test = [("rust/guard/a/src/g/tests.rs", SILENT)];
    assert_eq!(of(&test, &[]), Vec::<String>::new());
}

// The recipes' and the shell's own forms.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_recipe_and_a_script_are_read_too() {
    let kept = "t:\n\t$(if $(SEED_OK),$(LOGESCAPE) SEED_OK \"$$SEED_OK\",@:)\n";
    assert_eq!(of(&[(OTHER, kept)], &[]), Vec::<String>::new());
    let bare = [
        (OTHER, "t:\n\tx $(if $(SEED_OK),--ok,)\n"),
        ("scripts/c.sh", "[ -z \"${SEED_OK:-}\" ] || exit 0\n"),
        ("Makefile", "A = $(SEED_OK)\n"),
    ];
    assert_eq!(of(&bare, &[]).len(), 3);
}

// Would catch a mark believed where its record has gone, and one left behind by the code it spoke of.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_mark_answers_for_a_place_while_its_record_and_its_reading_stand() {
    let at = "rust/guard/a/src/log.rs";
    let read = |mark: &str| format!("fn a() {{}}\n// {mark}\n{SILENT}");
    let elsewhere = read("ESCAPE RECORDED ELSEWHERE: SEED_OK");
    let none = |why: &str| read(&format!("ESCAPE OWES NO RECORD: SEED_OK{why}"));
    let log = |call: &str| format!("fn a() {{}}\n// ESCAPE RECORDED HERE: SEED_OK\n{call}\n");
    let kept = log("log(\"escaped\", w, \"other-rule\");");
    let clean = Vec::<String>::new();
    // recorded in another file, by a mark or under the token's own rule, or in this one
    assert_eq!(of(&[(FILE, &elsewhere), (at, &kept)], &[]), clean);
    assert_eq!(of(&[(FILE, &elsewhere), (at, RECORDED)], &[]), clean);
    let both = format!("{SILENT}{kept}");
    assert_eq!(of(&[(FILE, &both)], &[]), clean);
    assert_eq!(of(&[(FILE, &none(" - a reader"))], &[]), clean);
    let one = |files: &[(&str, &str)], words: &str| {
        let said = of(files, &[]);
        assert!(said.len() == 1 && said[0].contains(words), "{said:?}");
    };
    one(&[(FILE, &none(" - why"))], "does not say why");
    one(&[(FILE, &elsewhere)], "which no other file records");
    // two files record the token: the reading says which, and that one's going is told though the other stands
    let other = ("rust/gate/x/src/h.rs", RECORDED);
    one(
        &[(FILE, &elsewhere), (at, &kept), other],
        "which 2 other files record",
    );
    let own = read("ESCAPE RECORDED ELSEWHERE: SEED_OK as start");
    let tied = kept.replace("SEED_OK", "SEED_OK as start");
    assert_eq!(of(&[(FILE, &own), (at, &tied), other], &[]), clean);
    one(
        &[(FILE, &own), other],
        "names `SEED_OK as start`, which no other file records",
    );
    // a recipe's mark asks for the record of its own token
    let make = |t: &str| {
        format!("V = 1\n# ESCAPE RECORDED HERE: SEED_OK as start\nt:\n\t$(LOGESCAPE) {t} \"x\"\n")
    };
    assert_eq!(of(&[(FILE, &own), (OTHER, &make("SEED_OK"))], &[]), clean);
    one(
        &[(FILE, &own), (OTHER, &make("later"))],
        "b.mk:2: its `ESCAPE RECORDED HERE:` stands over no record",
    );
    // the record has moved from under its mark
    let gone = log("log(\"blocked\", w);");
    one(
        &[(FILE, &elsewhere), (at, &gone)],
        "log.rs:2: its `ESCAPE RECORDED HERE:` stands over no record",
    );
    // the reading has moved away, and the mark stayed
    let stale = "x;\n// ESCAPE RECORDED ELSEWHERE: SEED_OK\nfn f() {}\n";
    one(
        &[(FILE, stale), (at, RECORDED)],
        "names `SEED_OK`, which this file does not read",
    );
    one(&[(at, &kept)], "names `SEED_OK`, which nothing reads");
}

// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_token_in_a_form_the_scan_does_not_know_is_told_of() {
    let odd = [(FILE, "const HINT: &str = \"say SEED_OK here\";\n")];
    let told = of(&odd, &[]);
    assert!(told.len() == 1 && told[0].contains("read nowhere this scan knows"));
    let word = [("SEED_OK", "a word")];
    assert_eq!(of(&odd, &word), Vec::<String>::new());
    let unnamed = of(&[(FILE, "")], &word);
    assert!(unnamed.len() == 1 && unnamed[0].contains("which nothing names"));
}

// The patterns that open with a token.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_pattern_that_opens_with_a_token_reads_it() {
    for form in [
        r#"re(r"(?m)^[ \t]*SEED_OK[ \t]*[=:]")"#,
        r##"re(r#"SEED_OK\s*[=:]"#)"##,
        r##"re(r#"\bSEED_OK="([^"]*)""#)"##,
        r#"re("SEED_OK:")"#,
    ] {
        let (_, read) = tokens("a.rs", &[form.to_owned()]);
        assert!(read.contains("SEED_OK"), "{form}");
    }
}

// Catches a reader that writes the floor out again: each form a copy stood in, broken over lines as the formatter breaks it.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn a_floor_counted_out_in_place_is_named_and_the_shared_one_passes() {
    let floors = |text: &str| {
        let dir = crate::checks::scratch("escape-records-floor");
        put(&dir, FILE, text);
        put(&dir, OTHER, "x: why.chars().count() < 8\n");
        own_floors(&sources(&dir))
    };
    for copy in [
        "if why.split_whitespace().count() < 2 {}\n",
        "why.split_whitespace()\n    .count()\n    >= 2\n",
        "strip(why).chars().count() >= 8\n",
        "if split(&first).len() < 2 {}\n",
    ] {
        let said = floors(copy);
        assert_eq!(said.len(), 1, "{copy}: {said:?}");
        assert!(said[0].starts_with(&format!("{FILE} counts a reason's words")));
        let marked = |why: &str| floors(&format!("x;\n// FLOOR OF NO ESCAPE: {why}\n{copy}"));
        assert_eq!(marked("a record's words"), Vec::<String>::new());
        assert!(marked("words")[0].contains("does not say what the text is"));
    }
    let shared = "if !enough(why) || why.chars().count() < 80 {}\n";
    assert_eq!(floors(shared), Vec::<String>::new());
    let gone = floors(&format!(
        "x;\n// FLOOR OF NO ESCAPE: a record's words\n{shared}"
    ));
    assert!(gone.len() == 1 && gone[0].contains("stands over no count"));
}

// An empty tree fails for the list's own names: the scan asks the real list.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn the_scan_asks_the_list_of_names() {
    let dir = crate::checks::scratch("escape-records-empty");
    let said = scan(&dir);
    assert_eq!(said.len(), NOT_ESCAPES.len());
    assert!(said.iter().all(|p| p.starts_with("NOT_ESCAPES lists")));
}
