// `l7r-maps-measures`: `lib::run` decides, and this prints its reply.

fn main() {
    l7r_text::env::started();
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let reply = l7r_maps_measures::run(&args);
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
