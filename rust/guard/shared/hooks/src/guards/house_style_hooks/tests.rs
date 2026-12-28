// The guard's reading of each shape of edit and command, and the decider's branches. `tests/hooks/test-house-style-hooks.sh`
// tests the hook as a session runs it. The forbidden words are assembled from parts here, because the hook would correct them
// typed whole.

use serde_json::{json, Value};

use super::{cased, decide, exempt, plan, report, Report, EM, SPAN};
use crate::protocol::{Answer, Event};
use l7r_os::session::Session;

const WORD: &str = concat!("col", "our");
const WORD_FIXED: &str = "color";

fn run(c: &str) -> (String, Vec<String>, Vec<String>) {
    plan(c, &SPAN)
}

fn bash(cmd: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": "/repo", "tool_input": {"command": cmd}}),
    }
}

fn edit(path: &str, new: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": {"file_path": path, "new_string": new}}),
    }
}

fn answers(e: &Event) -> Vec<Answer> {
    l7r_os::log::quiet();
    decide(e, &Session::from_input(&e.input))
}

fn updated(r: &Report, key: &str) -> Option<String> {
    match r {
        Report::Corrected(v, _, _) => v.get(key).and_then(Value::as_str).map(str::to_owned),
        _ => None,
    }
}

#[test]
fn a_command_is_corrected_where_it_writes_and_left_where_it_names() {
    // Asserts HOUSE_STYLE_CORRECTED.bash_corrected.
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    assert_eq!(
        run(&format!("cat > a.md <<'EOF'\nthe {WORD} of it\nEOF")).0,
        format!("cat > a.md <<'EOF'\nthe {WORD_FIXED} of it\nEOF")
    );
    assert_eq!(
        run(&format!("echo 'an {WORD} - here' >> a.md")).0,
        format!("echo 'an {WORD_FIXED} - here' >> a.md")
    );
    for named in [
        format!("! grep -qiE '{WORD}' a.md"),
        format!("echo x && grep -c {WORD} a.md"),
        format!("n=$(grep -c {WORD} a.md); echo $n"),
        format!("python3 -c \"re.compile(r'({WORD}|beta)')\""),
        format!("cat docs/{WORD}-notes.md"),
        format!("grep -n $'{EM}' a.md"),
        format!("python3 -c \"t.replace('{EM}', ' - ')\""),
        format!("echo 'the token `{WORD}` is named' >> a.md"),
        format!("python3 - <<'PY'\nWORDS = {{'{WORD}', 'beta'}}\nPY"),
        format!("python3 - <<'PY'\nparts = re.split(r'a {EM} b', t)\nPY"),
        format!("python3 - <<'PY'\ns = s.replace(a, '\u{300c}his own,{EM} an {WORD}')\nPY"),
    ] {
        assert!(run(&named).1.is_empty(), "{named}");
    }
    assert_eq!(
        run(&format!("python3 - <<'PY'\nt = \"the {WORD} of it\"\nPY"))
            .1
            .len(),
        1
    );
    assert_eq!(run("echo plain").0, "echo plain");
}

#[test]
fn the_fix_shape_is_warned_on_and_left_as_typed() {
    // Asserts HOUSE_STYLE_CORRECTED.fix_warned.
    let sed = format!("sed -i 's/{WORD}/beta/' a.md");
    assert_eq!(run(&sed), (sed.clone(), vec![], vec![WORD.to_owned()]));
    assert_eq!(
        run(&format!("git ls-files | xargs sed -i 's/{WORD}/x/'")).2,
        [WORD]
    );
    assert_eq!(run(&format!("find . -exec sed -i s/{WORD}/x/ ;")).2, [WORD]);
    assert_eq!(
        run(&format!(
            "python3 - <<'PY'\nt = t.replace('{WORD}', '{WORD_FIXED}')\nPY"
        ))
        .2,
        [WORD]
    );
}

#[test]
fn a_heredoc_landing_outside_the_project_is_held_whole() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    let c = format!("make x && cat > /tmp/r.txt <<'EOF'\nthe {WORD}\nEOF\necho the {WORD}");
    assert_eq!(
        run(&c).0,
        format!("make x && cat > /tmp/r.txt <<'EOF'\nthe {WORD}\nEOF\necho the {WORD_FIXED}")
    );
    for (opener, end) in [
        ("'END-MSG'", "END-MSG"),
        ("EOF.1", "EOF.1"),
        ("\\EOF", "EOF"),
        // the word behind blanks ends no body
        ("E", "  E\nthe {WORD}\nE"),
        ("-E", "  E\nthe {WORD}\n\tE"),
    ] {
        let end = &end.replace("{WORD}", WORD);
        for to in [
            format!("cat > /tmp/r.txt <<{opener}"),
            format!("cat <<{opener} > /tmp/r.txt"),
        ] {
            let held = format!("{to}\nthe {WORD}\n{end}\necho the ");
            assert_eq!(
                run(&format!("{held}{WORD}")).0,
                format!("{held}{WORD_FIXED}")
            );
        }
        // a body's line is text, never a search that names the word
        let body = |word: &str| format!("cat > a.md <<{opener}\nit\ngrep the {word}\n{end}");
        let fixed = body(WORD_FIXED).replace(WORD, WORD_FIXED);
        assert_eq!(run(&body(WORD)).0, fixed);
    }
    // ...a home typed with its `~` too
    let home = c.replace("/tmp/r.txt", "~/.claude/projects/p/memory/a.md");
    assert_eq!(
        run(&home).0,
        home.replace(
            &format!("echo the {WORD}"),
            &format!("echo the {WORD_FIXED}")
        )
    );
    let unclosed = format!("cat <<'EOF' > /tmp/r.txt\nthe {WORD}");
    assert!(run(&unclosed).1.is_empty());
    let project = format!("cat > /repo/a.md <<'EOF'\nthe {WORD}\nEOF");
    assert_eq!(run(&project).1.len(), 1);
}

