// `l7r-maps-tasks`: what the map project asks of its tasks, a program that `.settings/project/tasks.toml` lists - `lib::dispatch` decides;
// `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_tasks::NAME, &l7r_maps_tasks::dispatch);
}
