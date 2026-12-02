//! A RED TEST RUN'S OUTPUT KEPT (feature 469 T15): 469 T02's builder (2026-12-02) could not name the failing test of the red it was
//! filed for - a `make rust-test` whose `test` Phase line said code 101 after 1.7 s - because the run's output went only to the caller's
//! terminal and nothing of it survived. So each red `test` run of a crate, a built binary's (`side.rs`) or a `cargo test`'s
//! (`stepped`), writes one record beside the event logs, in `rust-failed/` as `alive.rs` writes `alive/`: its crate, make target, code
//! and filter, the failing tests' names (libtest's `---- <name> stdout ----` and `test <name> ... FAILED` lines), each panic's lines,
//! then the run's whole output, stdout then stderr. The file is named on the crate's FAILED output (`rust-checks: the red run's output
//! is kept: <path>`) and on its `test` Phase line as `"failed"`; each record written prunes the directory to its newest `KEEP`.
//! Label: the algorithmically easier route - the run's output is already in hand, so no rerun is asked.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use l7r_shared::guards::event_log_hooks::log_path_in;

use super::{alive, shown, Ran, World};

/// The most records the directory keeps, the one just written among them: a GUESS knob. WHY 50: a record is at most `CAP`, so the
/// directory stays under about 12.5 MiB, and 50 reds hold days of builders' runs; the oldest go first.
const KEEP: usize = 50;

/// A record's most bytes of the run's output: a GUESS knob. WHY 256 KiB: libtest prints its failures last, so the output's end is
/// what is kept past it; a red crate's whole output is rarely past a few KiB, a crate's every test line included.
const CAP: usize = 256 * 1024;

/// The lines a panic is kept with: its `panicked at` line and the message lines under it, up to a blank line or the next section.
const PANIC_LINES: usize = 8;

/// The red run `ran` of `manifest` kept: its record written, its path named on `ran`'s stderr and returned; none where it was green
/// or could not be written.
pub(super) fn keep(world: &World, manifest: &Path, ran: &mut Ran) -> Option<PathBuf> {
    if ran.code == 0 {
        return None;
    }
    let log = log_path_in(&world.root, "", world.root.reader());
    let dir = log.parent().unwrap_or(Path::new(".")).join("rust-failed");
    let krate = shown(world, manifest);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = dir.join(format!(
        "{secs}-{}-{}.txt",
        krate.replace('/', "-"),
        std::process::id()
    ));
    let mut text = record(&krate, &world.make, ran.code, &ran.stdout, &ran.stderr);
    if !world.only.is_empty() {
        text.insert_str(0, &format!("filter: {}\n", world.only.join(" ")));
    }
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(&path, text).ok()?;
    alive::prune(&dir, &path, KEEP);
    let _ = writeln!(
        ran.stderr,
        "rust-checks: the red run's output is kept: {}",
        path.display()
    );
    Some(path)
}

/// A red run's record: its head, the failing tests and the panics, then the output, its end kept past `CAP`.
pub(super) fn record(krate: &str, make: &str, code: i32, stdout: &str, stderr: &str) -> String {
    let all = format!("{stdout}{stderr}");
    let mut names: Vec<&str> = Vec::new();
    let mut panics = String::new();
    let lines: Vec<&str> = all.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let name = line
            .strip_prefix("---- ")
            .and_then(|l| l.strip_suffix(" stdout ----"))
            .or_else(|| {
                line.strip_prefix("test ")
                    .and_then(|l| l.strip_suffix(" ... FAILED"))
            });
        if let Some(n) = name.filter(|n| !names.contains(n)) {
            names.push(n);
        }
        if line.contains("' panicked at ") {
            for l in lines[i..]
                .iter()
                .take(PANIC_LINES)
                .take_while(|l| !l.is_empty())
            {
                let _ = writeln!(panics, "{l}");
            }
        }
    }
    let mut text = format!(
        "red test run of {krate} (make {make}, code {code})\nfailing tests: {}\npanics:\n{panics}=== the run's whole output (stdout, then stderr)\n",
        if names.is_empty() { "none named".to_owned() } else { names.join(", ") }
    );
    text.push_str(&tail_bounded(&all, CAP));
    text
}

/// `text`'s last `cap` bytes at most, cut at a character's edge, with a line saying what was left out.
fn tail_bounded(text: &str, cap: usize) -> String {
    if text.len() <= cap {
        return text.to_owned();
    }
    let at = (text.len() - cap..text.len())
        .find(|i| text.is_char_boundary(*i))
        .unwrap_or(text.len());
    format!(
        "... the output's first {at} of {} bytes left out\n{}",
        text.len(),
        &text[at..]
    )
}