#[test]
fn an_edit_is_corrected_with_its_spans_held_out() {
    // Asserts HOUSE_STYLE_CORRECTED.corrected_not_refused.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    let got = report(&edit("/r/a.py", &format!("the {WORD} and `{WORD}`")));
    assert_eq!(
        updated(&got, "new_string"),
        Some(format!("the {WORD_FIXED} and `{WORD}`"))
    );
    let dashed = report(&edit("/r/a.py", &format!("a {EM} b")));
    assert_eq!(updated(&dashed, "new_string").as_deref(), Some("a - b"));
    assert_eq!(
        report(&edit("/r/a.md", &format!("\"the {WORD}\""))),
        Report::Silent
    );
    assert!(matches!(
        report(&edit("/r/a.py", &format!("\"the {WORD}\""))),
        Report::Corrected(..)
    ));
    assert_eq!(report(&edit("/tmp/a.md", WORD)), Report::Silent);
    assert_eq!(
        report(&edit("/r/tests/hooks/fixtures/a.json", WORD)),
        Report::Silent
    );
    assert_eq!(report(&edit("/host-l7r-repo/x.md", WORD)), Report::Silent);
    assert_eq!(report(&edit("/r/x/l7r.md", WORD)), Report::Silent);
    assert_eq!(report(&edit("/r/gm-request.md", WORD)), Report::Silent);
    assert_eq!(report(&edit("/r/CLAUDE.md", WORD)), Report::Silent);
    assert_eq!(report(&edit("/r/a.md", "")), Report::Silent);
    let source = format!("<!-- SOURCE: GM NOTES -->{WORD}<!-- END SOURCE -->");
    assert_eq!(report(&edit("/r/a.py", &source)), Report::Silent);
}

#[test]
fn the_gms_own_words_are_only_reported() {
    // Asserts HOUSE_STYLE_CORRECTED.gm_words_reported.
    let path = "specs/open/features/100-x/request.md";
    // the word is named in a code span: the record keeps the text, and the house-style check of the push would refuse it bare
    let named = format!("`{WORD}` [the GM own words");
    assert!(
        matches!(report(&edit(path, WORD)), Report::Refused(t, "gm-words") if t.contains(&named))
    );
    // ...and in the new layout
    let moved = report(&edit("specs/open/features/100-x/request.md", WORD));
    assert!(matches!(moved, Report::Refused(t, "gm-words") if t.contains(&named)));
    // ...and a dash, named in words, bare
    let dash = report(&edit(path, "a \u{2014} b"));
    assert!(
        matches!(dash, Report::Refused(t, "gm-words") if t.starts_with("em-dash (U+2014) [the GM own words"))
    );
    let warned = report(&bash(&format!(
        "echo {WORD} >> specs/open/features/100-x/request.md"
    )));
    // ...and no advice to fix them: the push's check exempts the file, so no gate fails on the word
    assert!(
        matches!(warned, Report::Warned(t) if t.contains("records the GM speaking") && !t.contains("fix now"))
    );
}

#[test]
fn a_command_written_outside_is_silent_and_one_with_both_is_a_warning() {
    // Asserts HOUSE_STYLE_CORRECTED.outside_left.
    // Asserts HOUSE_STYLE_CORRECTED.fix_warned.
    assert_eq!(
        report(&bash(&format!("echo {WORD} > /tmp/x.txt"))),
        Report::Silent
    );
    let both = report(&bash(&format!("echo {WORD} {WORD_FIXED} >> a.md")));
    assert!(matches!(both, Report::Warned(ref t) if t.contains("BOTH spellings")));
    let got = report(&bash(&format!("echo {WORD} >> a.md")));
    assert_eq!(
        updated(&got, "command"),
        Some(format!("echo {WORD_FIXED} >> a.md"))
    );
    // each notice names a word in a code span, so that a record keeping the notice holds no bare British word
    assert!(matches!(both, Report::Warned(t) if t.contains(&format!("payload: `{WORD}`."))));
    assert!(
        matches!(got, Report::Corrected(_, ref n, _) if n.contains(&format!("(`{WORD}` -> `{WORD_FIXED}`)")))
    );
    assert_eq!(report(&bash(&format!("grep {WORD} a.md"))), Report::Silent);
    assert_eq!(report(&bash(&format!("cat 'a {WORD}/b'"))), Report::Silent);
}

