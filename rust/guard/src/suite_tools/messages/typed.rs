// A message that types a run time is refused by `messages check`, read by the one pattern of `karo_base::typed_cost`.

use super::Message;

// A message that states a run time from memory is refused before its review is asked, whatever its verdict: the figure cut is a new
// wording. None where it states none.
// PROCESS: GUARD_FIRINGS_LOGGED.no_typed_duration
pub(super) fn typed(key: &str, m: &Message) -> Option<String> {
    let said = karo_base::typed_cost::stated(&m.text);
    (!said.is_empty()).then(|| {
        format!(
            "GUARD MESSAGE TYPES A RUN TIME: {} {}, key {key}: \"{}\"\n  fix: {}\n",
            m.guard,
            m.kind,
            said.join("\", \""),
            karo_base::typed_cost::FIX
        )
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{put, run};
    use karo_os::tempdir::TempDir;

    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_message_that_types_a_run_time_fails_whatever_its_verdict() {
        let _none = karo_os::testkit::git::elsewhere();
        let d = TempDir::new("messages-typed");
        let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
        let (cs, rs) = (
            c.to_string_lossy().into_owned(),
            rec.to_string_lossy().into_owned(),
        );
        let says = |text: &str| put(&c, "s.jsonl", &[("g-hooks", "notice", text.to_owned())]);
        // a figure the run log gave passes on its verdict
        says("the last `make done` finished 0s ago: green (47s)");
        assert_eq!(run(&["baseline", &cs, &rs, "before"]).code, 0);
        assert_eq!(run(&["check", &cs, &rs]).code, 0);
        std::fs::remove_file(&rec).unwrap();
        says("run it once: `make done` (~70 s with scope locked)");
        assert_eq!(run(&["baseline", &cs, &rs, "before"]).code, 0);
        let typed = run(&["check", &cs, &rs]);
        assert_eq!(typed.code, 1);
        assert!(
            typed
                .stderr
                .contains("GUARD MESSAGE TYPES A RUN TIME: g-hooks notice, key ")
                && typed.stderr.contains("\"make done` (~70 s\"")
                && typed.stderr.contains("gatecost <target>")
                && typed.stderr.contains("1 of 1 wordings"),
            "{}",
            typed.stderr
        );
    }
}
