// `l7r-rust`: the `rust` verb of `l7r-gate` alone (feature 449 T93) - `scripts/gates/l7r-gate.sh rust <cmd> ...` runs this with the
// words after `rust`, its reply the same as `l7r-gate rust <cmd> ...`.

use l7r_gate_rustc::own_tool;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // read and dropped before the checks run, so no program they start repeats it
    let kept = std::env::var(own_tool::KEPT).unwrap_or_default();
    std::env::remove_var(own_tool::KEPT);
    let reply = own_tool::repeated(l7r_gate_rustc::rustc::cli(&args), &kept);
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
