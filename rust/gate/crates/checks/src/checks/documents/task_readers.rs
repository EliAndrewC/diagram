// A pattern that reads a feature's task out of prose knows both ways a task is named, `498 T14` and `F498.T14`.
//
// FEATURE_NAMED_BY_NUMBER teaches the whole id, and each reader writes a pattern of its own, for the words around the id differ. One that
// wants a space between the feature and the task takes a whole id for no task, and says nothing: S1935 mended 26 of them. This scan refuses
// the next, its message the fragment to write. It reads a pattern as it stands on one line; a reader that takes the id apart with no
// pattern, or joins its pattern from pieces, is not seen.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{files_under, re, read, rel};

// The patterns left: the file, words of the pattern's line, and the reason. Each reads a mark that our own tools write, and no prose.
const EXEMPT: &[(&str, &str, &str)] = &[
    (
        "rust/gate/crates/task_add/src/task_add/task_move/rewrite.rs",
        r"\((\d+) T\d+",
        "the mark `(470 T86)` that our own tool put on a moved task",
    ),
    (
        "rust/guard/shared/records/src/features/task_turned.rs",
        r"^\(\d+ T\d+",
        "the same mark, on a line turned into a file",
    ),
    (
        "rust/gate/crates/claims/src/claims/carry.rs",
        r"\Aknown: ",
        "the line on a known drift that the same file writes",
    ),
    (
        "rust/gate/crates/measure_lane/src/measure/tool_builds/kept.rs",
        "BUILDER-BRIEF ",
        "the first line of a builder's brief",
    ),
    (
        "rust/gate/crates/measure_session/src/measure/pre_review.rs",
        "|standalone S)[0-9]+",
        "the subject of a hand-in's commit, `477 T1,T2`",
    ),
    (
        "rust/gate/crates/split/src/ties/single/tests.rs",
        "",
        "the patterns that the counter of such readers is tried on: they are its input, and read no id",
    ),
    (
        "rust/gate/crates/checks/src/checks/documents/task_readers.rs",
        "",
        "this check, whose self-test seeds each refused form",
    ),
];

// In a pattern's source: a feature's number and the space that must follow it, then, as group 1, what is allowed up to a task's id.
// The number is `\d{3}`, `[0-9]{3}`, `\d{3,4}`, `\d+`, or `\d{{3}}` in a `format!`; what may stand between it and the space
// is another word in its place (`|standalone`), a group's end, or one optional group (`(?:'s)?`).
static SPACED: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?:\\d|\[0-9\])(?:\+|\{\{?\d(?:,\d?)?\}\}?)(?:\|[a-z]+)?\)*(?:\(\?:[^()]*\)\?)?(?:\(\?[:=])?",
        r#"((?: |\\s|\[[^\]"]*(?: |\\s)[^\]"]*\])[^"]{0,60}?)"#,
        r"T[A-Z\]]*(?:\|[a-z ]*S)?\)?\(?(?:\\d|\[0-9\])",
    ))
});
// A dot that a pattern takes: `\.`, or one in a class.
static DOT: LazyLock<Regex> = LazyLock::new(|| re(r"\\\.|\[[^\]]*\.[^\]]*\]"));

const FIX: &str = r"reads a feature's task as `498 T14` alone, and takes the whole id `F498.T14` for no task - put `\bF?(\d{3})(?:\s+|\.)` before the task's id, the dot ahead of any longer choice, and give its test a whole id (FEATURE_NAMED_BY_NUMBER)";

fn finds(of: &Regex, text: &str) -> bool {
    of.is_match(text).unwrap_or(false)
}

// Each line of one source file that holds a pattern of the spaced form alone, named by `name` and its number.
fn of_source(name: &str, src: &str) -> Vec<String> {
    // the words any such pattern holds, asked first: few lines have them, and the pattern costs far more to ask
    let holds = |line: &str| line.contains('T') && (line.contains(r"\d") || line.contains("[0-9]"));
    let spaced = |line: &str| {
        let mut all = SPACED.captures_iter(line).map_while(Result::ok);
        all.any(|c| !finds(&DOT, &c[1]))
    };
    let left = |line: &str| {
        let mut own = EXEMPT.iter().filter(|(file, ..)| *file == name);
        own.any(|(_, words, _)| line.contains(words))
    };
    src.lines()
        .enumerate()
        .filter(|(_, line)| holds(line) && !left(line) && spaced(line))
        .map(|(i, _)| format!("{name}:{}: the pattern {FIX}", i + 1))
        .collect()
}

