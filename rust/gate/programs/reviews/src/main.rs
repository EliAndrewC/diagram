// `l7r-gate-reviews`: the gate's program for the reviews (499 T38) - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_reviews::NAME,
        &l7r_gate_program_reviews::dispatch,
    );
}
