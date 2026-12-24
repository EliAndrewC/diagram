// A question to the gate that its asker need not wait out: asked in a session of its own, its answer kept in a file.

use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[cfg(any(test, feature = "test-env"))]
use super::in_memory;
use super::{command, hook_query};

// [`ask_gate_built`] by a child of its own session (`setsid`), whose answer is waited for at most `limit`: what it printed, nothing where
// no child could be started, or None where it goes on past the limit. It writes into `into` whole, by a rename at its end, so a later call
// reads that file and never half an answer. The child holds none of the caller's pipes: a hook is over for Claude Code only once every
// holder of its output has closed it.
#[must_use]
pub fn ask_gate_apart(
    dir: &Path,
    script: &Path,
    args: &[&str],
    into: &Path,
    limit: Duration,
) -> Option<String> {
    let mut setsid = command("setsid");
    hook_query(&mut setsid);
    #[cfg(any(test, feature = "test-env"))]
    {
        let s = script.to_string_lossy();
        let all: Vec<&str> = std::iter::once(s.as_ref())
            .chain(args.iter().copied())
            .collect();
        if let Some(said) = in_memory(&command("bash"), dir, &all) {
            return Some(said.out);
        }
    }
    // no `-f`: the child started here is then the one that asks, so its end can be seen
    let asking = setsid
        .args([
            "bash",
            "-c",
            r#"into=$1; shift; bash "$@" > "$into.$$"; mv -f "$into.$$" "$into""#,
            "ask",
        ])
        .arg(into)
        .arg(script)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let Ok(mut child) = crate::spawn::spawn(asking) else {
        return Some(String::new());
    };
    let start = Instant::now();
    while !matches!(child.try_wait(), Ok(Some(_))) {
        if start.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let said = std::fs::read(into).unwrap_or_default();
    Some(
        String::from_utf8_lossy(&said)
            .trim_end_matches('\n')
            .to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::ask_gate_apart;

    // A listing that ends in time is answered; one that does not goes on after the call and leaves its words, whole, in the file.
    #[test]
    fn a_gate_query_apart_is_waited_for_only_to_its_limit_and_goes_on_past_it() {
        let d = crate::testkit::dir("gate-apart");
        let (script, into, go) = (
            d.path().join("gate.sh"),
            d.path().join("kept"),
            d.path().join("go"),
        );
        let ask = |dir: &Path, limit| ask_gate_apart(dir, &script, &["owed", "x y"], &into, limit);
        std::fs::write(&script, "echo \"$L7R_GATE_NO_BUILD $*\"\n").unwrap();
        let long = Duration::from_secs(60);
        assert_eq!(ask(d.path(), long).as_deref(), Some("1 owed x y"));
        assert_eq!(ask(Path::new("/no/such"), long).as_deref(), Some(""));
        std::fs::remove_file(&into).unwrap();
        std::fs::write(&script, "until [ -e go ]; do sleep 0.02; done\necho late\n").unwrap();
        assert_eq!(ask(d.path(), Duration::ZERO), None);
        assert!(!into.exists());
        std::fs::write(&go, "").unwrap();
        let start = std::time::Instant::now();
        while !into.exists() && start.elapsed() < long {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(std::fs::read_to_string(&into).unwrap(), "late\n");
        crate::testkit::launcher(&script, |_| crate::testkit::says(0, "stood in"));
        assert_eq!(ask(d.path(), long).as_deref(), Some("stood in"));
    }
}
