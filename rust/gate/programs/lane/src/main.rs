// `l7r-gate-lane`, the gate's lane verbs: `lib::dispatch` decides and `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_lane::NAME,
        &l7r_gate_program_lane::dispatch,
    );
}
