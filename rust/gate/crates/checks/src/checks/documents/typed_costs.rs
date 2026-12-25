// No message that the project's own tooling prints states how long a command takes from memory: such a figure goes out of date and
// nothing says so. It asks the run log (`l7r-gate measure gatecost <target>`) or gives none. The pattern is `l7r_base::typed_cost`, which
// `l7r-guard messages check` also asks of the guards' messages as their suites rendered them.
//
// Three kinds of source are read. Of the Makefile, what it prints: what a recipe hands to `echo`, `printf` or make's own `error`,
// `warning` and `info`, and the `##` lines `make help` lists. Of each shell script under `scripts/` and each Rust source under `rust/`,
// its code: a figure of this form stands in code only inside a string. A comment and a recipe's `: "..."` note record what a run once
// cost, which is asked of a session, and pass; so does a test, whose strings are fixtures.

use std::path::Path;

use l7r_base::typed_cost::{stated, FIX};

use super::{files_under, re, read, rel};

// A printing call, up to the end of its line.
const PRINTS: &str = r"(?:(?:^|[\s;(@{])(?:echo|printf)|\$\((?:error|warning|info))\s+(.*)";

// What a printed string holds beside its words: an escape, a quote, the shell's `;` and a line's closing backslash.
const NOT_WORDS: &str = r#"\\n|\\t|\\033\[\d*m|['"\\;]"#;

// A rule's line, as `make help` reads it: the target, and its `##` text where it has one.
const RULE: &str = r"^([A-Za-z_][\w-]*):(?!=)(?:.*?##\s*(.*))?";

// What each rule prints, in order: its name and the words, a rule's printing calls joined, so that a sentence wrapped over two calls is
// read whole. Its help text is a piece of its own.
fn printed(makefile: &str) -> Vec<(String, String)> {
    let (prints, not_words, rule) = (re(PRINTS), re(NOT_WORDS), re(RULE));
    let mut out = vec![("(before any target)".to_owned(), String::new())];
    for line in makefile.lines() {
        if let Ok(Some(c)) = rule.captures(line) {
            let name = c[1].to_owned();
            let help = c.get(2).map_or("", |h| h.as_str());
            out.push((name.clone(), help.to_owned()));
            out.push((name, String::new()));
        }
        let code = line.trim_start().trim_start_matches('@');
        if code.starts_with('#') || code.starts_with(": \"") {
            continue;
        }
        if let (Ok(Some(c)), Some((_, words))) = (prints.captures(line), out.last_mut()) {
            words.push_str(&not_words.replace_all(&c[1], " "));
            words.push(' ');
        }
    }
    out
}

// Where a file's own tests start: a test module with its body in the file, which stands last.
const TESTS: &str = r"(?m)^#\[cfg\(test\)\]\n(?:pub(?:\([a-z]+\))? )?mod \w+ \{";

// Whether a source's strings are a test's.
fn is_test(name: &str) -> bool {
    name.ends_with("tests.rs") || name.contains("/tests/") || name.contains("testkit")
}

// A source's code alone: its comment lines (each opening with `comment`) dropped, a Rust file's own tests cut off, and a string wrapped by
// a closing backslash joined.
fn code(source: &str, comment: &str) -> String {
    let end = match re(TESTS).find(source) {
        Ok(Some(tests)) => tests.start(),
        _ => source.len(),
    };
    let lines: Vec<&str> = source[..end]
        .lines()
        .filter(|l| !l.trim_start().starts_with(comment))
        .collect();
    lines.join("\n").replace("\\\n", " ").replace("\\n", " ")
}

// PROCESS: GUARD_FIRINGS_LOGGED.no_typed_duration
// Each run time typed into a message of the Makefile, the scripts or the Rust tools, with its fix.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let prints = printed(&read(&root.join("Makefile")))
        .into_iter()
        .map(|(target, words)| (format!("Makefile: `{target}`"), words));
    let sources = [("scripts", ".sh", "#"), ("rust", ".rs", "//")]
        .into_iter()
        .flat_map(|(dir, suffix, comment)| {
            files_under(&root.join(dir), suffix)
                .into_iter()
                .map(move |p| (rel(&p, root), p, comment))
        })
        .filter(|(name, ..)| !is_test(name))
        .map(|(name, p, comment)| (name, code(&read(&p), comment)));
    prints
        .chain(sources)
        .flat_map(|(from, words)| stated(&words).into_iter().map(move |s| (from.clone(), s)))
        .map(|(from, said)| format!("{from} prints a typed run time, \"{said}\" - {FIX}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use l7r_base::tempdir::TempDir;

    fn at(name: &str, text: &str) -> Vec<String> {
        let d = TempDir::new("typed-costs");
        crate::checks::tests::put(&d, name, text);
        scan(&d)
    }

    fn problems(makefile: &str) -> Vec<String> {
        at("Makefile", makefile)
    }

    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_run_time_the_makefile_prints_is_named_with_its_target() {
        for (makefile, target, said) in [
            (
                "full:\n\t@printf 'The set rebuilds in ~60 s.\\n'; \\\n\t  true\n",
                "full",
                "rebuilds in ~60 s",
            ),
            // a sentence wrapped over two calls
            (
                "a:\n\t@true\nfull: a\n\t@printf 'The set takes\\n'; \\\n\t  printf 'about 3 min.\\n'\n",
                "full",
                "takes about 3 min",
            ),
            (
                "quick:  ## [checks] the lint, 4.1 s warm\n\t@true\n",
                "quick",
                "4.1 s warm",
            ),
            (
                "X := $(error `make done` (~70 s) first)\n",
                "(before any target)",
                "make done` (~70 s",
            ),
        ] {
            let got = problems(makefile);
            assert_eq!(got.len(), 1, "{got:?}");
            assert!(got[0].contains(&format!("`{target}` prints a typed run time, \"{said}\"")));
            assert!(got[0].ends_with(FIX));
        }
    }

    // It would catch a scan that reads a record as a message, or one target's words into the next's.
    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_comment_a_note_and_a_figure_asked_of_the_log_pass() {
        let makefile = "# printf took 342 s cold\nfull:\n\t@: \"echo WHY: it took 70 s\"; \\\n\t  printf 'median %s s' \"$$cost\"; \\\n\t  echo it takes\nnext:\n\t@echo 5 s ago\n";
        assert_eq!(problems(makefile), Vec::<String>::new());
    }

    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_run_time_in_a_script_s_or_a_tool_s_string_is_named_with_its_file() {
        for (name, text, said) in [
            (
                "scripts/a/b.sh",
                "# WHY: it took 9 s\ncat <<EOF\nThe gate takes 5 min.\nEOF\n",
                "takes 5 min",
            ),
            (
                "rust/x/src/a.rs",
                "// it took 9 s\nconst A: &str = \"the build takes \\\n    14-30 minutes\\n\";\n#[cfg(test)]\nmod tests {\n    const B: &str = \"took 9 s\";\n}\n",
                "takes 14-30 minutes",
            ),
        ] {
            let got = at(name, text);
            assert_eq!(got.len(), 1, "{got:?}");
            assert!(got[0].starts_with(&format!("{name} prints a typed run time, \"{said}\"")));
        }
    }

    // It would catch a fixture read as a message.
    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_test_s_strings_pass() {
        let text = "const A: &str = \"it takes 5 min\";\n";
        for name in [
            "rust/x/src/tests.rs",
            "rust/x/src/a/tests/b.rs",
            "rust/x/src/testkit/b.rs",
        ] {
            assert_eq!(at(name, text), Vec::<String>::new(), "{name}");
        }
    }
}
