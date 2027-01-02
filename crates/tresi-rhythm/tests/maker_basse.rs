//! La basse du moteur unique quand elle a sa propre ligne, sur la fiche d'essai.

mod essai;

use essai::{SHEET, TEST, loops};
use tresi_rhythm::maker::data;
use tresi_rhythm::maker::gate::refusals;
use tresi_rhythm::maker::proof::known;
use tresi_rhythm::maker::sheet::{Line, Low, Pitch, Sheet};

/// /// Une basse swinguée, avec sa propre ligne, glisse encore, et ne joue jamais deux notes à la fois.
#[test]
fn a_swung_bass_keeps_its_glides() {
    const LINES: &[Line] = &[Line {
        with: data::steps(&[(0, 100), (12, 60)]),
        alone: data::steps(&[(3, 100), (6, 100), (10, 70), (16, 100), (19, 100), (22, 100), (27, 70)]),
    }];
    let pitch = Pitch {
        degrees: &[(0, 2.0), (3, 1.0), (7, 1.0)],
        glide: (0.5, 0.0),
    };
    let sheet = Sheet {
        swing: known(60, TEST),
        pitch: known(pitch, TEST),
        low: known(
            Low {
                lines: LINES,
                near: true,
                longest: 8,
            },
            TEST,
        ),
        ..SHEET
    };
    let all = loops(&sheet, 300);
    let found = refusals(&sheet, &all);
    assert!(found.is_empty(), "{found:#?}");
    let (mut glides, mut late) = (0, 0);
    for made in &all {
        let bass = made.rhythm.low();
        glides += bass.iter().filter(|n| n.glide_from.is_some()).count();
        late += bass.iter().filter(|n| n.start_tick % 120 != 0).count();
        for w in bass.windows(2) {
            assert!(w[0].start_tick + w[0].duration_ticks <= w[1].start_tick, "{w:?}");
        }
    }
    assert!(glides > 300 && late > 300, "{glides} glissés, {late} notes retardées");
}
