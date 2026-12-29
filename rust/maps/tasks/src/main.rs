// `karo-maps-tasks`: what the map project asks of its tasks, a program that `.settings/project/tasks.toml` lists - `lib::dispatch` decides;
// `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(karo_maps_tasks::NAME, &karo_maps_tasks::dispatch);
}
