// PROCESS: GUARD_ESCAPE_STATES_REASON
//
// A guard is escaped by its token used as an escape - a trailing `# TOKEN: why`, a `TOKEN="why"` prefix - never by a mention in a
// heredoc, a quoted string, a search pattern or a `for ... in` word list, nor by a longer token that holds its letters; and an
// escape names a reason of two words and eight characters, read where the token is used. So each place a command names the token
// is marked before its mentions are dropped, and the marks left say which places are uses.

use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_text::py_text::{is_space, strip};
use karo_text::shape::{blank_heredocs, blank_quotes, strip_heredocs, strip_quotes};

mod edit;
mod made;
mod search;
pub use edit::{edit_reason, edit_texts};
pub use made::edited_file;
use search::drop_mentions;
pub use search::{drop_search_segments, program_at, runs, searches, SEARCHERS};

const REASON_WORDS: usize = 2;
const REASON_CHARS: usize = 8;

static FOR_IN: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\bfor\s+\w+\s+in\b[^;\n]*(?:;|\n|$)").expect("the for pattern")
});
static QUOTED_REASON: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r#"^\s*(["'])(.*?)\1"#).expect("the quoted reason pattern")
});

static STATED: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^([^\S\n]*[:=]|[^\S\n]|$)(.*)").expect("the stated pattern")
});

// Each place `token` stands in `text` by its whole name: `REVIEW_GATE_OK` is no `GATE_OK`.
fn named<'t>(text: &'t str, token: &'t str) -> impl Iterator<Item = usize> + 't {
    let in_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(token)
        .map(|(at, _)| at)
        .filter(move |&at| {
            !text[..at].ends_with(in_name) && !text[at + token.len()..].starts_with(in_name)
        })
}

// The reason given for `token`'s escape in `text`, an edit's or a prompt's, or "": `TOKEN: why` to the end of its line,
// `TOKEN="why"`, `TOKEN='why'` or `TOKEN=why`. A placeholder is passed over, so a refusal's form quoted before the use hides no
// reason after it. A command's is read by `escape_or_refuse`, which knows a use from a mention.
#[must_use]
pub fn reason(text: &str, token: &str) -> String {
    named(text, token)
        .filter_map(|at| stated(&text[at + token.len()..]))
        .find(|why| !placeholder(why))
        .unwrap_or_default()
}

// The reason that `after`, the text after a token, opens with; None where the token is followed by no separator, or by the end of its
// line: the next line is no reason of a bare token.
fn stated(after: &str) -> Option<String> {
    let found = STATED.captures(after).ok().flatten()?;
    let group = |n: usize| found.get(n).map_or("", |g| g.as_str());
    let (sep, rest) = (group(1).trim(), group(2));
    if let Ok(Some(q)) = QUOTED_REASON.captures(rest) {
        return Some(q.get(2).map_or("", |g| g.as_str()).trim().to_owned());
    }
    let said = if sep == "=" {
        rest.split_whitespace().next().unwrap_or("")
    } else {
        rest.trim()
    };
    Some(said.trim_matches(['"', '\'']).to_owned())
}

// The reason `pattern`'s first group reads in `text`, a prompt's or a message's: the first that clears the floor, so a mention before the use
// hides no reason after it, else the first given; None where the pattern stands nowhere.
#[must_use]
pub fn given(pattern: &Regex, text: &str) -> Option<String> {
    let bare = |why: &str| why.trim().trim_matches(['"', '\'']).trim().to_owned();
    let mut whys: Vec<String> = pattern
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| bare(c.get(1).map_or("", |g| g.as_str())))
        .collect();
    let at = whys.iter().position(|why| enough(why)).unwrap_or(0);
    (!whys.is_empty()).then(|| whys.swap_remove(at))
}

