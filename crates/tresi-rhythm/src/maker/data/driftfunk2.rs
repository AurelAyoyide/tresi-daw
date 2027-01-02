//! Le drift funk (Eternxlkz, S3BZS, NUEKI) au moteur unique : les ingrédients de la version 1, mesurés sur huit morceaux.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, forces, groove, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("huit morceaux mesurés, trois projets lus et quatre MIDI de cloche (docs/rythmes/DRIFT-PHONK.md)");
const HEARD: Proof = Proof::Heard("driftfunk 1 validée (docs/rythmes/DRIFT-PHONK.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "driftfunk",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Clap, Tom, Hat, OpenHat, Perc, Cowbell, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Tom, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Cowbell, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(120, 130, 140), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 10,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (1, 8.3), (3, 8.3), (-2, 8.3)],
            glide: (0.15, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: true,
            relay: None,
            calls_on: None,
            calls: &[],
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
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick sur les quatre temps, rarement presque seul sur le 1.
const KICKS: &[Family] = &cross::<20>(
    &[
        (40.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 25)])),
        (30.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 85)])),
        (18.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(19, 40), (26, 40)])),
        (12.0, often(&[0, 16], &[(28, 55), (30, 55)])),
    ],
    &[40.0, 15.0, 15.0, 20.0, 10.0],
);

/// La basse en clave, tenue, ou sur les kicks.
const LINES: &[Line] = &[
    own_line(often(&[0, 3, 6, 10, 16, 19, 22, 26], &[(30, 20)])),
    own_line(often(&[0, 10, 16, 19], &[(30, 70)])),
    own_line(often(&[0, 10, 16, 26], &[(28, 70), (30, 70)])),
    ON_KICKS,
    own_line(sure(&[0, 10])),
];

/// Le clap : la clave du funk, avec ses coups facultatifs, ou deux claps en fin de cellule.
const WAYS: &[(f64, &[u8])] = &[
    (23.1, &[0, 3, 6, 10, 12, 16, 19, 22, 26, 28]),
    (8.5, &[0, 3, 6, 10, 12, 16, 19, 22, 26, 28, 30]),
    (13.0, &[3, 6, 10, 12, 19, 22, 26, 28]),
    (7.0, &[3, 6, 10, 12, 19, 22, 26, 28, 30]),
    (2.2, &[0, 3, 6, 8, 10, 12, 14, 16, 19, 22, 24, 26, 28]),
    (2.2, &[0, 3, 6, 8, 10, 12, 14, 16, 19, 22, 26, 28, 30]),
    (2.2, &[0, 3, 6, 8, 10, 12, 16, 19, 22, 24, 26, 28, 30]),
    (2.2, &[0, 3, 6, 10, 12, 14, 16, 19, 22, 24, 26, 28, 30]),
    (3.2, &[0, 3, 6, 8, 10, 12, 14, 16, 19, 22, 24, 26, 28, 30]),
    (16.3, &[24, 28]),
    (8.8, &[22, 24, 28]),
];

/// La charleston, le plus souvent absente.
const HATS: &[Manner] = &[
    manner(72.0, SILENT, 0.0),
    manner(18.0, often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(31, 35)]), 0.0),
    manner(
        10.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(31, 35)],
        ),
        0.0,
    ),
];

/// La frappe saturée (piste du tom) sur le 1 et le 14, l'ouverte, les petits sons et la cloche.
const COLOURS: &[Colour] = &[
    groove(Tom, 75, &[(30.0, sure(&[0, 16, 30])), (45.0, sure(&[0, 14, 16]))]),
    groove(OpenHat, 12, &[(12.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Perc,
        45,
        &[
            (25.0, often(&[], &[(30, 90), (31, 60)])),
            (20.0, often(&[], &[(7, 70), (23, 70), (29, 45), (31, 45)])),
        ],
    ),
    groove(
        Cowbell,
        100,
        &[
            (40.0, often(&[0, 3, 6, 10, 12, 16, 19, 22, 26, 28], &[(30, 50)])),
            (
                20.0,
                often(
                    &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
                    &[(21, 35), (25, 35)],
                ),
            ),
            (
                20.0,
                often(&[0, 3, 6, 8, 10, 12, 14, 16, 19, 22, 24, 26, 28], &[(30, 50), (31, 50)]),
            ),
            (
                20.0,
                often(&[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30], &[(18, 40), (28, 40)]),
            ),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Tom, [(105, 122), (105, 122), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Cowbell, [(105, 122), (105, 122), (105, 122)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 5.75),
    band(Clap, 0.75, 8.0),
    band(Tom, 0.0, 2.25),
    band(Hat, 0.0, 9.25),
    band(OpenHat, 0.0, 4.75),
    band(Perc, 0.0, 2.75),
    band(Cowbell, 4.75, 9.75),
    band(Bass808, 0.5, 5.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 15.0),
    (Ending::Fill(Clap, &[240, 360]), 15.0),
    (Ending::Kick(&[10, 14]), 23.3),
    (Ending::LowRun(&[14]), 23.3),
    (Ending::Mute(&[Hat], 12), 23.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
