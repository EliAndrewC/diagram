// WHOSE BUILD REFUSED (489 T66, T65): in a builder's tree that edited a crate a command only builds on, `scripts/gates/l7r-gate.sh` runs
// develop's kept build of `l7r-rust`, and of `l7r-gate` for a paperwork command, and says so in one line, its commit and the setting
// that runs the tree's own, `L7R_GATE_OWN_BUILD=1`. The choice is made in `scripts/hooks/lib/tool-source.sh` (`tools_beside`,
// `tools_paperwork`). The line stands above all a run prints, so a red repeats it last, where its reader looks.

use crate::Reply;

// The variable the launcher hands its line in.
const KEPT: &str = "L7R_GATE_KEPT";

// The reply of the program's whole run `cli`, the launcher's line read and dropped before it, so no program it starts repeats the line.
pub fn run(cli: impl FnOnce() -> Reply) -> Reply {
    let kept = std::env::var(KEPT).unwrap_or_default();
    std::env::remove_var(KEPT);
    repeated(cli(), &kept)
}

// The run's reply, a refusal's closed by the launcher's line; a green's, and one with no line handed, as it was.
fn repeated(mut reply: Reply, kept: &str) -> Reply {
    if reply.code != 0 && !kept.is_empty() {
        reply.stderr.push_str(kept);
        reply.stderr.push('\n');
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::{repeated, run, Reply, KEPT};

    fn after(code: i32, kept: &str) -> String {
        let reply = Reply {
            stdout: String::new(),
            stderr: "why\n".to_owned(),
            code,
        };
        repeated(reply, kept).stderr
    }

    #[test]
    fn a_refusal_alone_repeats_the_launcher_s_line() {
        assert_eq!(after(1, "kept build"), "why\nkept build\n");
        assert_eq!(after(0, "kept build"), "why\n");
        assert_eq!(after(1, ""), "why\n");
    }

    #[test]
    fn a_run_reads_the_line_and_hands_it_to_no_program_it_starts() {
        std::env::set_var(KEPT, "kept build");
        let reply = run(|| Reply {
            stdout: String::new(),
            stderr: format!("handed on: {}\n", std::env::var(KEPT).is_ok()),
            code: 1,
        });
        assert_eq!(reply.stderr, "handed on: false\nkept build\n");
    }
}
