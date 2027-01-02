//! La trap 9, validée à l'écoute le 2027-01-02 : ses boucles ne changent plus (`docs/rythmes/TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{generate, parse_code, rhythm_midi};

#[test]
fn trap_9_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "trap-9-1-140-50-0",
            "423aa9057bdcdf56cce6d2c09aff5df62fce3f81eff466b4c9c37b5da3ed69ba",
        ),
        (
            "trap-9-118743-130-20-7",
            "d4625b60ad8e1dbf784f9cca0c5cce2061c50b9b66a4e1011c70f2095bdcd2b2",
        ),
        (
            "trap-9-99-160-90-11",
            "471b2b4ea43fdfe96784658ab0162c9e74f2ed3d6706747390284bed55d9f624",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
