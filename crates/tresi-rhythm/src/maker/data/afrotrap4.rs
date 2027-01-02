//! L'afro trap (MHD) au moteur unique : la fiche de la version 3, lue dans quatre projets.

use crate::maker::data::{SILENT, band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre projets lus, basse comprise (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("afrotrap 3 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrotrap",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Shaker, Perc, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Shaker, READ),
        sound(Perc, READ),
        sound(Hat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(95, 122, 130), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (-2, 10.0)],
            glide: (0.1, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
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
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 40,
            low: 40,
            calls: 0,
            hats: 0,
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
/// Le kick sur chaque temps.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(27, 20), (30, 20)]),
    line: 0,
}];

/// La 808, rare et longue.
const LINES: &[Line] = &[own_line(often(&[0], &[(6, 30), (16, 50), (24, 25)]))];

/// Le clap sur la clave : 3, 6, 10, 12.
const WAYS: &[(f64, &[u8])] = &[
    (15.4, &[3, 6, 10, 12, 19, 22, 26, 28]),
    (12.3, &[0, 3, 6, 10, 12, 19, 22, 26, 28]),
    (12.0, &[3, 6, 10, 12, 16, 19, 22, 26, 28]),
    (10.8, &[0, 3, 6, 10, 12, 16, 19, 22, 26, 28]),
    (7.8, &[3, 6, 12, 19, 22, 26, 28]),
    (6.3, &[3, 6, 12, 16, 19, 22, 26, 28]),
    (5.6, &[0, 3, 6, 10, 12, 19, 22, 26, 28, 30]),
    (5.3, &[0, 3, 6, 12, 19, 22, 26, 28]),
    (4.8, &[3, 6, 10, 12, 16, 19, 22, 26, 28, 30]),
    (4.6, &[3, 6, 10, 12, 19, 22, 26, 28, 30]),
    (4.6, &[0, 3, 6, 12, 16, 19, 22, 26, 28]),
    (4.1, &[0, 3, 6, 10, 12, 16, 19, 22, 26, 28, 30]),
    (3.2, &[3, 6, 10, 19, 22, 26, 28]),
    (3.1, &[3, 6, 10, 12, 16, 19, 22, 28]),
];

/// La charleston en croches, sans roulement.
const HATS: &[Manner] = &[
    manner(60.0, bars(&[0, 4, 8, 12], &[(2, 85), (6, 85), (10, 85), (14, 85)]), 0.0),
    manner(40.0, SILENT, 0.0),
];

/// Le shaker et le bambou sur les contretemps.
const COLOURS: &[Colour] = &[
    groove(
        Shaker,
        100,
        &[(100.0, bars(&[2, 6, 10, 14], &[(3, 85), (7, 85), (11, 85), (15, 85)]))],
    ),
    groove(
        Perc,
        70,
        &[(70.0, bars(&[2, 6, 10, 14], &[(3, 12), (7, 12), (11, 12), (15, 12)]))],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(85, 105), (105, 122), (105, 122)]),
    forces(Shaker, [(35, 55), (55, 78), (35, 55)]),
    forces(Perc, [(35, 55), (35, 55), (35, 55)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.75, 5.75),
    band(Clap, 1.75, 7.0),
    band(Shaker, 4.75, 8.75),
    band(Perc, 0.0, 6.75),
    band(Hat, 0.0, 8.75),
    band(Bass808, 0.25, 2.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[11]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker, Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
