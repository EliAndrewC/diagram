// A red test run's output, kept. Without it the output goes only to the caller's terminal, and nobody can say afterward which test
// failed. So each red `test` run of a crate, of its built binary (`side.rs`) or of `cargo test` (`stepped`), writes one record beside
// the event logs, in `rust-failed/` as `alive.rs` writes `alive/`: its crate, make target, code and filter, the failing tests' names
// (from libtest's `---- <name> stdout ----` and `test <name> ... FAILED` lines), each panic's lines, then the run's whole output,
// stdout then stderr. The file is named on the crate's FAILED output (`rust-checks: the red run's output is kept: <path>`) and as
// `"failed"` on its `test` Phase line. Each record written prunes the directory to its newest `KEEP`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use karo_text::layout::log_path_in;

use super::{alive, shown, Ran, World};

// The most records the directory keeps, the one just written among them: a GUESS knob. A record is `CAP` of output at most and, before
// it, the failing tests' names and each panic's lines, which are not cut; so 50 usually stay near 12.5 MiB, and they hold days of
// builders' red runs. The oldest go first.
const KEEP: usize = 50;

// The most bytes of the run's output a record keeps: a GUESS knob. libtest prints its failures last, so the output's end is what is
// kept past it. 256 KiB is far past a red crate's usual output, a few KiB.
const CAP: usize = 256 * 1024;

// The most lines a panic is kept with: its `panicked at` line and the message lines under it, up to a blank line.
const PANIC_LINES: usize = 8;

// The red run `ran` of `manifest` kept: its record written, its path named on `ran`'s stderr and returned; none where it was green
// or could not be written.
pub(super) fn keep(world: &World, manifest: &Path, ran: &mut Ran) -> Option<PathBuf> {
    if ran.code == 0 {
        return None;
    }
    let path = written(world, manifest, ran, "")?;
    let _ = writeln!(
        ran.stderr,
        "rust-checks: the red run's output is kept: {}",
        path.display()
    );
    Some(path)
}

// The record of `ran` written, `tag` on the end of its name; its path, none where it could not be written.
pub(super) fn written(world: &World, manifest: &Path, ran: &Ran, tag: &str) -> Option<PathBuf> {
    let log = log_path_in(&world.root, "", world.root.reader());
    let dir = log.parent().unwrap_or(Path::new(".")).join("rust-failed");
    let krate = shown(world, manifest);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = dir.join(format!(
        "{secs}-{}-{}{tag}.txt",
        krate.replace('/', "-"),
        std::process::id()
    ));
    let mut text = record(&krate, &world.make, ran.code, &ran.stdout, &ran.stderr);
    let only = world.only_of(manifest);
    if !only.is_empty() {
        text.insert_str(0, &format!("filter: {}\n", only.join(" ")));
    }
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(&path, text).ok()?;
    alive::prune(&dir, &path, KEEP);
    Some(path)
}

// A red run's record: its head, the failing tests and the panics, then the output, its end kept past `CAP`.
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

// `text`'s last `cap` bytes at most, cut at a character's edge, with a line saying what was left out.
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