// A named path is a file, never a directory on the way to one. In a project under `/tmp/t42/run.py8Q`, a name `mktemp` can give,
// `/tmp/t42/run.py` would otherwise read as a file named under /tmp, and the project's own writes would be left uncorrected as
// ones outside it.
#[test]
fn a_directory_whose_name_runs_past_an_extension_names_no_file() {
    // Asserts HOUSE_STYLE_CORRECTED.outside_left.
    let write = |dir: &str| {
        report(&bash(&format!(
            "cd /tmp/t45/{dir}/diagram/.clones/c && python3 - <<'PY'\np = 'docs/a.html'\nopen(p, 'w').write('the {WORD}')\nPY"
        )))
    };
    for dir in ["run.ab8Q", "run.py8Q", "run.sh8Q", "run.md8Q", "run.json"] {
        let got = updated(&write(dir), "command");
        assert!(got.is_some_and(|c| c.contains(WORD_FIXED)), "{dir}");
    }
}

// ...and a file's extension keeps its letters: a scratch `.jsonl`, a transcript and a `.pyc` written from a program stay outside.
// A word boundary after the extension would turn each into a correction of text under /tmp.
#[test]
fn a_file_named_past_its_extension_is_still_named() {
    // Asserts HOUSE_STYLE_CORRECTED.outside_left.
    for path in [
        "/tmp/a.py",
        "/tmp/x.jsonl",
        "/home/u/.claude/projects/p/s.jsonl",
        "/tmp/x.pyc",
    ] {
        let program = format!("python3 - <<'PY'\nopen('{path}', 'w').write('the {WORD}')\nPY");
        assert_eq!(report(&bash(&program)), Report::Silent, "{path}");
    }
}

#[test]
fn a_sed_beside_a_write_is_named_in_the_note_and_an_en_dash_is_corrected() {
    // Asserts HOUSE_STYLE_CORRECTED.fix_warned.
    // Asserts HOUSE_STYLE_CORRECTED.hyphens_only.
    let got = report(&bash(&format!(
        "sed -i s/{WORD}/x/ a.md; echo the {WORD} >> b.md"
    )));
    assert!(
        matches!(got, Report::Corrected(_, ref n, _) if n.contains("Left as typed and NOT corrected"))
    );
    let en = report(&edit("/r/a.py", &format!("a {} b", super::EN)));
    assert_eq!(updated(&en, "new_string").as_deref(), Some("a - b"));
}

// Catches a refusal logged under its event's name, so that its entry named no rule: the GM's words, and a hit that no correction
// reaches, here a word that only the two texts of one call make together.
// Asserts HOUSE_STYLE_CORRECTED.gm_words_reported.
// Asserts HOUSE_STYLE_CORRECTED.corrected_not_refused.
#[test]
fn a_refusal_is_logged_under_its_rule() {
    let mut halves = edit("/r/a.py", &WORD[..3]);
    halves.input["tool_input"]["content"] = json!(&WORD[3..]);
    halves.input["tool_input"]["old_string"] = json!(WORD);
    let rows = l7r_os::testkit::logged(|| {
        answers(&edit("specs/open/features/1-x/request.md", WORD));
        answers(&halves);
    });
    assert_eq!(
        rows,
        [
            "house-style blocked gm-words",
            "house-style blocked uncorrected-edit"
        ]
    );
}

#[test]
fn the_answers() {
    // Asserts HOUSE_STYLE_CORRECTED.corrected_not_refused.
    // Asserts HOUSE_STYLE_CORRECTED.fix_warned.
    // Asserts HOUSE_STYLE_CORRECTED.gm_words_reported.
    assert!(matches!(
        &answers(&bash(&format!("echo {WORD} >> a.md")))[..],
        [Answer::Rewrite(_), Answer::Notice(_)]
    ));
    assert!(matches!(
        &answers(&bash(&format!("sed -i s/{WORD}/x/ a.md")))[..],
        [Answer::Notice(_)]
    ));
    assert!(
        matches!(&answers(&edit("specs/open/features/1-x/request.md", WORD))[..], [Answer::Refuse(t)] if t.contains("BLOCKED: house style") && t.contains(concat!("deme", "sne")))
    );
    assert!(answers(&bash("ls")).is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write"}),
    };
    assert!(answers(&none).is_empty());
}

#[test]
fn case_is_kept() {
    // Asserts HOUSE_STYLE_CORRECTED.american_spellings.
    // Asserts HOUSE_STYLE_CORRECTED.rule_files_exempt.
    assert_eq!(updated(&Report::Silent, "x"), None);
    assert_eq!(cased("COLOR", "color"), "COLOR");
    assert_eq!(cased("Color", "color"), "Color");
    assert_eq!(cased("color", "color"), "color");
    assert_eq!(cased("Color", ""), "");
    assert!(exempt("a/house_style_words.tsv") && !exempt("a/other.rs"));
}

