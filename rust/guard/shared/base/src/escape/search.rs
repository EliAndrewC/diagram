// What of a command only searches: a token among a search's words is a mention, whatever stands before the program that searches - a
// keyword, a wrapper, a bracket, `find -exec`.

use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use super::comment_at;
use karo_text::spelled::{command_at, name_of, GIT_VALUED};

pub const SEARCHERS: &[&str] = &[
    "grep", "egrep", "fgrep", "ugrep", "rg", "ack", "ag", "ripgrep",
];
// The programs whose words hold a pattern beside what they may write.
const PATTERN_READERS: [&str; 4] = ["sed", "awk", "gawk", "mawk"];
// The shell's words after which a command starts.
const OPENERS: [&str; 9] = [
    "do", "then", "else", "elif", "if", "while", "until", "!", "{",
];
// The options that make a git command a search of the history.
const GIT_SEARCHES: [&str; 3] = ["-S", "-G", "--grep"];
const EXECS: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

static SEGMENT: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r";|\|\||\||&&|\n").expect("the segment pattern"));
static ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^[A-Za-z_][A-Za-z0-9_]*=\S*$").expect("the assignment pattern")
});
static REDIRECT: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^\d*[<>]+&?(\S*)$").expect("the redirection pattern")
});
static ESCAPED: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r#"\\[\n|;&()`"'#]"#).expect("the escaped operator pattern")
});
static BLANKED: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r#"""|''"#).expect("the blanked string pattern"));
static BACKTICKS: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"`([^`]*)`").expect("the backtick pattern"));
static BRACKET: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"([$<>@?*+=!]?)\(([^()]*)\)").expect("the bracket pattern")
});
static STARTS: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r#"["'()`]|(?<![<>&])&(?![>&])"#).expect("the command start pattern")
});

// `clean`, a command whose quoted strings are blanked, with every place a command starts in it made a `;`: a lone `&`, a bracket, a
// backtick, the string an interpreter's `-c` runs. A bracket's content is moved to the end as a command of its own, so that the
// command it stood in stays one; an escaped operator starts nothing. The `.` left for a string or a
// bracket is no letter of a token, so none is completed by it.
fn starts_apart(clean: &str) -> String {
    let text = ESCAPED.replace_all(clean, " ");
    let text = BLANKED.replace_all(&text, ".");
    let mut text = pulled(&BACKTICKS, &text);
    while BRACKET.is_match(&text).unwrap_or(false) {
        text = pulled(&BRACKET, &text);
    }
    STARTS.replace_all(&text, ";").into_owned()
}

// `text` with each match's content, the pattern's last group, moved to the end behind a `;`. What is left in its place is a word
// where the shell puts the content's output there, and a `;` for a bracket that only groups.
fn pulled(pattern: &Regex, text: &str) -> String {
    let mut moved = String::new();
    let left = pattern
        .replace_all(text, |c: &Captures| {
            moved.push(';');
            moved.push_str(c.get(c.len() - 1).map_or("", |g| g.as_str()));
            let groups = c.len() > 2 && c.get(1).is_some_and(|g| g.as_str().is_empty());
            if groups {
                ";"
            } else {
                "."
            }
        })
        .into_owned();
    left + &moved
}

// `clean` with every search segment's pattern dropped, since what a command looks for is not what it does. The names of the
// assignments before the searcher are kept: `TOKEN="why" grep ...` is the form the refusals print, and it must work when it is
// typed as printed. Their values are not kept, a token there being a mention. A trailing comment is kept, and so are `find`'s own
// words before the search it runs.
#[must_use]
pub fn drop_search_segments(clean: &str) -> String {
    drop_segments(clean, SEARCHERS)
}

// `clean` with what it only looks for dropped, for a reader of escapes: the searches, and the `sed` and `awk` programs, whose words
// are no escape either. A reader of what a command writes keeps those ([`drop_search_segments`]), since `sed -i` writes its words.
pub(super) fn drop_mentions(clean: &str) -> String {
    drop_segments(
        &starts_apart(clean),
        &[SEARCHERS, &PATTERN_READERS].concat(),
    )
}

