// The setting that has a tree compile a tool of its own (`KARO_GATE_OWN_BUILD=`, `KARO_GUARD_OWN_BUILD=`), typed in a builder's tree whose
// task has not changed that tool's code. Whether it has is asked of the launchers' own library, `tools_typed_spare` in
// `scripts/hooks/lib/tool-source.sh`, so the hook and the launchers cannot differ. The launchers pass over a setting that no command shows,
// one a script exports.
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::make::POS;
use karo_text::shape::{strip_heredocs, strip_quotes};
use karo_tree_walk::tree::uncommented;

// The way past the refusal, which the launchers read too.
// ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
pub const ESCAPE: &str = "OWN_BUILD_OK";

// At a command's start, or among the words of an `export`; a setting given no value is one taken away.
static TYPED: LazyLock<Regex> = LazyLock::new(|| {
    super::re(&format!(
        r"{POS}(?:export\s+(?:[A-Za-z_]\w*=\S*\s+)*)?KARO_(GATE|GUARD)_OWN_BUILD=[^\s;&|)]"
    ))
});
static MOVED: LazyLock<Regex> = LazyLock::new(|| super::re(&format!(r"{POS}cd\s+([^\s;&|()]+)")));

// The setting the command gives a value, `GATE` or `GUARD`, and the directory it is given in: `here`, or the last `cd` before it.
pub fn typed(cmd: &str, here: &str) -> Option<(String, String)> {
    if !cmd.contains("_OWN_BUILD=") {
        return None;
    }
    let clean = strip_quotes(&uncommented(&strip_heredocs(cmd)));
    let found = TYPED.captures(&clean).ok()??;
    let (at, which) = (found.get(0)?.start(), found.get(1)?.as_str().to_owned());
    let to = MOVED
        .captures_iter(&clean[..at])
        .map_while(Result::ok)
        .last()
        .and_then(|c| c.get(1).map(|d| d.as_str().to_owned()));
    let dir = to.map_or_else(
        || here.to_owned(),
        |d| Path::new(here).join(d).to_string_lossy().into_owned(),
    );
    Some((which, dir))
}

// Whether `dir` stands in a builder's tree that has not changed the code of the tool the setting builds, asked of the library under
// `scripts`' tree. A library that is not there, or holds no such question, refuses nothing.
pub fn spare(scripts: &Path, dir: &str, which: &str) -> bool {
    let tool = if which == "GUARD" {
        "karo-guard"
    } else {
        "typed-gate"
    };
    Command::new("bash")
        .args([
            "-c",
            r#". "$1" && tools_typed_spare "$2" "$3""#,
            "own-build",
        ])
        .arg(scripts.join("scripts/hooks/lib/tool-source.sh"))
        .args([dir, tool])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn refusal(which: &str) -> String {
    let code = if which == "GUARD" {
        "rust/guard but its shared crates"
    } else {
        "rust/gate but its core crate"
    };
    format!("BLOCKED: KARO_{which}_OWN_BUILD compiles this tree's own tool, and this task has not changed the tool's code ({code}).\n\nRun this instead:  the same command without the setting (develop's kept build runs) | make rust-test CRATE=<dir> (a changed library's own tests)\n\nIf this fired on correct work:  {ESCAPE}=\"<reason: 2+ words, 8+ characters>\" before the command.")
}