// The table is asked of whole words read by one pattern. Catches a row that is no plain lower-case word, which no word read would ever
// equal; a house form that is itself a row, which one pass over the text would leave; and a pattern built for a row, 43 of which took
// most of a corrected call (491 T78).
#[test]
fn the_table_is_asked_of_whole_words_and_builds_no_pattern_a_row() {
    // Asserts HOUSE_STYLE_CORRECTED.american_spellings.
    for (british, american) in super::PAIRS.iter() {
        assert!(british.bytes().all(|b| b.is_ascii_lowercase()), "{british}");
        assert_eq!(super::listed(american), None, "{american}");
        let upper = british.to_uppercase();
        let text = format!("a {british}, x{british} {british}_y \u{e9}{british} ({upper}-z)");
        let want = format!(
            "a {american}, x{british} {british}_y \u{e9}{british} ({}-z)",
            american.to_uppercase()
        );
        assert_eq!(super::americanize(&text), want);
        assert_eq!(
            run(&format!("echo '{british} {american}' > a.md")).2,
            [*british]
        );
    }
    let built = l7r_text::regex::BUILT.lock().unwrap().clone();
    let a_row = |p: &&String| super::PAIRS.iter().any(|(b, _)| p.contains(b));
    assert_eq!(built.iter().find(a_row), None);
}

// Catches a held shape built for a command that could hold no match of it (the `$(...)` search takes longest of all to build), and one
// skipped for a command that does hold it.
#[test]
fn a_held_shape_is_built_only_for_a_command_that_could_hold_it() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    let holding = [
        "$(grep -l x)",
        "a|b",
        "[a\u{2014}]",
        "'\u{2013}'",
        "a/b.md",
        "'x'",
        "\u{300c}x",
    ];
    for (shape, text) in super::HELD_SHAPES.iter().zip(holding) {
        assert!(shape.on("echo x").is_none(), "{text}");
        assert!(shape.is_match(text), "{text}");
    }
}

// Catches notes in the text's order where they stand in the table's, and a word found twice told twice.
#[test]
fn the_notes_stand_in_the_table_s_order_each_once() {
    // Asserts HOUSE_STYLE_CORRECTED.american_spellings.
    let ((first, a), (second, b)) = (super::PAIRS[0], super::PAIRS[2]);
    let (text, notes) = super::correct_plain(&format!("{second} {first} {second}"));
    assert_eq!(text, format!("{b} {a} {b}"));
    let note = |w: &str, h: &str| format!("`{w}` -> `{h}`");
    assert_eq!(notes, [note(first, a), note(second, b)]);
}

#[test]
fn a_dash_takes_the_whitespace_python_counts_around_it() {
    // Asserts HOUSE_STYLE_CORRECTED.hyphens_only.
    assert_eq!(super::americanize("a\u{1c}\u{2014}\u{1f}b"), "a - b");
    assert_eq!(super::americanize("a\u{a0}\u{2013}\u{a0}b"), "a - b");
}

#[test]
fn a_tool_s_text_is_americanized_its_quotations_held_out() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    let (brit, us) = (format!("gr{}", "ey"), "gray");
    assert_eq!(
        super::americanize(&format!("a {brit} band, <q>a {brit} quoted</q>")),
        format!("a {us} band, <q>a {brit} quoted</q>")
    );
}

// Only the range is styled, while the quotations are read over the whole text: one before the range, one that the range starts
// inside (its words kept though the range holds no quote mark) and one after it. A word outside the range stays as written.
#[test]
fn a_range_is_americanized_in_place_the_text_s_quotations_held_out() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    let (brit, us) = (format!("gr{}", "ey"), "gray");
    let text = format!("{brit} \"q {brit}\" \"a {brit}\" b {brit} c \u{2014} \"{brit}\" {brit}");
    let (at, end) = (text.find("a ").unwrap(), text.rfind(" \"").unwrap() + 1);
    assert_eq!(
        super::americanize_within(&text, at, end),
        format!("{brit} \"q {brit}\" \"a {brit}\" b {us} c - \"{brit}\" {brit}")
    );
}

// The straight quotes of a JSON record are no quotation to the push's check, so words in them are corrected. The spans held in
// every kind of text are kept.
#[test]
fn a_record_s_text_is_americanized_straight_quotes_too() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    let brit = format!("behavio{}", "ur");
    assert_eq!(
        super::americanize_record(&format!(
            "the {brit} \u{2013} \"{brit}\", \u{201c}{brit}\u{201d}, `{brit}`, <q>{brit}</q>"
        )),
        format!("the behavior - \"behavior\", \u{201c}{brit}\u{201d}, `{brit}`, <q>{brit}</q>")
    );
}

#[test]
fn a_json_value_is_americanized_its_keys_as_written() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let brit = format!("behavio{}", "ur");
    let got = super::americanize_json(&serde_json::json!({
        brit.clone(): [format!("a {brit}"), {"n": 3, "t": format!("\"{brit}\"")}], "b": null, "c": true
    }));
    assert_eq!(
        got,
        serde_json::json!({brit.clone(): ["a behavior", {"n": 3, "t": "\"behavior\""}], "b": null, "c": true})
    );
}

// The CPU time past which a search fails its test, in nanoseconds of its own thread's: 30 s, a CONVENTION and a knob. It is about
// ten times what the spelling scan took on the host's slowest core, and four times its worst with 88 copies running at once.
const CPU_BOUND_NS: u64 = 30_000_000_000;

