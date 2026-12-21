// `l7r-gate-lane`: the gate's lane verbs (499 T38) - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_lane::NAME,
        &l7r_gate_program_lane::dispatch,
    );
}
