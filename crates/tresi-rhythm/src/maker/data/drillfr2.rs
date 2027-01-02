//! La drill française (Gazo, Freeze Corleone) au moteur unique : la fiche de la version 1, lue dans quatre projets.

use crate::maker::data::{band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre projets lus (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("drillfr 1 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "drillfr",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(136, 142, 148), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 6),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (8, 8.3)],
            glide: (0.2, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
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
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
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
/// Le kick de la version validée, ses coups tirés un par un.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0], &[(10, 15), (20, 50), (24, 30), (26, 50), (28, 30)]),
    line: 0,
}];

/// La 808 suit les accords et glisse peu.
const LINES: &[Line] = &[own_line(often(
    &[0],
    &[(10, 25), (20, 45), (24, 25), (26, 45), (28, 25)],
))];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(51.6, &[8, 30]), (48.4, &[8, 26, 30])];

/// La charleston, plus régulière, avec des petits coups à contretemps.
const HATS: &[Manner] = &[manner(
    100.0,
    bars(&[0, 3, 6, 14], &[(2, 15), (5, 15), (8, 55), (10, 40), (11, 55)]),
    0.6,
)];

/// Les petits sons, rares.
const COLOURS: &[Colour] = &[groove(Perc, 72, &[(60.0, often(&[], &[(11, 25), (22, 35), (27, 35)]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (35, 55)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 3.75),
    band(Snare, 0.75, 2.25),
    band(Hat, 4.75, 9.5),
    band(Perc, 0.0, 2.0),
    band(Bass808, 0.25, 3.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12]), 33.3),
    (Ending::LowRun(&[14]), 33.3),
    (Ending::Mute(&[Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
