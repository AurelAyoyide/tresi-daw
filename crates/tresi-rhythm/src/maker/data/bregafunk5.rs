//! Le brega funk de Recife au moteur unique : les ingrédients de la version 4, lus dans neuf modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, cross, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu, trois bases et cinq morceaux mesurés (docs/rythmes/FUNK-BRESILIEN.md)");
const HEARD: Proof = Proof::Heard("bregafunk 4 validée (docs/rythmes/FUNK-BRESILIEN.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "bregafunk",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(160, 170, 188), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (7, 10.0)],
            glide: (0.15, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: true,
            calls_on: None,
            calls: &[],
            relay: None,
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[],
            starts: &[],
            most: 0,
        },
        READ,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::SPARE_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 82,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Clap],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick sur 0 et 8, et ses montées.
const KICKS: &[Family] = &cross::<6>(
    &[
        (20.0, often(&[0, 8, 16, 24, 26, 28], &[(30, 60)])),
        (20.0, often(&[0, 8, 16, 24], &[(12, 85), (28, 50)])),
        (15.0, bars(&[0, 8], &[(4, 45)])),
        (
            15.0,
            often(&[0, 8, 16, 24], &[(4, 40), (6, 40), (20, 50), (22, 50), (28, 50)]),
        ),
        (15.0, sure(&[0, 8, 16, 24, 28])),
        (15.0, sure(&[0, 8, 16, 24, 30])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire : « 6 et 12 », ou « 4 et 8 ».
const WAYS: &[(f64, &[u8])] = &[
    (25.7, &[6, 12, 22, 28]),
    (20.0, &[6, 12, 16, 18, 24, 26]),
    (10.5, &[6, 12, 16, 22, 28]),
    (8.3, &[6, 12, 18, 22, 24, 28]),
    (8.0, &[4, 8, 10, 20, 24, 28]),
    (7.0, &[4, 8, 14, 20, 24, 30]),
    (6.7, &[6, 12, 22, 24, 28]),
    (2.7, &[4, 6, 12, 20, 22, 28, 30]),
    (2.2, &[4, 6, 12, 20, 22, 28]),
    (2.2, &[4, 6, 12, 22, 28, 30]),
    (1.8, &[4, 6, 12, 22, 28]),
    (1.8, &[6, 12, 20, 22, 28, 30]),
];

/// Le coup aigu, rare.
const HATS: &[Manner] = &[manner(70.0, SILENT, 0.0), manner(30.0, sure(&[0, 16, 24]), 0.0)];

/// Le clap, qui double la caisse par endroits.
const COLOURS: &[Colour] = &[groove(Clap, 50, &[(30.0, bars(&[12], &[])), (20.0, sure(&[20, 28]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 4.75),
    band(Snare, 1.75, 4.5),
    band(Clap, 0.0, 1.75),
    band(Hat, 0.0, 2.5),
    band(Bass808, 1.75, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[10, 14]), 10.0),
    (Ending::Mute(&[Hat], 12), 10.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Bass808), 1.0)];