// Every refused pattern under `rust/` of the tree at `top`.
// PROCESS: FEATURE_NAMED_BY_NUMBER.whole_id_read
pub(in crate::checks) fn scan(top: &Path) -> Vec<String> {
    files_under(&top.join("rust"), ".rs")
        .iter()
        .flat_map(|p| of_source(&rel(p, top), &read(p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a spaced form let through: each is a pattern S1935 found, or one of its forms.
    // Asserts FEATURE_NAMED_BY_NUMBER.whole_id_read.
    #[test]
    fn a_pattern_of_the_spaced_form_alone_is_refused_with_its_fix() {
        for pattern in [
            r"feature (\d{3}) (T\d+[a-z]?)|\b(?:standalone|task) (S\d+[a-z]?)\b",
            r"\((?:standalone )?((?:\d{3} )?[ST]\d+[a-z]?),",
            r"(\d{{3}})(?:'s|,)?\s+(?:amendment\s+\d+,?\s+)?(?:[ST]\d+[a-z]?'s\s+)?",
            r"\b\d{3}(?:\s+|-)[ST]\d+[a-z]?\b",
            r"\b(\d{3}) (?:plan )?(?:T\d+, )*(D\d+[a-z]?)",
            r"\b(\d{3})(?:'s)?(?= (?:[TDR]\d|FR-|SC-))",
            r"\b(?:(\d{3}) T|S)(\d+)[a-z]?\b",
            r"\b(?:(\d{3})[ :-])?([ST]\d+[a-z]?)\b",
            r"\bafter (?:(\d{3,4}) )?([ST]\d+[a-z]?)\b",
            r"\b(\d+|standalone)\s+[ST]\d+[a-z]?\b",
            r"^(?:[0-9]{3} T|standalone S)[0-9]+",
        ] {
            let got = of_source("x.rs", &format!("\nre(r\"{pattern}\")\n"));
            assert_eq!(got.len(), 1, "{pattern}");
            assert!(got[0].starts_with("x.rs:2: the pattern reads a feature's task as `498 T14`"));
        }
    }

    // Would catch a pattern that knows both forms refused, or one that reads no feature's task.
    // Asserts FEATURE_NAMED_BY_NUMBER.whole_id_read.
    #[test]
    fn a_pattern_of_both_forms_or_of_no_task_passes() {
        for pattern in [
            r"\bF?(\d{3})(?:\s+|\.)([ST]\d+[a-z]?)",
            r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)",
            r"\bF?(\d{3})(?: |\.(?=T))(?:plan )?(?:T\d+, )*(D\d+)",
            r"\bF?(\d{3})(?:'s)?(?=\.T\d| (?:[TDR]\d|FR-))",
            r"\b\d{8}T\d{6}Z?\b|\b\d{4}-\d\d-\d\d(?:T\d\d:\d\d)?",
            r"pass \d+ of the round",
        ] {
            let got = of_source("x.rs", &format!("re(r\"{pattern}\")"));
            assert!(got.is_empty(), "{got:?}");
        }
    }

    // Would catch the scan reading no file, a tool's own mark refused, or the rest of such a file left with it.
    // Asserts FEATURE_NAMED_BY_NUMBER.whole_id_read.
    #[test]
    fn every_source_under_rust_is_read_and_an_exempt_line_alone_is_left() {
        let top = karo_os::tempdir::TempDir::new("task-readers");
        let seeded = "re(r\"^\\((\\d+) T\\d+\")\nre(r\"(\\d{3}) T\\d+\")\n";
        for name in ["rust/a/src/x.rs", EXEMPT[0].0, "docs/x.rs"] {
            let at = top.join(name);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, seeded).unwrap();
        }
        let got = scan(&top);
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(got[0].starts_with("rust/a/src/x.rs:1: "));
        assert!(got[1].starts_with("rust/a/src/x.rs:2: "));
        assert!(got[2].starts_with(&format!("{}:2: ", EXEMPT[0].0)));
    }
}
