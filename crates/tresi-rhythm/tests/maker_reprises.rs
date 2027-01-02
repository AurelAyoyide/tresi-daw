//! Ce qu'une section garde quand elle répond, revient ou finit : ses charlestons, sa ligne de basse, ses roulements.

mod essai;

use essai::{SHEET, TEST, levels, loops};
use tresi_rhythm::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Shaker};
use tresi_rhythm::maker::data::steps;
use tresi_rhythm::maker::form::{Echo, Ending, Touch, form};
use tresi_rhythm::maker::pattern::STEP;
use tresi_rhythm::maker::proof::known;
use tresi_rhythm::maker::sheet::{Answer, Chances, Colour, Family, Line, Low, Manner, Pitch, Rolls, Sheet, Skeleton};

const EIGHTHS: Chances = tresi_rhythm::maker::data::eighths(0);

/// Une fermée en croches avec des roulements, et une ouverte qui change de places.
const HATS: Sheet = Sheet {
    tracks: &[Kick, Clap, Hat, OpenHat, Shaker, Conga, Bass],
    hats: known(
        &[Manner {
            weight: (1.0, 1.0),
            steps: EIGHTHS,
            roll: 0.7,
        }],
        TEST,
    ),
    rolls: known(
        Rolls {
            kinds: &[(60, 2, 1.0), (80, 4, 1.0)],
            starts: &[(4, 1.0), (12, 1.0)],
            most: 8,
        },
        TEST,
    ),
    colours: known(
        &[Colour::Groove {
            key: OpenHat,
            presence: 100,
            ways: &[(1.0, steps(&[(4, 50), (6, 50), (12, 50), (20, 50), (28, 50), (30, 50)]))],
        }],
        TEST,
    ),
    forces: known(
        &[
            levels(Kick),
            levels(Clap),
            levels(Hat),
            levels(OpenHat),
            levels(Shaker),
            levels(Conga),
            levels(Bass),
        ],
        TEST,
    ),
    touches: known(&[(Touch::Low, 1.0)], TEST),
    endings: known(&[(Ending::Fill(Clap, &[0, 120, 240, 360]), 1.0)], TEST),
    ..SHEET
};

#[test]
fn an_open_hat_mutes_the_closed_one_and_never_cuts_a_roll() {
    for made in loops(&HATS, 300) {
        for cell in &made.cells {
            let rolled = |at: u32| cell.hits(Hat).iter().any(|h| h.force.is_some() && h.at == at);
            for at in (0..32).step_by(2).map(|s| s * STEP) {
                let (closed, open) = (cell.plays(Hat, at), cell.plays(OpenHat, at));
                // Une seule des deux, sauf sous un roulement en triolets qui saute la croche.
                let under = (1..4).any(|back| rolled(at.saturating_sub(back * 80)));
                assert!(closed != open || (!closed && under), "{} : {at}", made.rhythm.seed);
            }
        }
    }
}

/// Deux grosses caisses, chacune avec ses propres notes de basse.
const LINES: [Chances; 2] = [
    steps(&[(0, 100), (8, 40), (14, 40)]),
    steps(&[(0, 100), (10, 40), (22, 40)]),
];
const KICKS: [Chances; 2] = [steps(&[(0, 100), (20, 100)]), steps(&[(0, 100), (12, 100)])];

const fn family(line: usize) -> Family {
    Family {
        weight: 1.0,
        kick: KICKS[line],
        line,
    }
}

const fn line(alone: Chances) -> Line {
    Line {
        with: [100; 32],
        alone,
        longest: None,
    }
}

const TWO: Sheet = Sheet {
    skeleton: known(
        Skeleton {
            families: &[family(0), family(1)],
            gaps: &[],
            count: (2, 2),
            downbeat: true,
        },
        TEST,
    ),
    low: known(
        Low {
            lines: &[line(LINES[0]), line(LINES[1])],
            near: true,
            longest: 4,
        },
        TEST,
    ),
    answer: known(
        Answer {
            kick: 80,
            keeps_first_bar: 0,
            ..SHEET.answer.value
        },
        TEST,
    ),
    forms: known(
        &[(
            form(
                "A B A′ B′",
                [(0, Echo::Same), (1, Echo::Same), (0, Echo::Touched), (1, Echo::Touched)],
            ),
            1.0,
        )],
        TEST,
    ),
    touches: known(&[(Touch::Low, 1.0)], TEST),
    ..SHEET
};

#[test]
fn a_touched_section_keeps_the_bass_line_of_its_own_kick() {
    for made in loops(&TWO, 300) {
        for cell in &made.cells {
            let own = usize::from(cell.plays(Kick, 12 * STEP));
            for h in cell.hits(Bass).iter().filter(|h| !cell.plays(Kick, h.at)) {
                let step = usize::try_from(h.at / STEP).expect("petit");
                assert!(LINES[own][step] > 0, "{} : {step}", made.rhythm.seed);
            }
        }
    }
}

#[test]
fn a_kick_can_turn_without_a_bass() {
    let sheet = Sheet {
        tracks: &[Kick, Clap, OpenHat, Shaker, Conga],
        low: known(
            Low {
                lines: &[],
                ..SHEET.low.value
            },
            TEST,
        ),
        endings: known(&[(Ending::Kick(&[14]), 1.0)], TEST),
        ..SHEET
    };
    let mut turned = 0;
    for made in loops(&sheet, 300) {
        assert!(made.cells.iter().all(|c| c.hits(sheet.low_key()).is_empty()));
        turned += usize::from(made.cells[3].plays(Kick, 30 * STEP) != made.cells[1].plays(Kick, 30 * STEP));
    }
    assert!(turned > 20, "{turned}");
}

/// Une percussion mobile entre ou se tait d'une section à l'autre ; une autre garde sa manière toute la boucle.
#[test]
fn only_a_moving_part_comes_and_goes() {
    let moving = Sheet {
        answer: known(
            Answer {
                moving: &[Conga],
                ..SHEET.answer.value
            },
            TEST,
        ),
        ..SHEET
    };
    let goes = |sheet: &Sheet| {
        let all = loops(sheet, 300);
        let plays = |m: &&tresi_rhythm::maker::Made| {
            let here = m.cells.iter().filter(|c| !c.hits(Conga).is_empty()).count();
            (1..4).contains(&here)
        };
        all.iter().filter(plays).count()
    };
    assert_eq!(goes(&SHEET), 0);
    assert!(goes(&moving) > 60, "{}", goes(&moving));
}

/// La charleston change de hauteur si la fiche le dit, d'une octave au plus, et jamais sinon.
#[test]
fn hats_move_only_when_the_sheet_says_so() {
    let moving = Sheet {
        pitch: known(
            Pitch {
                hats: &[(0, 2.0), (3, 1.0), (-2, 1.0)],
                ..SHEET.pitch.value
            },
            TEST,
        ),
        ..HATS
    };
    let heights = |sheet: &Sheet| -> Vec<i32> {
        let all = loops(sheet, 50);
        let notes = all.iter().flat_map(|m| m.rhythm.track(Hat).unwrap_or_default());
        notes.map(|n| n.midi - 60).collect()
    };
    assert!(heights(&HATS).iter().all(|h| *h == 0));
    let moved = heights(&moving);
    assert!(moved.iter().any(|h| *h != 0) && moved.iter().all(|h| h.abs() <= 12));
}