// `clean` with the words of every segment that runs one of `programs`, or a git search, dropped.
fn drop_segments(clean: &str, programs: &[&str]) -> String {
    let kept: Vec<String> = SEGMENT
        .split(clean)
        .map_while(Result::ok)
        .map(|seg| {
            let words: Vec<&str> = seg.split_whitespace().collect();
            let Some((from, at)) = search_at(&words, programs) else {
                return seg.to_owned();
            };
            let mut kept: String = words[..from].iter().flat_map(|w| [*w, " "]).collect();
            for w in &words[from..at] {
                if ASSIGN.is_match(w).unwrap_or(false) {
                    kept.extend(w.split_inclusive('=').next());
                    kept.push(' ');
                }
            }
            kept.push_str(comment_at(seg).map_or("", |at| &seg[at + 1..]));
            kept
        })
        .collect();
    kept.join(" ")
}

// Where the command that searches starts among `words` and where its searcher stands, or None where they search nothing.
fn search_at(words: &[&str], programs: &[&str]) -> Option<(usize, usize)> {
    reached(words, &|name, rest| {
        programs.contains(&name) || (name == "git" && git_searches(rest))
    })
}

// Where the command starts among `words` whose program and own words `wanted` takes, and where that program stands: the command
// they run, or one that `find -exec` runs. Only `find -exec` starts one past the first word.
fn reached(words: &[&str], wanted: &dyn Fn(&str, &[&str]) -> bool) -> Option<(usize, usize)> {
    let at = program_at(words);
    let (name, rest) = (name_of(words.get(at)?), &words[at + 1..]);
    if wanted(name, rest) {
        return Some((0, at));
    }
    if name != "find" {
        return None;
    }
    rest.iter().enumerate().find_map(|(i, w)| {
        let from = at + i + 2;
        let (start, found) = EXECS
            .contains(w)
            .then(|| reached(&words[from..], wanted))??;
        Some((from + start, from + found))
    })
}

// Whether a command's `words` run a search, whatever stands before the searcher: a wrapper with its options, git's own options,
// `find -exec`.
#[must_use]
pub fn searches(words: &[&str]) -> bool {
    search_at(words, SEARCHERS).is_some()
}

// Whether a command's `words` run `program`, reached in any of the ways [`searches`] reads.
#[must_use]
pub fn runs(words: &[&str], program: &str) -> bool {
    reached(words, &|name, _| name == program).is_some()
}

