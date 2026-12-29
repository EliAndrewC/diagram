// `l7r-maps-guards`: the map project's guards on Claude Code's tool calls, a program that `.settings/project/guards.toml` lists -
// `lib::answer` decides; this prints its reply and exits with its code.

fn main() {
    l7r_text::env::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let reply = l7r_maps_guards::answer(&args, &mut std::io::stdin());
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}
