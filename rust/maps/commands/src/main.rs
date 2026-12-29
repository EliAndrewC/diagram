// `l7r-maps-commands`: the map project's commands, a program that `.settings/project/commands.toml` lists - `lib::dispatch` decides;
// `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_commands::NAME, &l7r_maps_commands::dispatch);
}