// Whether `why` is a form nobody filled in, `<reason: 2+ words, 8+ characters>` as the refusals print it. Its opening `<` tells it: an
// unquoted one is read to its first blank, so its `>` may be gone.
fn placeholder(why: &str) -> bool {
    let quotes = |c: char| is_space(c) || matches!(c, '"' | '\'' | '`' | '\\');
    why.trim_start_matches(quotes).starts_with('<')
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// Whether `why` clears the floor: eight characters and two words, a hyphen or a slash splitting words, and no placeholder.
//
// An empty piece at either end counts as a word, as Python's `re.split(r"[\s\-/]+", why.strip())` counts it, and whitespace is
// Python's, which holds `\x1c`-`\x1f` where the regex crate's `\s` does not.
#[must_use]
pub fn enough(why: &str) -> bool {
    let separates = |c: char| is_space(c) || c == '-' || c == '/';
    let mut words = 1;
    let mut in_run = false;
    for c in strip(why).chars() {
        if separates(c) && !in_run {
            words += 1;
        }
        in_run = separates(c);
    }
    why.chars().count() >= REASON_CHARS && words >= REASON_WORDS && !placeholder(why)
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.used_not_mentioned
// Whether the session put `token` in `cmd` as an escape and did not merely mention it.
#[must_use]
pub fn used(cmd: &str, token: &str) -> bool {
    !reasons_used(cmd, token).is_empty()
}

// The reason given at each use of `token` in `cmd`, in order, "" for a bare one; empty where it is only mentioned.
#[must_use]
pub fn reasons_used(cmd: &str, token: &str) -> Vec<String> {
    let places: Vec<usize> = named(cmd, token).collect();
    // a command that does not name the token needs no pattern compiled
    if places.is_empty() {
        return Vec::new();
    }
    // each place is given a name of its own, one the command does not hold, so the drop can move or cut the text around it
    let mut stem = "KARO_USE".to_owned();
    while cmd.contains(&stem) {
        stem.push('_');
    }
    let (mut marked, mut from) = (String::new(), 0);
    for (n, &at) in places.iter().enumerate() {
        marked.push_str(&cmd[from..at]);
        marked.push_str(&format!("{stem}{n}_"));
        from = at + token.len();
    }
    marked.push_str(&cmd[from..]);
    let kept = strip_quotes(&strip_heredocs(&marked));
    let kept = drop_mentions(&FOR_IN.replace_all(&kept, " "));
    let clean = blank_quotes(&blank_heredocs(cmd));
    places
        .iter()
        .enumerate()
        .filter(|(n, _)| kept.contains(&format!("{stem}{n}_")))
        .map(|(_, &at)| reason_used(cmd, &clean, at, at + token.len()))
        .collect()
}

// The reason given at the use of a token at `at..end` of `cmd`, whose text is `clean` with its heredocs and quotes
// blanked in place. In a comment it runs to the end of the line. Outside one only `=` or `:` opens it, and a shell operator ends it: what follows a bare token is the command's own.
fn reason_used(cmd: &str, clean: &str, at: usize, end: usize) -> String {
    let line = clean[..at].rfind('\n').map_or(0, |n| n + 1);
    let commented = comment_at(&clean[line..at]).is_some();
    let ends = |c: char| c == '\n' || (!commented && matches!(c, ';' | '&' | '|'));
    let stop = clean[end..].find(ends).unwrap_or(clean.len() - end);
    let said = &cmd[end..end + stop];
    // an assignment's value touches its `=`: after `TOKEN= ` stands the command
    let value = said.strip_prefix('=').map(|v| !v.starts_with(is_space));
    if !commented && !value.unwrap_or_else(|| said.starts_with(':')) {
        return String::new();
    }
    stated(said).unwrap_or_default()
}

// Where a comment opens in `line`, its quoted text blanked: a `#` that starts a word.
fn comment_at(line: &str) -> Option<usize> {
    line.match_indices('#').map(|(at, _)| at).find(|&at| {
        let before = line[..at].chars().next_back();
        before.is_none_or(|c| is_space(c) || matches!(c, ';' | '&' | '|' | '(' | ')'))
    })
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.prompt_excepted
// The first reason in `text`, a prompt's or a script's, that is given for `token` after a `:` or an `=` and clears the floor. The mark is asked
// because prose names a token too: the words after a blank, or the line below, are no reason.
#[must_use]
pub fn sound_reason(text: &str, token: &str) -> Option<String> {
    named(text, token)
        .map(|at| &text[at + token.len()..])
        .filter(|after| after.trim_start().starts_with([':', '=']))
        .filter_map(stated)
        .find(|why| enough(why))
}

// What an `*_OK` token in a command does.
#[derive(Debug, PartialEq, Eq)]
pub enum Escape {
    // The token is not used: the guard carries on.
    None,
    // Used with a reason of two words and eight characters: the guard stands aside, the reason recorded.
    Escaped(String),
    // Used with no reason, or too short a one: refused, since the reason is the session's and no tool can supply it.
    Refused(String),
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// Whether `cmd` escapes with `token`, and on what reason.
#[must_use]
pub fn escape_or_refuse(cmd: &str, token: &str) -> Escape {
    let mut whys = reasons_used(cmd, token);
    if whys.is_empty() {
        return Escape::None;
    }
    match whys.iter().position(|why| enough(why)) {
        Some(at) => Escape::Escaped(whys.swap_remove(at)),
        None => Escape::Refused(no_reason(token)),
    }
}

// The refusal of `token` used with no reason, or too short a one. It is this short because its reader needs only the token, the
// floor and the form, and the form is the `TOKEN="<why>"` that the guards' own refusals print.
fn no_reason(token: &str) -> String {
    format!(
        "BLOCKED: {token} with no reason given. Give one where the token is, two words or more \
         and eight characters:\n\n    {token}=\"<why this case is legitimate>\"\n"
    )
}

#[cfg(test)]
mod tests {
    use super::{enough, reason, sound_reason, used};

    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn a_reason_is_read_in_every_form_the_repository_writes() {
        assert_eq!(
            reason("make x  # MEASURE_OK: a batch close here", "MEASURE_OK"),
            "a batch close here"
        );
        assert_eq!(
            reason(r#"MEASURE_OK="the record needs it" make x"#, "MEASURE_OK"),
            "the record needs it"
        );
        assert_eq!(reason("PAIR_OK='two words' make x", "PAIR_OK"), "two words");
        assert_eq!(reason("PAIR_OK=because make x", "PAIR_OK"), "because");
        assert_eq!(reason("make x MEASURE_OK", "MEASURE_OK"), "");
        assert_eq!(reason("make x", "MEASURE_OK"), "");
        // the line after a bare token is no reason of it
        assert_eq!(reason("Go. X_OK\nJudge the shed's page.", "X_OK"), "");
        assert_eq!(reason("Go. X_OK\n: Judge the page", "X_OK"), "");
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn a_reason_needs_two_words_and_eight_characters_a_hyphen_splitting() {
        assert!(enough("CI is down") && enough("read-only") && enough("a/b-cdefg"));
        assert!(!enough("required") && !enough("ok") && !enough("because"));
        // Python's whitespace splits words, and a separator at either end makes an empty word, as `re.split` does
        assert!(enough("abcd\x1cefgh") && enough("-abcdefgh") && enough(" abcdefgh-"));
        assert!(!enough(" abcdefgh "));
    }

    // Catches a refusal's printed form, pasted or quoted, opening the escape it asks a reason for (S2072), and one quoted before a use
    // hiding the reason given there.
    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn a_placeholder_is_no_reason_and_hides_none_after_it() {
        use super::{escape_or_refuse, given, Escape};
        for form in [
            "<reason: 2+ words, 8+ characters>",
            " <why this case is legitimate>",
            "\\\"<why-not:",
            "`<why it is so>`",
        ] {
            assert!(!enough(form), "{form}");
        }
        assert!(enough("fewer than <n> rows") && enough("a -> b is so"));
        let form = "A_OK=\"<reason: 2+ words, 8+ characters>\"";
        assert_eq!(reason(form, "A_OK"), "");
        assert!(matches!(
            escape_or_refuse(&format!("{form} make x"), "A_OK"),
            Escape::Refused(_)
        ));
        let both = format!("say {form}, so A_OK=\"the files all ran\"");
        assert_eq!(reason(&both, "A_OK"), "the files all ran");
        let pattern = karo_text::regex::build(r#"A_OK="([^"]*)""#).unwrap();
        let read = |text: &str| given(&pattern, text);
        assert_eq!(read(&both).as_deref(), Some("the files all ran"));
        assert_eq!(read("A_OK=\"ok\" A_OK=\"no\"").as_deref(), Some("ok"));
        assert_eq!(read("A_OK"), None);
    }

    // Catches a two-word reason under eight characters taken, and prose or the next line read as the reason.
    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    // Asserts GUARD_ESCAPE_STATES_REASON.prompt_excepted.
    #[test]
    fn a_prompt_s_reason_is_the_first_marked_one_over_the_floor() {
        let said = |text: &str| sound_reason(text, "GP_OK");
        assert_eq!(said("// GP_OK: one stage\nx").as_deref(), Some("one stage"));
        assert_eq!(
            said("a GP_OK=\"one stage\" b").as_deref(),
            Some("one stage")
        );
        let later = "GP_OK: <why>\nGP_OK: one stage";
        assert_eq!(said(later).as_deref(), Some("one stage"));
        for short in [
            "GP_OK: a b",
            "GP_OK",
            "GP_OK\nthe next line here",
            "GP_OK:\nthe next line here",
            "the GP_OK escape is not needed",
            "MY_GP_OK: one stage",
        ] {
            assert_eq!(said(short), None, "{short}");
        }
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn a_mention_is_not_an_escape() {
        assert!(used("make x  # MEASURE_OK: why", "MEASURE_OK"));
        assert!(!used(
            r#"git commit -m "MEASURE_OK is a token""#,
            "MEASURE_OK"
        ));
        assert!(!used("cat <<EOF\nMEASURE_OK\nEOF", "MEASURE_OK"));
        assert!(!used("grep -n MEASURE_OK Makefile", "MEASURE_OK"));
        assert!(used("grep -n x Makefile  # MEASURE_OK: why", "MEASURE_OK"));
        assert!(!used(
            "for t in MEASURE_OK PAIR_OK; do echo $t; done",
            "MEASURE_OK"
        ));
    }

    // a searcher's leading assignment is an escape like any other command's; the search's own words are not
    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn a_searcher_s_leading_assignment_is_an_escape() {
        for cmd in [
            r#"PLAN_READ_OK="the section has no heading" grep -n x plan.md"#,
            r"cd /x && PLAN_READ_OK='the section has no heading' rg x plan.md | head",
            r#"A=1 PLAN_READ_OK="the section has no heading" git grep x"#,
            r#"env PLAN_READ_OK="the section has no heading" grep x plan.md"#,
        ] {
            assert!(used(cmd, "PLAN_READ_OK"), "{cmd}");
            assert_eq!(reason(cmd, "PLAN_READ_OK"), "the section has no heading");
        }
        // an assignment's value, and an assignment searched for, are mentions
        for cmd in [
            "P=PLAN_READ_OK grep $P Makefile",
            "grep PLAN_READ_OK=x Makefile",
            "A=1 grep -n PLAN_READ_OK Makefile",
        ] {
            assert!(!used(cmd, "PLAN_READ_OK"), "{cmd}");
        }
    }

    // Each command beside what it does: None a mention, "" a refusal, else the reason it escapes on.
    fn does(table: &[(&str, Option<&str>)]) {
        use super::{escape_or_refuse, Escape};
        for &(cmd, want) in table {
            let got = match escape_or_refuse(cmd, "GATE_OK") {
                Escape::None => None,
                Escape::Refused(_) => Some(String::new()),
                Escape::Escaped(why) => Some(why),
            };
            assert_eq!(got.as_deref(), want, "{cmd}");
        }
    }

    // Catches a mention lending its words to a bare token used after it, and a sound reason lost to a mention before it.
    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn the_reason_is_read_where_the_token_is_used() {
        does(&[
            (
                "git commit -m \"GATE_OK is a token\"; make x # GATE_OK",
                Some(""),
            ),
            (
                "cat <<EOF > f\nGATE_OK: in the body\nEOF\nmake x # GATE_OK",
                Some(""),
            ),
            ("grep GATE_OK some file; make x # GATE_OK", Some("")),
            (
                "echo 'GATE_OK é'; make x # GATE_OK: the files all ran",
                Some("the files all ran"),
            ),
            (
                "cat <<EOF # GATE_OK: the files all ran\nbody\nEOF",
                Some("the files all ran"),
            ),
            (
                "GATE_OK=1 make x # GATE_OK: the files all ran",
                Some("the files all ran"),
            ),
            ("grep a#GATE_OK: some file", None),
            // a command that holds the mark's own name
            ("make KARO_USE0_ x; echo 'GATE_OK: the why'", None),
            ("bash -c 'grep GATE_OK some file'", None),
        ]);
    }

    // Catches the command after a token taken for its reason, and an honest reason cut short or refused.
    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn shell_text_after_a_token_is_no_reason() {
        does(&[
            ("make done GATE_OK && git push", Some("")),
            ("make done GATE_OK -j 4 MODE=fast", Some("")),
            ("make done GATE_OK: ok; git push origin", Some("")),
            ("GATE_OK= ./scripts/run-it now", Some("")),
            ("GATE_OK=ok&&./scripts/run-it", Some("")),
            ("GATE_OK=1 make done F=523", Some("")),
            ("GATE_OK=\"ok\" make done F=523", Some("")),
            ("bash -c 'make done # GATE_OK: ok' && git push", Some("")),
            ("make x # GATE_OK\ngit push origin", Some("")),
            (
                "make x # GATE_OK=\"the files all ran\"",
                Some("the files all ran"),
            ),
            (
                "make done GATE_OK: the files ran && git push",
                Some("the files ran"),
            ),
            (
                "make done # GATE_OK the files ran; it's all & done",
                Some("the files ran; it's all & done"),
            ),
            (
                "GATE_OK=\"ran; all & done\" make done && git push",
                Some("ran; all & done"),
            ),
            (
                "bash -c \"make done # GATE_OK: the files ran\" && ls",
                Some("the files ran"),
            ),
        ]);
    }

    // Catches a longer token opening the guard of the token whose letters it holds.
    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn a_token_is_read_by_its_whole_name() {
        does(&[
            ("REVIEW_GATE_OK=\"the files all ran\" make x", None),
            ("make x # GATE_OKAY: the files all ran", None),
            (
                "REVIEW_GATE_OK=\"the first why\" GATE_OK=\"the files all ran\" make x",
                Some("the files all ran"),
            ),
        ]);
        let prompt = "REVIEW_GATE_OK: the first why\nGATE_OK: the second why";
        assert_eq!(reason(prompt, "GATE_OK"), "the second why");
        assert_eq!(reason("REVIEW_GATE_OK: the first why", "GATE_OK"), "");
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn an_escape_stands_aside_with_its_reason_and_refuses_without() {
        use super::{escape_or_refuse, Escape};
        assert_eq!(escape_or_refuse("make done", "GATE_OK"), Escape::None);
        assert_eq!(
            escape_or_refuse("make done  # GATE_OK: the files all ran", "GATE_OK"),
            Escape::Escaped("the files all ran".to_owned())
        );
        assert!(
            matches!(escape_or_refuse("make done  # GATE_OK: ok", "GATE_OK"), Escape::Refused(w) if w.contains("GATE_OK with no reason given"))
        );
    }

    // The refusal says the token, that a reason of two words is owed and the form to give it, and stays short (260 characters at
    // most); the form is the `TOKEN="<why>"` that the guards' own refusals print.
    // Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
    #[test]
    fn the_no_reason_refusal_names_the_token_the_bar_and_the_form_briefly() {
        use super::{escape_or_refuse, no_reason, Escape};
        let w = no_reason("GATE_OK");
        let refused = escape_or_refuse("make done GATE_OK", "GATE_OK");
        assert_eq!(refused, Escape::Refused(w.clone()));
        let (length, form) = (w.chars().count(), w.contains("GATE_OK=\"<why"));
        assert!(length <= 260 && form && w.contains("two words or more"));
        assert!(!w.contains("# GATE_OK:") && !w.contains("GM 2026-08-30"));
    }
}
