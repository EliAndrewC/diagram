// `l7r-maps-lane`: what the map project runs beside the lane's builders, a program that `.settings/project/lane.toml` lists -
// `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_lane::NAME, &l7r_maps_lane::dispatch);
}
