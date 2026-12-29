// `karo-gate`: the gate's tools - `lib::cli_os` decides; this prints its reply and exits with its code.

fn main() {
    karo_gate_core::program::started();
    // the arguments as bytes: `log guard` takes them so, and `cli_os` hands the rest on as text
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let reply = karo_gate_core::own_tool::run(|| karo_gate::cli_os(&args));
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
