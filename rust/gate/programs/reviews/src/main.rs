// `l7r-gate-reviews`: the gate's program for the reviews - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_reviews::NAME,
        &l7r_gate_program_reviews::dispatch,
    );
}
