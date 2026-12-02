//! 451 T112: a quoted string read in time by the walk. `QUOTED` (`(?s)(["'])((?:\\.|(?!\1).)*)\1`) took a backslash and the
//! character after it, or the backslash alone, so a quote no later quote closes, followed by n backslashes, cost its backtracking
//! search 2^n tries: `<a write>; echo it's` and forty escapes, the write each guard reads, held the house style guard, main-tree,
//! gm-tree, make-only, readme, gate-write (while a `make done` ran) and the event log's end past 10 s, killed (measured 2026-11-21,
//! the T112 plan section). The command is walked here in a process of its own - this test run again as that process - under a deadline.

use super::super::{
    blanked, held, nested_spans, plain_quote_body, quotes_to_paths, unheld, walk, PYTHON_C_BEFORE,
};
use super::answers_in_time;

/// The variable that makes a child run walk the command.
const CHILD: &str = "L7R_TREE_QUOTE_IN_TIME";

/// A write, then a quote no later quote closes and forty escapes: 2^40 tries for the backtracking search.
fn unclosed() -> String {
    format!("echo hi > f.md; echo it's {}", "\\n".repeat(40))
}

#[test]
fn a_quote_no_later_quote_closes_is_walked_in_time() {
    if std::env::var_os(CHILD).is_some() {
        let w = walk(&unclosed(), Some("/w"), "", "/home/u");
        let paths: Vec<_> = w.targets.iter().map(|t| t.path.clone()).collect();
        println!("T112 walked {paths:?}");
        return;
    }
    let name = "tree::tests::quotes::a_quote_no_later_quote_closes_is_walked_in_time";
    let (passed, said) = answers_in_time(name, CHILD, 10);
    assert!(passed, "the walk did not answer in 10 s: {said}");
    let walked = said.contains(r#"T112 walked [Some("/w/f.md")]"#);
    assert!(walked, "{said}");
}

/// What `quotes_to_paths` makes of a command with `QUOTED`, the pattern it replaced, built here: its replacement as it stood, but a
/// body that is no plain word held as one word (451 T83), where it was blanked to an empty pair - no piece below holds a `$(` or a
/// backquote, so `nested_spans` (467 T12) reads every string as the flat scan does.
fn by_the_pattern(pattern: &fancy_regex::Regex, cmd: &str) -> (String, Vec<(char, String)>) {
    let mut programs = Vec::new();
    let text = pattern
        .replace_all(cmd, |c: &fancy_regex::Captures| {
            let whole = c.get(0).map_or("", |m| m.as_str());
            let Some(q) = [1, 3, 5].iter().find_map(|&k| c.get(k)) else {
                // an escaped character outside quotes, kept as written
                return whole.to_owned();
            };
            let body = [2, 4, 6]
                .iter()
                .find_map(|&k| c.get(k))
                .map_or("", |m| m.as_str());
            let quote = q.as_str();
            let at = q.start();
            // an ANSI-C string's `$` stays where it stood
            let dollar = &cmd[c.get(0).map_or(at, |m| m.start())..at];
            let read = if PYTHON_C_BEFORE.is_match(&cmd[..at]) {
                programs.push((quote.chars().next().unwrap_or('"'), body.to_owned()));
                format!("__py_c_{}__", programs.len() - 1)
            } else if body.is_empty() {
                quote.repeat(2)
            } else if plain_quote_body(body) {
                body.to_owned()
            } else {
                held(quote.chars().next().unwrap_or('"'), body, &mut programs)
            };
            format!("{dollar}{read}")
        })
        .into_owned();
    (text, programs)
}

/// The scan's reading is the pattern's on every text of up to 6 pieces over a double and a single quote, a backslash, a letter, a
/// newline (a body that is no plain word), a character of two bytes and a `python3 -c ` (a program carried out), and on the empty
/// text: the text it leaves and the programs it carries out. The pattern is the shell's since 470 T06: an escaped character outside
/// quotes, an ANSI-C `$'...'` string, a single-quoted string, a double-quoted one (`shape::shell_quoted_spans`).
#[test]
fn the_scan_reads_each_quoted_string_as_the_pattern_read_it() {
    let pattern =
        crate::regex::build(r#"(?s)\\.|\$(')((?:\\.|[^'\\])*)'|(')([^']*)'|(")((?:\\.|[^"\\])*)""#)
            .unwrap();
    let pieces = ["\"", "'", "\\", "a", "\n", "é", "$", "python3 -c "];
    let mut texts = vec![String::new()];
    let mut longest = vec![String::new()];
    for _ in 0..6 {
        longest = longest
            .iter()
            .flat_map(|t| pieces.map(|p| format!("{t}{p}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    for text in &texts {
        let (scan, old) = (
            quotes_to_paths(text, Vec::new()),
            by_the_pattern(&pattern, text),
        );
        assert_eq!(scan, old, "{text:?}");
    }
}

type Place = (Option<String>, &'static str, &'static str);

/// (path, class, how) of each write of a walk standing in `at`, the mirror `m`, the home `/home/u`.
fn writes(cmd: &str, at: &str, m: &str) -> Vec<Place> {
    let w = walk(cmd, Some(at), m, "/home/u");
    w.targets
        .into_iter()
        .map(|t| (t.path, t.class, t.how))
        .collect()
}

fn at(path: &str, class: &'static str, how: &'static str) -> Place {
    (Some(path.to_owned()), class, how)
}

/// 451 T83: a quoted destination that holds a space or a shell character is the one word its quotes make. Found by T79 (2026-11-21):
/// standing in `/tmp`, `cp /tmp/a "<mirror>/x y"`, `echo x > "<mirror>/a b"` and `mv /tmp/a "<mirror>/(x)"` were let through by
/// main-tree while `cp /tmp/a <mirror>/x` was refused - the body blanked, the copy's destination read from the word before it.
#[test]
fn a_quoted_destination_is_the_word_its_quotes_make() {
    let (_d, m, c) = super::mirror("held");
    let (xy, ab, px) = (format!("{m}/x y"), format!("{m}/a b"), format!("{m}/(x)"));
    let cases = [
        (
            format!("cp /tmp/a \"{m}/x y\""),
            vec![at(&xy, "main", "named")],
        ),
        (
            format!("cp /tmp/a '{m}/x y'"),
            vec![at(&xy, "main", "named")],
        ),
        (
            format!("cp /tmp/a {m}/\"x y\""),
            vec![at(&xy, "main", "named")],
        ),
        (
            format!("echo x > \"{m}/a b\""),
            vec![at(&ab, "main", "named")],
        ),
        (
            format!("echo x >> \"{m}/a b\" 2>&1"),
            vec![at(&ab, "main", "named")],
        ),
        (
            format!("mv /tmp/a \"{m}/(x)\""),
            vec![at("/tmp/a", "elsewhere", "named"), at(&px, "main", "named")],
        ),
        (
            format!("echo x | tee -a \"{m}/a;b\""),
            vec![at(&format!("{m}/a;b"), "main", "named")],
        ),
        (
            format!("sed -i \"s/a b/c/\" \"{m}/x y\""),
            vec![at(&xy, "main", "named")],
        ),
        (
            format!("touch \"{m}/a|b\""),
            vec![at(&format!("{m}/a|b"), "main", "named")],
        ),
        (
            format!("cp /tmp/a \"{c}/x y\""),
            vec![at(&format!("{c}/x y"), "clone", "named")],
        ),
        (
            format!("D={m}; cp /tmp/a \"$D/x y\""),
            vec![at(&xy, "main", "named")],
        ),
        (
            format!("D=\"{m}/x y\"; cp /tmp/a \"$D/f\""),
            vec![at(&format!("{m}/x y/f"), "main", "named")],
        ),
        (
            format!("cd \"{m}/a b\" && touch f"),
            vec![at(&format!("{m}/a b/f"), "main", "shell")],
        ),
        (
            format!("git -C \"{m}/a b\" commit -qm m"),
            vec![at(&ab, "main", "named")],
        ),
        (
            "cp /tmp/a \"/tmp/x y\"".to_owned(),
            vec![at("/tmp/x y", "elsewhere", "named")],
        ),
    ];
    for (cmd, want) in cases {
        let got = writes(&cmd, "/tmp", &m);
        assert_eq!(got, want, "{cmd}");
    }
}

/// 451 T83: a held word hides its own splitting characters from the walk - a quoted text that reads as a write is no write, a quoted
/// script is still the script - and a target's segment shows it blanked, as every guard that reads a segment was shown it before.
#[test]
fn a_held_word_hides_its_text_and_shows_its_segment_as_before() {
    let (_d, m, _c) = super::mirror("held-text");
    let cases = [
        (format!("echo \"x > {m}/f; touch {m}/g\""), vec![]),
        (
            format!("git commit -m \"a; touch {m}/g\""),
            vec![at("/tmp", "elsewhere", "shell")],
        ),
        (
            "sed -i \"s/a b/c/\" /tmp/f".to_owned(),
            vec![at("/tmp/f", "elsewhere", "named")],
        ),
        (
            format!("cp /tmp/a \"$(pwd)/x y\" && cd {m} && cp /tmp/a \"$(pwd)/x y\""),
            vec![
                at("/tmp/x y", "elsewhere", "shell"),
                at(&format!("{m}/x y"), "main", "shell"),
            ],
        ),
    ];
    for (cmd, want) in cases {
        let got = writes(&cmd, "/tmp", &m);
        assert_eq!(got, want, "{cmd}");
    }
    let w = walk(
        &format!("cp /tmp/a \"{m}/x y\" 'b c' && echo \"<<x\" > '{m}/a b'"),
        Some("/tmp"),
        &m,
        "/home/u",
    );
    let shown: Vec<&str> = w.targets.iter().map(|t| t.segment.as_str()).collect();
    assert_eq!(shown, ["cp /tmp/a \"\" ''", "echo \"\" > ''"]);
}

/// 451 T83: a stand-in reads back to the character it hides, a private-use character that hides none is kept, in a place and in
/// a shown segment, and a stand-in outside a held word (an arithmetic's) is shown as what it hides.
#[test]
fn a_stand_in_reads_back_and_nothing_else_does() {
    let word = held('"', "/a b;{c}", &mut Vec::new());
    let back = unheld(&word);
    assert_eq!(back, "/a b;{c}");
    // a double-quoted body's `$(...)` is left for the walk, its own parentheses nested, and an unclosed `$(` is hidden
    let nested = held('"', "a $(b (c)) d", &mut Vec::new()).contains("$(b (c))");
    assert!(nested);
    let unclosed = held('"', "x $(y", &mut Vec::new()).contains("$(");
    assert!(!unclosed);
    let other = "\u{F0041}/x";
    let kept = unheld(other);
    assert_eq!(kept, other);
    let seg = format!("cp \u{F0020}x {word} \u{F0041}");
    let shown = blanked(&seg);
    assert_eq!(shown, "cp  x \"\" \u{F0041}");
}

/// 451 T83: what holding a word would have read wrongly, measured on T79's corpus - a `touch` option's value, held as one word, no
/// file written (its substitution case, nested quotes the scan paired flat, is 467 T12's
/// `a_substitutions_own_quotes_nest_inside_its_body` since the scan nests).
#[test]
fn a_piece_of_a_substitution_and_an_option_value_are_no_held_place() {
    let (_d, m, _c) = super::mirror("held-not");
    let cases = [
        (
            "touch -d \"2 hours ago\" /tmp/f",
            vec![at("/tmp/f", "elsewhere", "named")],
        ),
        (
            "touch -d '-600 seconds' /tmp/f -t 202611211200 /tmp/g",
            vec![
                at("/tmp/f", "elsewhere", "named"),
                at("/tmp/g", "elsewhere", "named"),
            ],
        ),
        (
            "touch -r \"/tmp/a b\" /tmp/f",
            vec![at("/tmp/f", "elsewhere", "named")],
        ),
    ];
    for (cmd, want) in cases {
        let got = writes(cmd, &m, &m);
        assert_eq!(got, want, "{cmd}");
    }
}

/// 451 T83: a held double-quoted body's plain `$(...)` is the substitution it is outside quotes (`mkdir -p "$(dirname $F)"` makes
/// F's directory), one holding a quote is a place nothing is known of, and a held brace is no `${` reading the command to its end.
#[test]
fn a_held_words_substitution_and_braces_read_as_outside_quotes() {
    let (_d, m, _c) = super::mirror("held-sub");
    let cases = [
        (
            "F=/tmp/s/v.json; mkdir -p \"$(dirname $F)\"",
            vec![at("/tmp/s", "elsewhere", "named")],
        ),
        (
            "F=/tmp/s/v.json; cp /tmp/a \"$(dirname $F)/x y\"",
            vec![at("/tmp/s/x y", "elsewhere", "named")],
        ),
        (
            "S=/tmp/s; echo x > \"$S/b-$(echo $a | tr -d ' -').out\"",
            vec![(None, "elsewhere", "named")],
        ),
        (
            "cp /tmp/a \"$(git rev-parse --show-toplevel)/x y\"",
            vec![(None, "main", "shell")],
        ),
        (
            "sed -i 's/a b/${#c/' /tmp/f && cp /tmp/a /tmp/g",
            vec![
                at("/tmp/f", "elsewhere", "named"),
                at("/tmp/g", "elsewhere", "named"),
            ],
        ),
        (
            "echo \"${HOME}/a b\" && cp /tmp/a \"${HOME}/x y\"",
            vec![at("/home/u/x y", "elsewhere", "named")],
        ),
    ];
    for (cmd, want) in cases {
        let got = writes(cmd, &m, &m);
        assert_eq!(got, want, "{cmd}");
    }
}

/// 451 T83: a held double-quoted body's `\$(` is an escaped dollar, no substitution, where `\\$(` is a backslash and one, and a
/// `$((` is arithmetic. Found by the walk's diff on T79's corpus (bx#57058, 2026-11-21): `bash -c "...Y='\$(touch $W/out/RAN5)'..."`,
/// a probe whose marker shows the touch never runs, read as a write of RAN5.
#[test]
fn an_escaped_dollar_and_an_arithmetic_are_no_substitution() {
    let (_d, m, _c) = super::mirror("held-escape");
    let q = at("/tmp/q", "elsewhere", "named");
    let cases = [
        ("echo \"\\$(touch /tmp/r)\"", vec![]),
        ("echo \"\\\\$(touch /tmp/q)\"", vec![q.clone()]),
        (
            "echo \"\\$(touch /tmp/r) $(touch /tmp/q)\"",
            vec![q.clone()],
        ),
        ("echo \"n=$((a > b))\"", vec![]),
        ("echo \"n=$((a > b)) $(touch /tmp/q)\"", vec![q.clone()]),
        // outside quotes, misread so before 451 T83 too: `$((o>200?o-200:1))` was a write of `200?o-200:1` (ux#1441, in the clone)
        ("echo $((a > b)) $((o>200?o-200:1))", vec![]),
        // a parenthesis inside an arithmetic nests, its `)` closing no arithmetic
        ("echo $(( (a > b) * 2 )) $(( (n) > (m) ))", vec![]),
        ("echo $(( $(touch /tmp/q; echo 1) > 0 ))", vec![q.clone()]),
        ("(( n > 3 )) && touch /tmp/q", vec![q.clone()]),
        (
            "for ((i=5; i>0; i--)); do touch /tmp/q; done",
            vec![q.clone()],
        ),
        ("if (( n > 3 )); then touch /tmp/q; fi", vec![q.clone()]),
        // as bash 5.3 reads them: an inner parenthesis closing before the outer is subshells, any other `((` arithmetic
        ("((touch /tmp/q) | wc)", vec![q.clone()]),
        ("echo $((touch /tmp/q) && echo x)", vec![q.clone()]),
        ("((cd /tmp; touch /tmp/r))", vec![]),
    ];
    for (cmd, want) in cases {
        let got = writes(cmd, "/tmp", &m);
        assert_eq!(got, want, "{cmd}");
    }
    let w = walk("echo $((a > b)) > /tmp/q", Some("/tmp"), &m, "/home/u");
    let shown: Vec<&str> = w.targets.iter().map(|t| t.segment.as_str()).collect();
    assert_eq!(shown, ["echo $((a > b)) > /tmp/q"]);
}

/// 467 T08 (found by 451 T83, 2026-11-21): an assignment's value is the shell's word, its quoted blank mid-word kept - read from the
/// raw text up to the first blank, `D=<mirror>/"x y"; cp /tmp/a $D/f` was a write of `<mirror>/"x/f`, refused but its path named
/// wrong - and a quoted part next to a plain one is the same word (`D="<mirror>"/sub`), as the walk reads a write's word.
#[test]
fn an_assignment_is_the_whole_word_its_quotes_make() {
    let (_d, m, _c) = super::mirror("assigned");
    let xyf = format!("{m}/x y/f");
    let cases = [
        format!("D={m}/\"x y\"; cp /tmp/a $D/f"),
        format!("D={m}/'x y'; cp /tmp/a $D/f"),
        format!("D=\"{m}\"/'x y'; cp /tmp/a $D/f"),
        format!("D=\"{m}/x\"' y'; cp /tmp/a $D/f"),
        format!("export D={m}/\"x y\" && cp /tmp/a \"$D/f\""),
        format!("D={m}/x\\ y; cp /tmp/a $D/f"),
    ];
    let mut wrong: Vec<(String, Vec<Place>)> = cases
        .into_iter()
        .map(|cmd| (writes(&cmd, "/tmp", &m), cmd))
        .filter(|(got, _)| *got != vec![at(&xyf, "main", "named")])
        .map(|(got, cmd)| (cmd, got))
        .collect();
    let sub = format!("D=\"{m}\"/sub; cp /tmp/a $D/f");
    let got = writes(&sub, "/tmp", &m);
    if got != vec![at(&format!("{m}/sub/f"), "main", "named")] {
        wrong.push((sub, got));
    }
    assert!(
        wrong.is_empty(),
        "{} of 7 read wrong: {wrong:#?}",
        wrong.len()
    );
}

/// 467 T13: a held double-quoted body's `$(...)` that holds a quote is walked as the command it is, its own quotes read as quotes,
/// and so is every `$(` after it in the body. Found by T83's plan review (2026-11-21): `echo "$(touch '/diagram/x')"` read as no
/// write, where `echo "$(touch /diagram/x)"` was one; 472 of bx's 59,116 commands held such a substitution.
#[test]
fn a_substitution_holding_a_quote_in_double_quotes_is_walked() {
    let (_d, m, _c) = super::mirror("held-quoted-sub");
    let cases = [
        (
            format!("echo \"$(touch '{m}/x')\""),
            vec![at(&format!("{m}/x"), "main", "named")],
        ),
        (
            format!("echo \"$(touch '{m}/a b')\""),
            vec![at(&format!("{m}/a b"), "main", "named")],
        ),
        // every `$(` after one holding a quote is walked too
        (
            format!("echo \"$(cat 'a') and $(touch {m}/y)\""),
            vec![at(&format!("{m}/y"), "main", "named")],
        ),
        // a `)` inside the substitution's own quotes closes nothing
        (
            format!("echo \"$(echo ')('; touch {m}/z)\""),
            vec![at(&format!("{m}/z"), "main", "named")],
        ),
        // a quoted text inside the substitution is still no write, an escaped `\$(` still no substitution
        (format!("echo \"$(echo 'x > {m}/f')\""), vec![]),
        (format!("echo \"\\$(touch '{m}/r')\""), vec![]),
        // an unclosed one stays hidden
        (format!("echo \"$(touch '{m}/u' \""), vec![]),
    ];
    for (cmd, want) in cases {
        let got = writes(&cmd, "/tmp", &m);
        assert_eq!(got, want, "{cmd}");
    }
}

/// 467 T12: a quote inside a double-quoted body's `$(...)` or backquotes opens a string of its own, as bash reads it, so the body
/// is the whole `"$(dirname "$F")"`, never `"$(dirname "`, `$F` and `")"`. Read flat, one such body left every quoted body of the
/// command blanked (found by T83's plan review, 2026-11-21): `cp /tmp/a "<mirror>/x y"; echo "$(dirname "$F")"` was a write of
/// `/tmp/a`, where the copy alone is main's.
#[test]
fn a_substitutions_own_quotes_nest_inside_its_body() {
    let (_d, m, _c) = super::mirror("held-nest");
    let xy = vec![at(&format!("{m}/x y"), "main", "named")];
    let cases = [
        format!("cp /tmp/a \"{m}/x y\"; echo \"$(dirname \"$F\")\""),
        format!("echo \"$(dirname \"$F\")\"; cp /tmp/a \"{m}/x y\""),
        format!("echo \"`basename \"$F\"`\" && cp /tmp/a \"{m}/x y\""),
        format!("echo \"$(echo ')')\" && cp /tmp/a \"{m}/x y\""),
        format!("echo \"$(echo \"$(cat \"a)\")\")\" && cp /tmp/a \"{m}/x y\""),
        format!("echo \"$(echo `cat \"a\"`)\" && cp /tmp/a \"{m}/x y\""),
        // a single-quoted body is literal: its `$(` opens nothing, and the command's other bodies are held
        format!("echo '$(' && cp /tmp/a \"{m}/x y\""),
        format!("echo $(echo \")\") && cp /tmp/a \"{m}/x y\""),
    ];
    let mut wrong: Vec<String> = cases
        .iter()
        .filter_map(|cmd| {
            let got = writes(cmd, "/tmp", &m);
            (got != xy).then(|| format!("{cmd}: {got:?}"))
        })
        .collect();
    let redirect = "echo \"$(cat \"x\")\" > \"/tmp/a b\"";
    let got = writes(redirect, &m, &m);
    if got != [at("/tmp/a b", "elsewhere", "named")] {
        wrong.push(format!("{redirect}: {got:?}"));
    }
    assert!(
        wrong.is_empty(),
        "{} of 9 read wrong: {wrong:#?}",
        wrong.len()
    );
    // the substitution's own text is walked, its quoted strings read in turn
    let got = writes("F=/tmp/s/v.json; mkdir -p \"$(dirname \"$F\")\"", &m, &m);
    assert_eq!(got, [at("/tmp/s", "elsewhere", "named")]);
}

/// 467 T12: the nesting scan's strings - a substitution's own quotes inside its double-quoted body, a single-quoted `$(` literal, an
/// unclosed substitution read flat - and its work bounded on a text of `"$(` repeated.
#[test]
fn the_nesting_scan_closes_where_bash_closes() {
    let cases: [(&str, Vec<(usize, usize)>); 7] = [
        ("\"$(a \"b\")\" 'c'", vec![(0, 9), (11, 13)]),
        ("\"`a \"b\"`\"", vec![(0, 8)]),
        ("'$(' \"x\"", vec![(0, 3), (5, 7)]),
        ("\"$(a ')')\"", vec![(0, 9)]),
        ("\"$((1 + (2)))\" \"y\"", vec![(0, 13), (15, 17)]),
        ("\"\\$(\" \"x\"", vec![(0, 4), (6, 8)]),
        ("\"$(a \"b\" \"c\"", vec![(0, 5), (7, 9)]),
    ];
    for (text, want) in cases {
        assert_eq!(nested_spans(text), want, "{text}");
    }
    let long = "\"$(".repeat(20_000);
    let started = std::time::Instant::now();
    let spans = nested_spans(&long);
    assert_eq!(spans.len(), 10_000);
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    let deep = format!("\"{}{}\"", "$(".repeat(100), ")".repeat(100));
    assert_eq!(nested_spans(&deep), [(0, deep.len() - 1)]);
}

/// 467 T37: a case pattern's `)` inside a substitution closes nothing, as bash reads it - the nesting scan (`nested_spans`) and a
/// held body's substitution (`substitution_end`) read the case to its `esac`; a `case` that is no command's first word is a word.
#[test]
fn a_case_patterns_paren_inside_a_substitution_closes_nothing() {
    let (_d, m, _c) = super::mirror("held-case");
    let spans = |text: &str| {
        let end = text.rfind("\" \"").unwrap_or(0);
        vec![(0, end), (end + 2, text.len() - 1)]
    };
    let mut wrong = Vec::new();
    for text in [
        "\"$(case $x in a) echo \"b\";; esac)\" \"c\"",
        "\"$(case $x in a) echo \"b\"; esac)\" \"c\"",
        "\"$(case $x in a|b) echo;& (c) echo \"d\";;& *) :;; esac)\" \"e\"",
        "\"$(case $x in\n a) echo;;\n esac)\" \"e\"",
        "\"$(if :; then case $x in @(a|b)) echo \"c\";; esac; fi)\" \"d\"",
        "\"$(case $x in a) case $y in b) echo \"c\";; esac;; esac)\" \"d\"",
        "\"$(echo case x in a)\" \"b\"",
    ] {
        if nested_spans(text) != spans(text) {
            wrong.push(format!("{text:?}: {:?}", nested_spans(text)));
        }
    }
    let stand_in = super::super::quoted::stand_in;
    let body = "$(case $x in a) echo b;; esac)/c";
    let got = held('"', body, &mut Vec::new());
    let want = format!("{}{body}{}", stand_in('"'), stand_in('"'));
    if got != want {
        wrong.push(format!("held {body:?}: {got:?}"));
    }
    let cmd = format!("echo \"$(case $x in a) echo \"b\";; esac)\" && cp /tmp/a \"{m}/x y\"");
    let got = writes(&cmd, "/tmp", &m);
    if got != [at(&format!("{m}/x y"), "main", "named")] {
        wrong.push(format!("{cmd}: {got:?}"));
    }
    assert!(
        wrong.is_empty(),
        "{} of 8 read wrong: {wrong:#?}",
        wrong.len()
    );
}

/// 470 T06's replay (2026-12-01's builders): `'it'\''s'` - a single quote closed, an escaped quote, a quote reopened, the shell's one
/// way to put a quote in a single-quoted word - was read as the pattern read it, the escaped quote opening a pair with the reopening
/// one, so the rest of the word was walked as code: a hand-in's `MSG='... name'\''s ... echo x > ${D:-<mirror>/x}/f ...'` a write of
/// `/x}/f`. Outside quotes a backslash escapes the character after it, and inside single quotes it is a character like any other.
#[test]
fn an_escaped_quote_outside_quotes_opens_nothing_and_a_single_quoted_backslash_escapes_nothing() {
    let w = |cmd: &str| crate::tree::written::written(cmd, "/w", "/home/u");
    assert_eq!(
        w("make x MSG='it'\\''s; echo x > /zz/f' > /w/log"),
        ["/w", "/w/log"]
    );
    assert_eq!(w("echo 'a'\\''b > /zz/f'"), Vec::<String>::new());
    assert_eq!(w("echo \\'x > /w/f"), ["/w/f"]);
    assert_eq!(w("echo 'C:\\' > /w/f"), ["/w/f"]);
    assert_eq!(w("echo \"a\\\" > /zz/f\" > /w/f"), ["/w/f"]);
    // an ANSI-C string's backslash escapes its quote: `$'it\'s > /zz/f'` is one word
    assert_eq!(w("M=$'it\\'s > /zz/f' && echo x > /w/f"), ["/w/f"]);
}
