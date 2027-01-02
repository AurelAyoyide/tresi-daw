//! Le bouyon de la Dominique au moteur unique : la fiche de la version 1, mesurée dans dix MIDI et lue dans trois tutos.

use crate::maker::data::{band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Cowbell, Hat, Kick, OpenHat, Rim, Snare, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("dix MIDI mesurés et trois tutos lus (docs/rythmes/SOCA.md)");
const HEARD: Proof = Proof::Heard("bouyon 1 validée (docs/rythmes/SOCA.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "bouyon",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Tom, Hat, Cowbell, OpenHat, Rim, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Tom, READ),
        sound(Hat, READ),
        sound(Cowbell, READ),
        sound(OpenHat, READ),
        sound(Rim, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(145, 160, 170), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 8),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 80.0), (5, 10.0), (7, 10.0)],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: false,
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
            kick: 0,
            low: 40,
            calls: 0,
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
/// Le kick sur chaque temps.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 4, 8, 12], &[]),
    line: 0,
}];

/// La basse des MIDI.
const LINES: &[Line] = &[own_line(often(
    &[0, 4, 8, 12, 16, 20, 24, 28],
    &[(14, 35), (30, 30), (31, 30)],
))];

/// La caisse claire : 3 et 10.
const WAYS: &[(f64, &[u8])] = &[
    (21.1, &[3, 10, 19, 26]),
    (13.5, &[1, 3, 10, 19, 26]),
    (8.2, &[3, 10, 15, 19, 26]),
    (7.0, &[3, 10, 14, 19, 26]),
    (7.0, &[3, 10, 19, 26, 31]),
    (6.9, &[3, 10, 19, 26, 30]),
    (6.8, &[3, 10, 17, 19, 26]),
    (5.5, &[3, 10, 19, 26, 30, 31]),
    (4.5, &[1, 3, 10, 15, 19, 26]),
    (4.3, &[1, 3, 10, 19, 26, 30, 31]),
    (4.0, &[1, 3, 10, 19, 26, 30]),
    (3.8, &[1, 3, 10, 14, 19, 26]),
    (3.8, &[1, 3, 10, 17, 19, 26]),
    (3.7, &[1, 3, 10, 19, 26, 31]),
];

/// La charleston.
const HATS: &[Manner] = &[manner(100.0, bars(&[0, 3, 8, 11], &[(15, 35)]), 0.0)];

/// Les toms sur 6 et 14, la cloche, l'ouverte et le rim, rare.
const COLOURS: &[Colour] = &[
    groove(Tom, 100, &[(100.0, bars(&[6, 14], &[]))]),
    groove(
        Cowbell,
        71,
        &[(70.0, bars(&[], &[(0, 85), (3, 85), (8, 85), (10, 45), (15, 45)]))],
    ),
    groove(OpenHat, 55, &[(50.0, bars(&[], &[(14, 60)]))]),
    groove(Rim, 89, &[(60.0, often(&[], &[(23, 30), (29, 30)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(85, 105), (105, 122), (105, 122)]),
    forces(Tom, [(85, 105), (105, 122), (85, 105)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Cowbell, [(55, 78), (55, 78), (55, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Rim, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Snare, 1.75, 5.75),
    band(Tom, 1.5, 2.75),
    band(Hat, 3.75, 5.75),
    band(Cowbell, 0.0, 5.5),
    band(OpenHat, 0.0, 1.75),
    band(Rim, 0.0, 1.75),
    band(Bass, 3.75, 6.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[12]), 6.7),
    (Ending::LowRun(&[10, 14]), 6.7),
    (Ending::Mute(&[Hat, OpenHat], 12), 6.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
