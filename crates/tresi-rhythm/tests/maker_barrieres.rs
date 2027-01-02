//! Les barrières du moteur unique : un style entre par une fiche complète et prouvée, tient sa forme, n'a aucune erreur
//! connue, passe la note et varie assez. Chaque barrière est essayée sur un cas qu'elle doit refuser.

use tresi_rhythm::maker::form::{Echo, Ending, Form, form};
use tresi_rhythm::maker::gate::refusals;
use tresi_rhythm::maker::grade::grade;
use tresi_rhythm::maker::proof::{Proof, known};
use tresi_rhythm::maker::sheet::{Chances, Family, Manner, Sheet, Skeleton, Sound};
use tresi_rhythm::maker::{Made, SHEETS, compose, data};
use tresi_rhythm::{Note, Style, TrackKey, parse_code};

/// Une fiche saine, à abîmer.
const TRAP: Sheet = data::trap9::SHEET;

fn loops(sheet: &Sheet, many: u32) -> Vec<Made> {
    let style = Style::from_prefix(sheet.id).expect("style connu");
    let tempo = sheet.tempo.value.default;
    (0..many)
        .map(|i| {
            let energy = [15, 50, 85][(i % 3) as usize];
            let code = format!(
                "{}-{}-{}-{tempo}-{energy}-{}",
                sheet.id,
                sheet.version,
                i * 7_919 + 1,
                i % 12
            );
            let code = parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}"));
            compose(style, sheet, &code.settings)
        })
        .collect()
}

fn refused(sheet: &Sheet, loops: &[Made], why: &str) {
    let found = refusals(sheet, loops);
    assert!(
        found.iter().any(|r| r.contains(why)),
        "attendu « {why} », trouvé {found:?}"
    );
}

#[test]
fn every_sheet_passes_the_gate() {
    // Une fiche par fil : mille boucles chacune, et il y en aura des dizaines.
    std::thread::scope(|scope| {
        let all: Vec<_> = SHEETS
            .iter()
            .map(|sheet| (sheet, scope.spawn(|| refusals(sheet, &loops(sheet, 1_000)))))
            .collect();
        let found = all
            .into_iter()
            .map(|(sheet, found)| (sheet.id, sheet.version, found.join().expect("fil")));
        let refused: Vec<_> = found.filter(|f| !f.2.is_empty()).collect();
        assert!(refused.is_empty(), "{refused:#?}");
    });
}

#[test]
fn an_instrument_without_a_source_is_refused() {
    const SOUNDS: &[Sound] = &[Sound {
        key: TrackKey::Kick,
        proof: Proof::Unverified("entendu quelque part"),
    }];
    refused(&Sheet { sounds: SOUNDS, ..TRAP }, &[], "kick : instrument sans source");
    refused(&Sheet { sounds: SOUNDS, ..TRAP }, &[], "hat : instrument sans source");
}

#[test]
fn an_undeclared_dimension_is_refused() {
    let silent = Sheet {
        endings: known(TRAP.endings.value, Proof::Unverified("")),
        ..TRAP
    };
    refused(&silent, &[], "fin de phrase : preuve vide");
    let counted = Proof::Measured {
        source: "docs/mesures",
        songs: 0,
    };
    let none = Sheet {
        hats: known(TRAP.hats.value, counted),
        ..TRAP
    };
    refused(&none, &[], "charleston : preuve vide");
}

#[test]
fn an_impossible_value_is_refused() {
    const NO_FORM: &[(Form, f64)] = &[];
    const CONGA: &[(Ending, f64)] = &[(Ending::Mute(&[TrackKey::Conga], 8), 1.0)];
    let p = TRAP.forms.proof;
    refused(
        &Sheet {
            forms: known(NO_FORM, p),
            ..TRAP
        },
        &[],
        "aucune forme",
    );
    refused(
        &Sheet {
            endings: known(CONGA, p),
            ..TRAP
        },
        &[],
        "conga : l'histoire joue une piste absente",
    );
    refused(
        &Sheet {
            swing: known(40, p),
            ..TRAP
        },
        &[],
        "swing",
    );
    refused(
        &Sheet {
            density: known(&[], p),
            ..TRAP
        },
        &[],
        "densité absente",
    );
}

#[test]
fn a_form_that_is_not_held_is_refused() {
    let mut made = loops(&TRAP, 1);
    made[0].cells[2] = made[0].cells[1].clone();
    made[0].form = TRAP.forms.value[0].0;
    refused(&TRAP, &made, "non respectée");
}

#[test]
fn a_known_mistake_is_refused() {
    let mut made = loops(&TRAP, 1);
    for (key, notes) in &mut made[0].rhythm.tracks {
        if *key == TrackKey::Clap {
            let twice: Note = notes[0];
            notes.insert(0, twice);
        }
    }
    refused(&TRAP, &made, "deux coups au tick");
}

#[test]
fn a_grade_under_the_bar_is_refused() {
    let mut made = loops(&TRAP, 1);
    for (key, notes) in &mut made[0].rhythm.tracks {
        if key.is_low() {
            for n in notes.iter_mut() {
                n.midi += 11;
            }
        }
    }
    made[0].grade = grade(&TRAP, &made[0].rhythm);
    refused(&TRAP, &made, "note ");
}

/// Un style qui n'a qu'une grosse caisse, une charleston et une forme joue toujours la même boucle.
#[test]
fn too_little_variety_is_refused() {
    const KICK: Chances = data::steps(&[(0, 100), (12, 100), (20, 100)]);
    const ONE: &[Family] = &[Family {
        weight: 1.0,
        kick: KICK,
        line: 0,
    }];
    const HATS: &[Manner] = &[Manner {
        weight: (1.0, 1.0),
        steps: data::eighths(0),
        roll: 0.0,
    }];
    const SAME: Echo = Echo::Same;
    const FLAT: &[(Form, f64)] = &[(form("A A A A", [(0, SAME), (0, SAME), (0, SAME), (0, SAME)]), 1.0)];
    let p = TRAP.forms.proof;
    let poor = Sheet {
        skeleton: known(
            Skeleton {
                families: ONE,
                gaps: &[],
                count: (3, 3),
                downbeat: true,
            },
            p,
        ),
        hats: known(HATS, p),
        forms: known(FLAT, p),
        colours: known(&[], p),
        ..data::memphis5::SHEET
    };
    let poor = Sheet {
        tracks: &[TrackKey::Kick, TrackKey::Clap, TrackKey::Hat, TrackKey::Bass808],
        ..poor
    };
    let made = loops(&poor, 60);
    refused(&poor, &made, "trop peu de variété");
    refused(&poor, &made, "l'énergie n'ajoute rien");
}
