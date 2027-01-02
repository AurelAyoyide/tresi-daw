//! Les places d'une fiche : un décalage, un roulement, un swing ou une fin de phrase ne sort jamais de la mesure, et une
//! boucle garde ses kicks. Chaque cas vient d'un défaut trouvé à la relecture du moteur.

mod essai;

use essai::{SHEET, TEST, loops};
use tresi_rhythm::TrackKey::{Kick, Shaker};
use tresi_rhythm::maker::data;
use tresi_rhythm::maker::dimension::Dimension;
use tresi_rhythm::maker::faults::faults;
use tresi_rhythm::maker::form::Ending;
use tresi_rhythm::maker::gate::refusals;
use tresi_rhythm::maker::grade::{PASS, grade};
use tresi_rhythm::maker::proof::known;
use tresi_rhythm::maker::sheet::{Backbeat, Push, Rolls, Sheet};
use tresi_session::groove::Meter;

fn refused(sheet: &Sheet, why: &str) {
    let found = faults(sheet);
    assert!(found.iter().any(|f| f.contains(why)), "{why} : {found:?}");
}

const SIX_EIGHT: Meter = match Meter::new(6, 8) {
    Ok(meter) => meter,
    Err(_) => panic!("6/8"),
};

const SIX: Sheet = Sheet {
    meter: known(SIX_EIGHT, TEST),
    ..SHEET
};

#[test]
fn a_push_never_crosses_the_next_hit() {
    const CROSSED: &[Push] = &[Push {
        key: Shaker,
        ticks: &[0, 90, -60, 0],
    }];
    const LATE: &[Push] = &[Push {
        key: Shaker,
        ticks: &[0, 0, 90, 0],
    }];
    let crossed = Sheet {
        push: known(CROSSED, TEST),
        ..SHEET
    };
    refused(&crossed, "décalage impossible");
    let swung = Sheet {
        push: known(LATE, TEST),
        swing: known(75, TEST),
        ..SHEET
    };
    refused(&swung, "décalage impossible");
}

/// Un décalage de quelques ticks n'est pas une faute de grille : la note juge la place écrite.
#[test]
fn a_small_push_passes_the_gate() {
    const SMALL: &[Push] = &[Push {
        key: Shaker,
        ticks: &[7, 0, -10, 0],
    }];
    let sheet = Sheet {
        push: known(SMALL, TEST),
        ..SHEET
    };
    let found = refusals(&sheet, &loops(&sheet, 300));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn nothing_starts_after_the_bar() {
    let rolled = Sheet {
        rolls: known(
            Rolls {
                kinds: &[(60, 2, 1.0)],
                starts: &[(14, 1.0)],
                most: 1,
            },
            TEST,
        ),
        ..SIX
    };
    refused(&rolled, "roulement part hors");
    let ended = Sheet {
        endings: known(&[(Ending::Kick(&[14]), 1.0)], TEST),
        ..SIX
    };
    refused(&ended, "fin de phrase sort de la mesure");
    let empty = Sheet {
        endings: known(&[(Ending::Kick(&[]), 1.0)], TEST),
        ..SHEET
    };
    refused(&empty, "fin de phrase");
    let swung = Sheet {
        swing: known(60, TEST),
        ..SIX
    };
    refused(&swung, "swing sur une mesure");
}

/// Un swing de 53 ou 54 % ne tombe pas sur un tick entier : chaque coup prend le plus proche.
#[test]
fn a_light_swing_falls_on_whole_ticks() {
    for swing in [51, 53, 54, 57] {
        let sheet = Sheet {
            swing: known(swing, TEST),
            ..SHEET
        };
        let late = f64::from(swing - 50) / 100.0 * 480.0;
        let all = loops(&sheet, 20);
        for n in all.iter().flat_map(|m| m.rhythm.tracks.iter()).flat_map(|t| &t.1) {
            let offbeat = f64::from(n.start_tick % 480) - 240.0;
            let whole = (0.0..120.0).contains(&offbeat) && (offbeat - late).abs() > 0.5;
            assert!(!whole, "{swing} % : {}", n.start_tick);
        }
    }
}

/// Une famille muette n'excuse pas une boucle qui perd ses kicks au milieu.
#[test]
fn a_loop_that_loses_its_kicks_fails() {
    let all = loops(&SHEET, 60);
    let mut seen = 0;
    for made in all.iter().filter(|m| !m.cells[0].hits(Kick).is_empty()) {
        let mut broken = made.rhythm.clone();
        let (from, to) = (broken.loop_ticks / 4, broken.loop_ticks / 2);
        for (_, notes) in broken.tracks.iter_mut().filter(|t| t.0 == Kick) {
            notes.retain(|n| !(from..to).contains(&n.start_tick));
        }
        let worst = grade(&SHEET, &broken);
        let kick = worst.marks.iter().find(|m| m.dimension == Dimension::Skeleton);
        assert!(kick.is_some_and(|m| m.score < 100.0), "{}", broken.seed);
        assert!(worst.total < made.grade.total.min(PASS), "{}", broken.seed);
        seen += 1;
    }
    assert!(seen > 20);
}

#[test]
fn a_hat_without_a_track_is_refused() {
    let wrong = Sheet {
        hats: data::memphis5::SHEET.hats,
        ..SHEET
    };
    assert!(faults(&wrong).iter().any(|f| f.contains("charleston")));
    let covered = Sheet {
        backbeat: known(
            Backbeat {
                over_kick: false,
                ..SHEET.backbeat.value
            },
            TEST,
        ),
        ..SHEET
    };
    assert!(faults(&covered).iter().any(|f| f.contains("couvre le contretemps")));
}