// `f`'s answer, or a failure once the thread running it has spent [`CPU_BOUND_NS`] on the CPU, so that a quadratic search, or a
// scan over an error it repeats, fails the test rather than hangs it. The bound is that thread's own CPU time, the first field of
// its `/proc/<pid>/task/<tid>/schedstat`, and never the wall time: a busy host stretches the wall time and not the work, and a
// bound on it would fail good work.
fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    use std::sync::mpsc::{channel, RecvTimeoutError::Timeout};
    let (at, its_stat) = channel();
    let (tx, rx) = channel();
    let _run = std::thread::spawn(move || {
        let me = std::fs::read_link("/proc/thread-self");
        let _ = at.send(me.map(|t| std::path::Path::new("/proc").join(t).join("schedstat")));
        tx.send(f())
    });
    let stat = its_stat.recv().expect("it starts").expect("a Linux /proc");
    loop {
        match rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(answer) => return answer,
            Err(e) => assert_eq!(e, Timeout, "the search panicked"),
        }
        // A thread that sent its answer and ended since has no file: 0, and the next receive takes the answer.
        // no closure here: one that runs only while the file stands is a line no test reaches when the thread has ended
        let stat_text = std::fs::read_to_string(&stat).unwrap_or_default();
        let ns: u64 = stat_text
            .split_whitespace()
            .next()
            .unwrap_or("0")
            .parse()
            .unwrap_or(0);
        assert!(ns < CPU_BOUND_NS, "ran past its CPU bound: {ns} ns");
    }
}

// A heredoc body this guard leaves unblanked, since no line ends it. It holds
// `text`, then a quote that nothing closes, then forty escapes: a backtracking search for a quoted string would make 2^40 tries.
fn unclosed_in_body(text: &str) -> String {
    format!("cat <<\\EOF > f.md\n{WORD} {text}'{}", "\\n".repeat(40))
}

// The mask of the separators finds the command's quoted strings without a backtracking search, which would never answer on this
// command.
#[test]
fn a_quote_nothing_closes_is_masked_in_time() {
    let (out, notes, _) = within(|| run(&unclosed_in_body("it")));
    assert!(out.contains(WORD_FIXED) && !out.contains(WORD), "{out}");
    assert!(!notes.is_empty());
}

// The pattern of a Python `re` call is found without a backtracking search too, so one with no closing quote is read in time.
#[test]
fn a_pattern_argument_nothing_closes_is_held_in_time() {
    let (out, notes, _) = within(|| run(&unclosed_in_body("re.compile(")));
    assert!(out.contains(WORD_FIXED) && !out.contains(WORD), "{out}");
    assert!(!notes.is_empty());
}

// The mask blanks the quoted strings that a plain pattern for them (built here) finds, on every text of up to 4 characters over a
// double and a single quote, a backslash, a letter, a newline and a character of two bytes.
#[test]
fn the_mask_blanks_the_quoted_strings_the_pattern_found() {
    let pattern = l7r_text::regex::build(r#"(?s)\\.|('[^']*'|"(?:\\.|[^"\\])*")"#).unwrap();
    for text in l7r_os::testkit::texts_by(&["\"", "'", "\\", "a", "\n", "é"], 4) {
        let mut bytes = text.as_bytes().to_vec();
        let found = pattern.captures_iter(&text).map_while(Result::ok);
        for m in found.filter_map(|c| c.get(1)) {
            bytes[m.start() + 1..m.end() - 1].fill(b' ');
        }
        let (got, want) = (super::masked(&text), String::from_utf8_lossy(&bytes));
        assert_eq!(got, want, "{text:?}");
    }
}

// The arguments of the `re` calls are held where a plain pattern for them (built here) holds them, on every text of up to 3
// of these pieces, and of as many after a call: two calls, one with a blank before its argument, a prefix, the quotes, a backslash, a letter, a newline and `é`.
#[test]
fn a_pattern_argument_is_held_where_the_shape_held_it() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    let shape = l7r_text::regex::build(r#"(?s)re\.(?:compile|search|match|fullmatch|split|sub|subn|findall|finditer)\(\s*[rbuf]{0,2}(['"])(?:\\.|(?!\1).)*\1"#).unwrap();
    let pieces = [
        "re.compile(",
        "re.subn( ",
        "r",
        "'",
        "\"",
        "\\",
        "a",
        "\n",
        "é",
    ];
    let texts = l7r_os::testkit::texts_by(&pieces, 3);
    let called = texts.iter().map(|t| format!("re.compile({t}"));
    for text in texts.iter().cloned().chain(called) {
        let want: Vec<(usize, usize)> = shape
            .find_iter(&text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end()))
            .collect();
        let got: Vec<(usize, usize)> = super::re_call_patterns(&text)
            .into_iter()
            .map(|(a, b, _)| (a, b))
            .collect();
        assert_eq!(got, want, "{text:?}");
    }
}

// A git search is held as a mention however git is spelled, as the bare `git grep` is.
#[test]
fn a_git_search_is_held_however_git_is_spelled() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    for s in ["git", "\\git", "/usr/bin/git", "\"git\"", "command git"] {
        for named in [
            format!("echo \"$({s} grep -l {WORD})\" >> a.md"),
            format!("{s} grep -n {WORD} a.md"),
        ] {
            assert!(run(&named).1.is_empty(), "{named}");
        }
    }
    let other = format!("echo \"$(/tmp/mygit grep -l {WORD})\" >> a.md");
    assert_eq!(run(&other).1.len(), 1);
}

