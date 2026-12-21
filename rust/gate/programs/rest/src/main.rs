// `l7r-gate-rest`: the gate's verbs no other area takes (499 T38) - `lib::dispatch` decides; `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_rest::NAME,
        &l7r_gate_program_rest::dispatch,
    );
}
