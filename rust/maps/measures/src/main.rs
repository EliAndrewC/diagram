// `karo-maps-measures`: `lib::run` decides, and this prints its reply.

fn main() {
    karo_text::env::started();
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let reply = karo_maps_measures::run(&args);
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