#[test]
fn british_outside_quotes_holds_a_quotation_and_the_gm_s_notes() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    // a spec agent's commit is read by this function
    let upper = WORD.to_uppercase();
    let text = format!(
        "{WORD} and {upper}, \"{WORD}\", `{WORD}`, \u{201c}{WORD}\u{201d}\n<!-- SOURCE: GM NOTES -->{WORD}<!-- END SOURCE -->"
    );
    let found = super::british_outside_quotes(&text, true);
    let at = text.find(&upper).unwrap();
    let want = vec![
        (0, WORD.to_owned(), WORD_FIXED.to_owned()),
        (at, upper.clone(), WORD_FIXED.to_uppercase()),
    ];
    assert_eq!(found, want);
    // outside a prose file a straight quote holds nothing
    let code = super::british_outside_quotes(&text, false);
    assert_eq!(code.len(), 3, "{code:?}");
}

// A `SOURCE: GM NOTES` block keeps the GM's words in every helper that a tool writes through - for a reply's text, a record's and
// a range - and in an edit that is corrected beside it.
#[test]
fn the_gm_s_notes_keep_their_words_in_every_helper() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    let notes = format!("<!-- SOURCE: GM NOTES -->\nthe {WORD} \"{WORD}\"\n<!-- END SOURCE -->");
    let text = format!("a {WORD}\n{notes}\nb {WORD}");
    let fixed = format!("a {WORD_FIXED}\n{notes}\nb {WORD_FIXED}");
    assert_eq!(super::americanize(&text), fixed);
    assert_eq!(super::americanize_record(&text), fixed);
    let at = text.find("the ").unwrap();
    assert_eq!(
        super::americanize_within(&text, at, text.len()),
        fixed.replacen(&format!("a {WORD_FIXED}"), &format!("a {WORD}"), 1)
    );
    assert_eq!(
        updated(&report(&edit("/r/a.py", &text)), "new_string"),
        Some(fixed)
    );
}

// A NotebookEdit carries its cell in `new_source` and names its file in `notebook_path`. It is corrected as an Edit is.
#[test]
fn a_notebook_cell_is_corrected_as_an_edit_is() {
    // Asserts HOUSE_STYLE_CORRECTED.corrected_not_refused.
    // Asserts HOUSE_STYLE_CORRECTED.hyphens_only.
    let cell = |path: &str, src: &str| Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "NotebookEdit", "tool_input": {"notebook_path": path, "new_source": src}}),
    };
    let got = report(&cell("/r/a.ipynb", &format!("the {WORD} {EM} `{WORD}`")));
    assert_eq!(
        updated(&got, "new_source"),
        Some(format!("the {WORD_FIXED} - `{WORD}`"))
    );
    assert_eq!(report(&cell("/tmp/a.ipynb", WORD)), Report::Silent);
}

// Catches a dash at a line's edge joining its line to the next, in a text and in a command, where the next line would run as the
// first one's words.
#[test]
fn a_dash_at_a_line_s_edge_keeps_the_line_break() {
    // Asserts HOUSE_STYLE_CORRECTED.hyphens_only.
    for (typed, wanted) in [
        ("one \u{2014}\ntwo", "one -\ntwo"),
        ("one\u{2014} \r\ntwo", "one -\r\ntwo"),
        ("one\n\u{2014} two", "one\n- two"),
        ("one\n    \u{2013}two", "one\n    - two"),
        ("one\n\u{2014}\ntwo", "one\n-\ntwo"),
        ("one \u{2014} two\u{2013}three", "one - two - three"),
        ("\u{2014} two", " - two"),
    ] {
        assert_eq!(super::americanize(typed), wanted, "{typed:?}");
    }
    assert_eq!(
        run(&format!("echo done {EM}\ntouch a.md")).0,
        "echo done -\ntouch a.md"
    );
}

// Catches a search or a `sed` behind a program's own options read as another program, so that its words are corrected with the write
// beside it. Each holds two words, since a one-word string is held by its shape whatever runs it.
#[test]
fn a_search_and_a_sed_are_held_whatever_options_stand_before_them() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    // Asserts HOUSE_STYLE_CORRECTED.fix_warned.
    let write = format!("echo the {WORD} >> b.md");
    let fixed = format!("echo the {WORD_FIXED} >> b.md");
    for search in [
        "git -C /diagram grep -n",
        "git -c 'a.b=c d' --no-pager grep",
        "git --git-dir /x/.git grep",
        "git --config-env a.b=HOME grep",
        "git --attr-source HEAD grep",
        "ls | xargs -n 1 grep",
        "ls | xargs --max-args 1 -I {} grep",
        "timeout 5 nice -n 5 rg",
        "find . -type f -exec grep",
        "if ! grep",
        "(cd x; grep",
        "{ grep",
        "(grep",
        "grep -n \\\n ",
        "echo x; for f in a; do ugrep",
    ] {
        let cmd = format!("{search} \"the {WORD}\" a.md; {write}");
        let (got, _, warned) = run(&cmd);
        assert_eq!(got, format!("{search} \"the {WORD}\" a.md; {fixed}"));
        assert!(warned.is_empty(), "{search}");
    }
    let inner = format!("n=$(git -C /diagram grep -c \"the {WORD}\" a.md); {write}");
    assert_eq!(run(&inner).0, inner.replace(&write, &fixed));
    for sed in [
        "ls | xargs -n 1 sed -i",
        "ls | xargs -d '\\n' -P 4 sed -i",
        "find . -execdir /usr/bin/sed -i",
        "sudo -u x sed -i",
    ] {
        let cmd = format!("{sed} \"s/the {WORD} of/the hue of/\" a.md");
        assert_eq!(run(&cmd), (cmd.clone(), vec![], vec![WORD.to_owned()]));
    }
    // ...and another program behind the same options is corrected
    let other = format!("ls | xargs -n 1 echo \"the {WORD}\"");
    assert_eq!(run(&other).1.len(), 1);
}