// Where the program stands that `words` run: past the shell's openers, the redirections, the assignments and the wrappers.
#[must_use]
pub fn program_at(words: &[&str]) -> usize {
    let mut at = 0;
    while let Some(w) = words.get(at) {
        let step = if OPENERS.contains(w) {
            1
        } else if let Ok(Some(c)) = REDIRECT.captures(w) {
            // a bare `>` takes the next word as its file
            1 + usize::from(c.get(1).is_some_and(|g| g.as_str().is_empty()))
        } else {
            command_at(&words[at..])
        };
        if step == 0 {
            break;
        }
        at += step;
    }
    at
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.used_not_mentioned
// Whether git, given `rest`, searches: `git grep` past git's own options, or a history search (`git log -S`).
fn git_searches(rest: &[&str]) -> bool {
    let mut at = 0;
    while let Some(w) = rest.get(at).filter(|w| w.starts_with('-')) {
        at += 1 + usize::from(GIT_VALUED.contains(w));
    }
    let Some((sub, given)) = rest.get(at..).and_then(<[&str]>::split_first) else {
        return false;
    };
    let searches = |w: &&str| GIT_SEARCHES.iter().any(|s| w.starts_with(s));
    *sub == "grep" || (["log", "show", "rev-list"].contains(sub) && given.iter().any(searches))
}

#[cfg(test)]
mod tests {
    use super::super::{drop_search_segments, reason, used};

    // The commands of `cmds` whose GATE_OK is read as a use, or as none, against `wanted`.
    fn misread<'a>(cmds: &[&'a str], wanted: bool) -> Vec<&'a str> {
        let wrong = |c: &&str| used(c, "GATE_OK") != wanted;
        cmds.iter().copied().filter(wrong).collect()
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn a_token_searched_for_is_a_mention_whatever_leads_the_search() {
        let mentions = [
            // the shell's openers
            "for f in a b; do grep -n GATE_OK $f Makefile; done; make done",
            "if grep -q GATE_OK Makefile; then make done; fi",
            "if ! grep -q GATE_OK Makefile; then make done; fi",
            "if true; then grep GATE_OK Makefile; else rg GATE_OK x; fi; make done",
            "while ! time grep -q GATE_OK log; do sleep 1; done",
            "{ grep GATE_OK Makefile; }; make done",
            // the wrappers with their options, a redirection
            "ls | xargs grep GATE_OK",
            "ls | xargs -0 -n 1 grep GATE_OK Makefile && make done",
            "timeout 60 sudo -u x /usr/bin/grep GATE_OK Makefile",
            "2>/dev/null grep GATE_OK Makefile; < Makefile grep GATE_OK",
            // git's own searches
            "git -C /x --no-pager grep GATE_OK -- docs",
            "git --config-env a.b=HOME grep GATE_OK",
            "git --attr-source HEAD grep GATE_OK",
            "git -C /x log --oneline -S GATE_OK -- docs; git log --grep=GATE_OK x",
            // a pattern in a sed or awk program
            "sed -n /GATE_OK/p Makefile; make done",
            "for f in a b; do awk /GATE_OK/ $f Makefile; done; make done",
            // find runs the search
            r"find . -name '*.rs' -exec grep -l GATE_OK {} \; ; make done",
            // each place a command starts
            "sleep 1 & grep GATE_OK Makefile",
            "make done 2>&1 | grep GATE_OK",
            "(grep GATE_OK Makefile); make done",
            "make done N=$(grep -c GATE_OK Makefile)",
            "make done N=`grep -c GATE_OK Makefile`",
            "diff <(grep GATE_OK a) <(cd x; grep GATE_OK b)",
            "f() { grep GATE_OK Makefile; }; f; make done",
            "case $x in a) grep GATE_OK Makefile;; esac; make done",
            r#"bash -c "grep GATE_OK Makefile"; make done"#,
            r#"bash -c "if grep '' GATE_OK Makefile; then make done; fi""#,
            // one search still, its words split by a bracket, an escape or a line's end
            "grep $(cat p) GATE_OK Makefile",
            "grep $((1+2)) GATE_OK Makefile",
            r"grep PAIR_OK\|GATE_OK Makefile",
            "grep -n \\\n GATE_OK Makefile",
        ];
        assert_eq!(misread(&mentions, false), Vec::<&str>::new());
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn an_escape_beside_a_search_is_still_a_use() {
        let reasoned = [
            r#"if GATE_OK="the files all ran" grep -q x Makefile; then make done; fi"#,
            r#"for f in a b; do GATE_OK="the files all ran" xargs grep x $f; done"#,
            r#"(cd /x && GATE_OK="the files all ran" make done)"#,
            r#"for f in a; do grep x $f; GATE_OK="the files all ran" make done; done"#,
            r#"GATE_OK="the files all ran" make done N=$(grep -c x Makefile)"#,
            "if grep x Makefile; then make done; fi  # GATE_OK: the files all ran",
            "for f in a; do grep x $f  # GATE_OK: the files all ran\ndone",
            "find . -exec grep x {} +  # GATE_OK: the files all ran",
            r#"GATE_OK="the files all ran" sed -i s/a/b/ x"#,
            "awk /x/ Makefile  # GATE_OK: the files all ran",
        ];
        assert_eq!(misread(&reasoned, true), Vec::<&str>::new());
        assert!(reasoned
            .iter()
            .all(|c| reason(c, "GATE_OK") == "the files all ran"));
        let bare = [
            "make done N=$(grep -c x Makefile) GATE_OK",
            "grep x Makefile & make done GATE_OK",
            "git log GATE_OK",
            "git -C GATE_OK",
            "find . -exec make done GATE_OK +",
            "find GATE_OK -exec grep x {} +",
            "sudo; > GATE_OK",
        ];
        assert_eq!(misread(&bare, true), Vec::<&str>::new());
    }

    // Asserts GUARD_ESCAPE_STATES_REASON.used_not_mentioned.
    #[test]
    fn a_search_s_words_go_and_its_assignments_names_stay() {
        for (cmd, kept) in [
            ("FOO=1 sudo /usr/bin/rg x && ls", "FOO=   ls"),
            ("do A=1 grep x", "A= "),
            // what a sed writes is no search to a reader of written text
            ("sed -i s/a/b/ x", "sed -i s/a/b/ x"),
            ("find . -exec env A=1 grep x", "find . -exec A= "),
        ] {
            assert_eq!(drop_search_segments(cmd), kept);
        }
    }
}
