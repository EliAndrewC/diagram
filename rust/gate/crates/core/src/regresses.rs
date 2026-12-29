// PROCESS: NEW_TASKS_COUNTED_BY_KIND.regression_tagged
//
// THE REGRESSION TAG: `make task-add REGRESSES=<commit or task>` writes `[regresses: <ref>]` on the filed line, after its leading
// tags, and `make task-time` and `make feature-report` count a regression by it (the measure crate's `regressions`).
//
// WHY A TAG. No rule over the text tells a regression from a title that only names an earlier task, such as one that says where it
// was filed from; a person has to judge it. A tag can be left off to make the rate look better, so the readers also count, apart,
// the `[bugfix]` lines that carry no tag but name a commit ([`shas`]).
//
// THE FORM: a commit's sha (7 to 40 hex digits, written lowercase), or a task - `T<n>` for one of the filing's own feature, else
// `<feature number> T<n>` (also given as `<n>:T<n>`), or `S<n>` for a standalone task. It stands here and not beside the class tags in the guards' shared crate,
// because that crate is guard files and this is no guard.

use karo_text::names::STANDALONE;

// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[regresses: ";

// The form a refusal names.
pub const FORM: &str =
    "REGRESSES=<commit sha> or REGRESSES=\"<feature> T<n>\" (or T<n>, the filing's own feature; S<n>, a standalone task)";

// What a tag names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    // A commit, its sha (or prefix) lowercase.
    Commit(String),
    // A task: its feature's number, `None` for the filing's own and for a standalone task's bare id, and its id.
    Task(Option<String>, String),
}

impl Target {
    // The tag's written form.
    #[must_use]
    pub fn written(&self) -> String {
        match self {
            Self::Commit(sha) => sha.clone(),
            Self::Task(None, id) => id.clone(),
            Self::Task(Some(f), id) => format!("{f} {id}"),
        }
    }
}

// Is `w` a sha's form: 7 to 40 hex digits?
fn hex(w: &str) -> bool {
    (7..=40).contains(&w.len()) && w.chars().all(|c| c.is_ascii_hexdigit())
}

// `T<n>`, or a standalone task's `S<n>`, from `w` (either case), else `None`.
fn task_id(w: &str) -> Option<String> {
    let n = w.strip_prefix(['T', 't', 'S', 's'])?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).then(|| w.to_ascii_uppercase())
}

// `given` read as a target.
//
// # Errors
// A form that names no commit and no task; the refusal gives [`FORM`].
pub fn parse(given: &str) -> Result<Target, String> {
    let given = given.trim();
    let words: Vec<&str> = given.split([' ', ':']).filter(|w| !w.is_empty()).collect();
    let number = |f: &str| f.chars().all(|c| c.is_ascii_digit());
    match words.as_slice() {
        [one] => match task_id(one) {
            Some(id) => Ok(Target::Task(None, id)),
            None if hex(one) => Ok(Target::Commit(one.to_ascii_lowercase())),
            None => Err(refused(given)),
        },
        [f, id] if number(f) || *f == STANDALONE => task_id(id)
            .map(|id| Target::Task(Some((*f).to_owned()), id))
            .ok_or_else(|| refused(given)),
        _ => Err(refused(given)),
    }
}

fn refused(given: &str) -> String {
    format!("`{given}` names no commit and no task: give {FORM}")
}

// `title` past its first bracketed tag, `None` where it opens with none.
fn past_tag(title: &str) -> Option<&str> {
    let (_, after) = title.strip_prefix('[')?.split_once(']')?;
    (after.is_empty() || after.starts_with(' ')).then(|| after.trim_start_matches(' '))
}

// The tag among the leading tags of `title` (what follows a task line's id), where [`tagged`] writes it: `None` where it has none,
// `Some(Err)` where its inside is no [`parse`] form. One that stands later is the title's own words about a tag, and marks nothing.
#[must_use]
pub fn of(title: &str) -> Option<Result<Target, String>> {
    let mut rest = title;
    loop {
        if let Some(tag) = rest.strip_prefix(OPEN) {
            return Some(match tag.split_once(']') {
                Some((inside, _)) => parse(inside),
                None => Err(format!("the tag {OPEN}...] has no closing `]`")),
            });
        }
        rest = past_tag(rest)?;
    }
}

