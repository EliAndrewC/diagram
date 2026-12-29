// `l7r-maps-reviews`: the map project's reviews, a program that `.settings/project/reviews.toml` lists - `lib::dispatch` decides;
// `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(l7r_maps_reviews::NAME, &l7r_maps_reviews::dispatch);
}
