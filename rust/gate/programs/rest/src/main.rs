// `l7r-gate-rest`: `lib::dispatch` decides, and `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_rest::NAME,
        &l7r_gate_program_rest::dispatch,
    );
}