// `title` with the tag of `target` written after its leading bracketed tags.
#[must_use]
pub fn tagged(title: &str, target: &Target) -> String {
    let mut rest = title;
    while let Some(after) = past_tag(rest) {
        rest = after;
    }
    let head = title[..title.len() - rest.len()].trim_end();
    let tag = format!("{OPEN}{}]", target.written());
    [head, tag.as_str(), rest]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// The words of `line` in a sha's form, lowercase: 7 to 40 hex digits holding a digit and a letter, so that neither a word like
// `defaced` nor a number like `1000000` is one. A real sha of digits alone is missed; at 10 digits that is about 1 in 110,
// `(10/16)^10`.
#[must_use]
pub fn shas(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            hex(w)
                && w.chars().any(|c| c.is_ascii_digit())
                && w.chars().any(|c| c.is_ascii_alphabetic())
        })
        .map(str::to_ascii_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{of, parse, shas, tagged, Target};

    fn task(f: Option<&str>, id: &str) -> Target {
        Target::Task(f.map(str::to_owned), id.to_owned())
    }

    // Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
    #[test]
    fn the_forms_parse_and_others_are_refused() {
        assert_eq!(parse("T63"), Ok(task(None, "T63")));
        assert_eq!(parse(" 468 t63 "), Ok(task(Some("468"), "T63")));
        assert_eq!(parse("468:T63"), Ok(task(Some("468"), "T63")));
        assert_eq!(parse("s12"), Ok(task(None, "S12")));
        assert_eq!(parse("standalone S12"), Ok(task(Some("standalone"), "S12")));
        assert_eq!(parse("C44D9A1"), Ok(Target::Commit("c44d9a1".to_owned())));
        for bad in ["", "c44d9a", "landing", "x T3", "468 T", "468 T6 T7"] {
            let why = parse(bad).unwrap_err();
            assert!(why.contains("names no commit and no task"), "{bad}");
        }
    }

    // Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
    #[test]
    fn a_line_is_read_and_written() {
        assert_eq!(of("[bugfix] a slip"), None);
        assert_eq!(
            of("[bugfix] [regresses: 471 T15] x"),
            Some(Ok(task(Some("471"), "T15")))
        );
        assert!(of("[regresses: soon] x").unwrap().is_err());
        assert!(of("[regresses: T1 x")
            .unwrap()
            .unwrap_err()
            .contains("no closing"));
        // a tag the title only quotes, a real one or a placeholder, is no mark
        assert_eq!(of("[kind: docs/tooling] The [regresses: <ref>] tag"), None);
        assert_eq!(of("483 T26's [regresses: 477 T358] goes unread"), None);
        let t = Target::Commit("abc1234".to_owned());
        assert_eq!(
            tagged("[blocking] [bugfix] a slip", &t),
            "[blocking] [bugfix] [regresses: abc1234] a slip"
        );
        assert_eq!(tagged("a slip", &t), "[regresses: abc1234] a slip");
        assert_eq!(tagged("[bugfix]", &t), "[bugfix] [regresses: abc1234]");
        assert_eq!(tagged("[x]y z", &t), "[regresses: abc1234] [x]y z");
    }

    // Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
    #[test]
    fn each_target_is_written_in_its_form() {
        assert_eq!(Target::Commit("abc1234".to_owned()).written(), "abc1234");
        assert_eq!(task(None, "T15").written(), "T15");
        assert_eq!(task(Some("471"), "T15").written(), "471 T15");
        assert_eq!(
            tagged("x", &task(Some("471"), "T15")),
            "[regresses: 471 T15] x"
        );
    }

    // Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
    #[test]
    fn a_sha_is_a_hex_word_with_a_digit_and_a_letter() {
        assert_eq!(
            shas("since c44d9a14dc (and 0B31311A8C), not defaced, not 1000000, not abc12"),
            ["c44d9a14dc", "0b31311a8c"]
        );
    }
}
