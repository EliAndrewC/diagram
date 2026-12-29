// The word checks a pattern of these rules is gated by (`karo_text::regex::Lazy`'s `could`). Every Stop is a process of its own and
// builds each pattern it reaches, so a pattern is reached only by a text that holds the words its every match holds. Each check is a
// necessary condition: it may pass a text the pattern does not match, never refuse one it does. `builds.rs` holds both halves: a text
// for each branch of each pattern, and what a Stop builds.

// Whether `text` holds one of `words` (each lowercase ASCII, or a sign that has no case), read as `(?i)` reads them. The two letters
// beyond ASCII that `(?i)` folds onto an ASCII one, the long s and the Kelvin sign, let any text through. A pattern's `\s+` matches
// more than one blank, so a word given here holds a blank only where its pattern writes that blank as itself.
pub(crate) fn said(text: &str, words: &[&str]) -> bool {
    let holds = |w: &&str| {
        let mut runs = text.as_bytes().windows(w.len());
        runs.any(|r| r.eq_ignore_ascii_case(w.as_bytes()))
    };
    words.iter().any(holds) || folds(text)
}

// Whether `text` holds one of the two letters beyond ASCII that `(?i)` folds onto an ASCII one.
fn folds(text: &str) -> bool {
    text.contains(['\u{17f}', '\u{212a}'])
}

// Whether `text` could open a list's item: a bullet or a digit first.
pub(crate) fn item(text: &str) -> bool {
    text.starts_with(|c: char| c == '-' || c == '*' || c.is_numeric())
}

// Whether `text` could name a task: a `T` or an `S` before a digit.
pub(crate) fn task(text: &str) -> bool {
    let mut each = text.split(['T', 'S']).skip(1);
    each.any(|rest| rest.starts_with(char::is_numeric))
}

// Whether `text` could give a count of hours: an `h` after a digit or after `more`.
pub(crate) fn hours(text: &str) -> bool {
    text.match_indices(['h', 'H']).any(|(at, _)| {
        let before = text[..at].trim_end();
        before.ends_with(char::is_numeric) || before.to_lowercase().ends_with("more")
    })
}

// Whether `text` holds the word `I`, alone or before an apostrophe.
pub(crate) fn first_person(text: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|w| w.eq_ignore_ascii_case("i"))
}

// Whether `text` holds a word that puts a thing off, as `promise::TRIGGER` and the landing rule's own list name them.
pub(crate) fn trigger(text: &str) -> bool {
    said(text, &["after", "once", "when", "later", "soon", "until"])
}

// Whether `text` holds `I'll` or `I will`.
pub(crate) fn will(text: &str) -> bool {
    said(text, &["i'll", "i will"])
}

// Whether one of the `most` words after one of `heads` in `text` starts with one of `next`, whatever blanks stand between the words (all
// given in lowercase ASCII, a head's own words one blank apart).
pub(crate) fn follows(text: &str, heads: &[&str], most: usize, next: &[&str]) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    let one = words.join(" ").to_ascii_lowercase();
    let near = |after: &str| {
        let mut each = after.split(' ').skip(1).take(most);
        each.any(|word| next.iter().any(|n| word.starts_with(n)))
    };
    let mut after = heads.iter().flat_map(|h| one.split(h).skip(1));
    after.any(near) || folds(text)
}

// [`follows`] of `I'll` and `I will`, an `also` or a `then` between it and the word or not.
pub(crate) fn will_do(text: &str, next: &[&str]) -> bool {
    follows(text, &["i'll", "i will"], 2, next)
}