// Catches the exemption asked of a file the command only names: a rule file read beside a write to the project let the write pass,
// and a rule file written whose name the reader of names did not know was corrected.
#[test]
fn a_command_is_exempt_by_the_file_it_writes() {
    // Asserts HOUSE_STYLE_CORRECTED.rule_files_exempt.
    // Asserts HOUSE_STYLE_CORRECTED.bash_corrected.
    let rules = "rust/gate/crates/checks/src/checks/house_style_delta.rs";
    let of = |cmd: &str| report(&bash(cmd));
    for corrected in [
        format!("echo the {WORD} >> docs/a.md; cat /diagram/CLAUDE.md"),
        format!("echo the {WORD} >> docs/a.md; cat /host-l7r-repo/x.md"),
        format!("python3 - <<'PY'\na = open('CLAUDE.md').read()\nopen('docs/a.md', 'w').write('the {WORD}')\nPY"),
        format!("python3 - <<'PY'\na = open('CLAUDE.md').read()\nopen('research/a.html', 'w').write('the {WORD}')\nPY"),
        format!("git commit -m 'the {WORD} in CLAUDE.md'"),
        format!("echo the {WORD} >> docs/a.md; cat specs/open/features/100-x/request.md"),
    ] {
        assert!(matches!(of(&corrected), Report::Corrected(..)), "{corrected}");
    }
    // ...and whatever kind of text file the program writes beside the rule file it reads
    for written in ["a/x.mk", "Makefile", "docs/a.svg", "a.jinja"] {
        let program = format!("python3 - <<'PY'\na = open('CLAUDE.md').read()\nopen('{written}', 'w').write('the {WORD}')\nPY");
        assert!(matches!(of(&program), Report::Corrected(..)), "{written}");
    }
    for unread in [
        format!("python3 - <<'PY'\nos.mkdir('x'); y = math.log(2)\nopen('CLAUDE.md', 'w').write('the {WORD}')\nPY"),
        format!("cat > {rules} <<'EOF'\nthe {WORD}\nEOF"),
        format!("echo the {WORD} >> CLAUDE.md; cat docs/a.md; git add -A; make quick"),
        format!("echo the {WORD} | tee CLAUDE.md > /tmp/a.txt"),
        format!("python3 - <<'PY'\nopen('{rules}', 'w').write('the {WORD}')\nPY"),
        format!("echo the {WORD} >> /host-l7r-repo/x.md"),
        format!("echo the {WORD} >> tests/hooks/fixtures/a.txt"),
        format!("printf 'the {WORD}' CLAUDE.md"),
    ] {
        assert_eq!(of(&unread), Report::Silent, "{unread}");
    }
    // a rule file's heredoc beside a write to the project: the one held, the other corrected
    let both = format!("cat > {rules} <<'EOF'\nthe {WORD}\nEOF\necho the {WORD} >> docs/a.md");
    let got = updated(&of(&both), "command");
    assert_eq!(
        got,
        Some(both.replace(
            &format!("echo the {WORD}"),
            &format!("echo the {WORD_FIXED}")
        ))
    );
    // a program that names the GM's notes may be writing them, so its words stand, with a notice; a search there draws none
    for (read, write) in [
        ("docs/a.md", "/host-l7r-repo/l7r.md"),
        ("notes/l7r.md", "docs/a.md"),
    ] {
        let program = format!("python3 - <<'PY'\na = open('{read}').read()\nopen('{write}', 'w').write('the {WORD}')\nPY");
        assert!(matches!(of(&program), Report::Warned(_)), "{program}");
    }
    let search = format!(
        "grep -niE 'people|{WORD}' /host-l7r-repo/a.md; grep -n 'x|{WORD}' docs/a.md | cut -c1-9"
    );
    assert_eq!(of(&search), Report::Silent);
    // the GM's writing beside a write to the project is reported, never corrected
    let mixed = format!("echo the {WORD} | tee docs/a.md notes/l7r.md");
    assert!(matches!(of(&mixed), Report::Warned(_)));
}

