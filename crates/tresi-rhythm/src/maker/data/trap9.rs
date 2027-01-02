//! La trap, pilote du moteur unique. Le numéro 8 reste un code refusé (`fixtures/golden-rhythm.jsonl`) : on passe à 9.
//! Les chiffres viennent de `docs/mesures/FORMES-ET-LIENS.md` ; les choix validés à l'oreille, de la trap 7.

use crate::maker::data::sound;
use crate::maker::data::trap9_drums::{
    BACKBEAT, COLOURS, DENSITY, FORCES, GAPS, HATS, KICKS, LINKS, LOW, PITCH, ROLLS,
};
use crate::maker::form::{Echo, Ending, Form, Touch, form};
use crate::maker::sheet::{Answer, Proof, Rule, Sheet, Skeleton, known};
use crate::note::{Rhythm, TrackKey};
use crate::style::bpm;
use crate::tracks::SEVEN_TRACKS;
use TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};
use tresi_session::groove::Meter;

const fn measured(songs: u32) -> Proof {
    Proof::Measured {
        source: "docs/mesures/FORMES-ET-LIENS.md",
        songs,
    }
}
const TRAP7: Proof = Proof::Heard("trap 7 validée (docs/rythmes/TRAP.md)");

const S: Echo = Echo::Same;
const T: Echo = Echo::Touched;
const E: Echo = Echo::Ending;
/// Les formes des morceaux, avec une vraie fin. La reprise exacte `A B A B` est la plus fréquente d'un des deux kits,
/// mais l'utilisateur refuse les mesures rejouées note pour note : elle n'est pas permise.
const FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 5.0),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 2.0),
    (form("A B A C", [(0, S), (1, S), (0, S), (2, E)]), 2.0),
    (form("A B C B′", [(0, S), (1, S), (2, S), (1, E)]), 1.0),
];

const ANSWER: Answer = Answer {
    kick: 75,
    low: 30,
    calls: 37,
    hats: 40,
    motif: 0,
    keeps_first_bar: 55,
    moving: &[],
};

const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Low, 4.0),
    (Touch::Less(Bass808), 1.5),
    (Touch::Call, 1.0),
    (Touch::Less(Hat), 0.6),
];

const ENDINGS: &[(Ending, f64)] = &[
    (Ending::LowRun(&[10, 14]), 3.0),
    (Ending::LowRun(&[14]), 2.0),
    (Ending::Kick(&[10, 14]), 2.0),
    (Ending::Fill(Snare, &[0, 120, 240]), 2.0),
    (Ending::Fill(Snare, &[240, 300, 360, 420]), 1.0),
    (Ending::Mute(&[Hat], 12), 1.0),
];

/// Vrai si aucune ouverte ne tombe sur le clap.
fn open_off_the_clap(r: &Rhythm) -> bool {
    let claps = r.track(Clap).unwrap_or_default();
    let opens = r.track(OpenHat).unwrap_or_default();
    opens.iter().all(|o| claps.iter().all(|c| c.start_tick != o.start_tick))
}

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "trap",
    version: 9,
    validated_on: Some("2027-01-02"),
    tracks: SEVEN_TRACKS,
    sounds: &[
        sound(Kick, measured(32)),
        sound(Clap, measured(32)),
        sound(Snare, measured(32)),
        sound(Hat, measured(32)),
        sound(OpenHat, measured(32)),
        sound(Perc, measured(32)),
        sound(Bass808, measured(32)),
    ],
    tempo: known(bpm(130, 140, 160), TRAP7),
    meter: known(Meter::FOUR_FOUR, measured(32)),
    swing: known(50, TRAP7),
    push: known(&[], TRAP7),
    density: known(DENSITY, measured(17)),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: GAPS,
            count: (3, 5),
            downbeat: true,
        },
        measured(17),
    ),
    low: known(LOW, measured(17)),
    pitch: known(PITCH, TRAP7),
    backbeat: known(BACKBEAT, measured(32)),
    hats: known(HATS, measured(32)),
    rolls: known(ROLLS, measured(32)),
    colours: known(COLOURS, TRAP7),
    links: known(LINKS, measured(17)),
    forces: known(FORCES, TRAP7),
    forms: known(FORMS, measured(68)),
    answer: known(ANSWER, measured(32)),
    touches: known(TOUCHES, measured(32)),
    endings: known(ENDINGS, measured(32)),
    energy: known(
        (0.7, 1.3),
        Proof::Unverified("aucun kit ne donne l'énergie d'un morceau : le facteur vient des anciens moteurs"),
    ),
    variety: known(
        0.99,
        Proof::Unverified("objectif de qualité choisi, pas une valeur mesurée"),
    ),
    rules: known(
        &[Rule {
            name: "l'ouverte ne tombe jamais sur le clap",
            holds: open_off_the_clap,
        }],
        TRAP7,
    ),
};
