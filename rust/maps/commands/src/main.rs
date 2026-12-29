// `karo-maps-commands`: the map project's commands, a program that `.settings/project/commands.toml` lists - `lib::dispatch` decides;
// `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_commands::NAME, &karo_maps_commands::dispatch);
}
