// A run's words read (moved out of `rustc.rs` for the 1,000-line bar, 477 T281): the commands, and each flag with the command it
// belongs to.

use super::{changed, dependents, kept, lint, only, reaching};

pub(super) const COMMANDS: [&str; 10] = [
    "lint",
    "format",
    "test",
    "test-counters",
    "test-no-counters",
    "hamlet",
    "cover",
    "dead",
    "uncovered",
    // the crates built on the named ones, compiled (477 T281, `dependents.rs`)
    "check",
];

pub(super) fn parse(args: &[String]) -> Option<(&str, Vec<String>, bool)> {
    let cmd = args
        .first()
        .map(String::as_str)
        .filter(|c| COMMANDS.contains(c))?;
    let (mut named, mut flag, mut rest) = (Vec::new(), false, args[1..].iter());
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--check" => flag = true,
            // one value may name several crates, as `make rust-test CRATE="a b"` passes it (461 T32), and must name one
            "--crate" => {
                let each: Vec<String> =
                    rest.next()?.split_whitespace().map(str::to_owned).collect();
                (!each.is_empty()).then_some(())?;
                named.extend(each);
            }
            // the lane's lint fix (468 T73, `lint/fix.rs`) and validation's lint, side by side in one wide slot (468 T225,
            // `lint/wide.rs`): a lint's alone
            "--fix" | lint::wide::FLAG if cmd == "lint" => {}
            // a filtered run is a `test` run's alone (`only.rs`, feature 451 T435): the rest keep results a part would stand in for
            only::FLAG if cmd == "test" => {
                only::words(rest.next()?)?;
            }
            // the correctness tier's crates (`changed.rs`, feature 461 T188), and the landing tier's lint's on its knob (462 T581):
            // a `test` or `lint` run's alone, and names a revision
            changed::FLAG if cmd == "test" || cmd == "lint" => {
                (!rest.next()?.trim().is_empty()).then_some(())?;
            }
            // the crates built on the named ones in their place (477 T281, `dependents.rs`): a `check` run's, and a `test` run's
            // of their tests reaching the change (477 T326)
            dependents::FLAG if cmd == "check" || cmd == "test" => {}
            // a `test` run of the named crates' tests that reach their change (489 T80, `reaching.rs`)
            reaching::FLAG if cmd == "test" => {}
            // a `test` run's where a coverage run over the same crates follows it (489 T61, `kept/part.rs`)
            kept::part::FLAG if cmd == "test" => {}
            _ => return None,
        }
    }
    // a filter with no crate is refused, its message `only::uncrated`'s (feature 451 T435)
    only::uncrated(args).is_none().then_some((cmd, named, flag))
}

// What to do about a red check.
pub(super) fn fix_for(cmd: &str) -> &'static str {
    match cmd {
        "lint" => "fix what clippy names (an exception is `#[expect(lint, reason = \"...\")]`)",
        "format" => "run `make format CRATE=<dir>` (or `FILE=<path>`, one file alone; bare `make format` rewrites every crate); where it names an assert's message on a line of its own, bind the values to locals first so the assert fits one line",
        "test" => "fix the failing test cargo names",
        "cover" => "test the lines llvm-cov names, from the crate's tests; a crate whose build, tests or report failed says its own fix on its line above",
        "dead" => "delete the pub fn it names, or call it",
        "hamlet" => "fix the stage or the spec the driver names above",
        "test-no-counters" => "fix the test whose result hangs on the counters",
        "check" => "a crate you changed, or one built on it, no longer compiles: fix the line the compiler names, in this task (477 T281)",
        _ => "fix the test the counting build fails: a count's assertion, or a result the counters change",
    }
}