#[test]
fn a_word_in_a_name_keeps_its_spelling() {
    // Asserts HOUSE_STYLE_CORRECTED.names_kept.
    // Catches a name misspelled for its writer: a file that the command then does not find, a person misnamed.
    let file = concat!("customs-fisheries-catal", "ogue-1883");
    let person = concat!("Neigh", "bour");
    for kept in [
        format!("for k in suo-2560847 {file} ama-04; do ls $k; done; echo hi >> a.md"),
        format!("echo x > the-earliest-remittance-{WORD}-letters"),
        format!("s=s.replace('by \"Mary {person} Parent\", was')"),
        format!("old='\\u201cMary {person} Parent\\u201d'"),
        format!("a real person (Mary\n  {person} Parent), both asked"),
    ] {
        let (cmd, notes, warned) = run(&kept);
        assert_eq!(cmd, kept);
        assert_eq!((notes.len(), warned.len()), (0, 0));
        assert!(matches!(report(&edit("docs/a.md", &kept)), Report::Silent));
        assert_eq!(super::americanize(&kept), kept);
    }
}

#[test]
fn a_word_beside_what_only_looks_like_a_name_is_corrected() {
    // Asserts HOUSE_STYLE_CORRECTED.names_kept.
    // Catches the exemption growing over prose: a hyphenated word of it, a word that opens a sentence, a command's last line.
    let cased = concat!("Col", "our");
    for (typed, fixed) in [
        (format!("{WORD}-to-{WORD}"), "color-to-color"),
        (format!("a 5-{WORD} print"), "a 5-color print"),
        (format!("one--two--{WORD}--three"), "one--two--color--three"),
        (format!("{cased} Prints"), "Color Prints"),
        (format!("The {WORD} Print"), "The color Print"),
        (format!("the {cased} Print"), "the Color Print"),
        (format!("Edo. {cased} Prints"), "Edo. Color Prints"),
        (format!("The {cased} of"), "The Color of"),
        (format!("Chosen {cased}\nEOF"), "Chosen Color\nEOF"),
        (format!("Chosen {cased}\n\nThen"), "Chosen Color\n\nThen"),
    ] {
        assert_eq!(run(&typed).0, fixed);
    }
}

#[test]
fn a_dash_in_a_list_of_punctuation_is_left() {
    // Asserts HOUSE_STYLE_CORRECTED.names_left.
    // Catches a program that no longer finds the dash it looks for, and prose with a dash beside a sign or two left uncorrected.
    let list = format!("pre in ',.?!:;-{EM}(`\"\\'*' else 'word'");
    assert_eq!(run(&list).0, list);
    let prose = format!("echo '**Really?!**{EM}yes' >> a.md");
    assert_eq!(run(&prose).0, "echo '**Really?!** - yes' >> a.md");
}

#[test]
fn a_phrase_in_single_quotes_in_an_argument_is_corrected() {
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    // Catches the hook holding what the delta check then reports: single quotes mark no quotation there either.
    let title = format!("make task-add TITLE=\"the command echo 'the {WORD}' is not read\"");
    assert_eq!(run(&title).0, title.replace(WORD, WORD_FIXED));
}

#[test]
fn a_python_program_is_judged_by_the_path_it_builds() {
    // Asserts HOUSE_STYLE_CORRECTED.rule_files_exempt.
    // Asserts HOUSE_STYLE_CORRECTED.gm_words_reported.
    // Catches a guard test's own British word changed because its program joins the file's name from two parts, and a program that
    // reads a rule file passed for the page it writes.
    let program = |given: &str, file: &str| {
        let write = format!("s.replace('a','a print in {WORD} here')");
        bash(&format!(
            "python3 - <<'E'\n{given}\nopen({file},'w').write({write})\nE"
        ))
    };
    let delta = "h='rust/gate/crates/checks/src/checks/house_style_delta'";
    for exempt in ["h+'/tests.rs'", "h + \".rs\"", "f'{h}/tests.rs'"] {
        assert_eq!(report(&program(delta, exempt)), Report::Silent, "{exempt}");
    }
    let fixed = |e: &Event| updated(&report(e), "command").is_some_and(|c| c.contains(WORD_FIXED));
    assert!(fixed(&program("h='docs/a'", "h+'/tests.rs'")));
    assert!(fixed(&program(
        &format!("{delta}\nh='docs/a'"),
        "h+'/tests.rs'"
    )));
    assert!(fixed(&program(
        "s=open('CLAUDE.md').read(); h='docs/a'",
        "h+'/b.md'"
    )));
    let gm = program("d='specs/open/features/495-x/'", "d+'request.md'");
    assert!(matches!(report(&gm), Report::Warned(_)));
}

// Catches a quote put into a single-quoted word, `'it'\''s'`, read as the shell does not: a `;` of the word taken for a separator,
// and the word's text split into words of its own.
// Asserts HOUSE_STYLE_CORRECTED.names_left.
#[test]
fn a_quote_inside_a_quoted_word_is_masked_as_the_shell_reads_it() {
    assert_eq!(
        super::masked(r"echo 'it'\''s; a' b"),
        r"echo '  '\''    ' b"
    );
    let words = super::command_words(r"sed 'it'\''s x' f");
    assert_eq!(words, ["sed", r"'it'\''s x'", "f"]);
}
