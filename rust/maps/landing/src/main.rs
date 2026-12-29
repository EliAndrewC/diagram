// `l7r-maps-landing`: what a landing asks of the map project, a program that `.settings/project/landing.toml` lists - `lib::dispatch`
// decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_landing::NAME, &l7r_maps_landing::dispatch);
}
