//! Le jerk récent (LEGION, `JayStacks`, « Rebel » d'`EsDeeKid`) au moteur unique : les ingrédients de la version 4, lus dans sept modèles.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, eighths, forces, groove, manner, often, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Snare, Tambourine, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("sept modèles lus dans des MIDI et trois tutos (docs/rythmes/JERK.md)");
const HEARD: Proof = Proof::Heard("jerk 4 validée (docs/rythmes/JERK.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "jerk",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Tambourine, Tom, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Tambourine, READ),
        sound(Tom, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(130, 150, 155), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 4),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (7, 10.0), (12, 10.0)],
            glide: (0.2, 0.0),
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Snare],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le grave, qui est aussi la 808 : 0, parfois 12, puis 4.
const KICKS: &[Family] = &cross::<4>(
    &[
        (50.0, sure(&[0, 12, 20])),
        (20.0, sure(&[0, 20])),
        (15.0, often(&[0], &[(14, 30), (20, 60)])),
        (15.0, often(&[0, 20], &[(12, 40), (30, 60)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur le 3, ou sur chaque temps (deux tutos).
const WAYS: &[(f64, &[u8])] = &[(70.0, &[8, 24]), (30.0, &[0, 4, 8, 12, 16, 20, 24, 28])];

/// La charleston, souvent absente, toujours douce.
const HATS: &[Manner] = &[
    manner(60.0, SILENT, 0.0),
    manner(20.0, eighths(0), 0.0),
    manner(20.0, bars(&[2, 6, 10, 14], &[]), 0.0),
];

/// La figure de caisse claire, 0, 6, 12 puis 2, 4, 10, l'ouverte de « PHANTOM » et le tambourin.
const COLOURS: &[Colour] = &[
    groove(
        Snare,
        100,
        &[
            (25.0, sure(&[0, 6, 12, 18, 20, 26])),
            (20.0, often(&[0, 6, 12, 18, 20, 26], &[(30, 60)])),
            (20.0, often(&[0, 6, 12, 18, 20, 26], &[(14, 70), (28, 55), (30, 55)])),
            (10.0, often(&[0, 6, 12, 20, 24, 26], &[(18, 40)])),
            (15.0, often(&[0, 6, 12, 20, 26], &[(24, 50), (25, 50)])),
            (10.0, sure(&[0, 6, 14, 20, 26])),
        ],
    ),
    groove(OpenHat, 25, &[(25.0, sure(&[20]))]),
    groove(Tambourine, 25, &[(25.0, sure(&[8, 16, 24]))]),
    groove(Tom, 20, &[(20.0, bars(&[0], &[]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (85, 105)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Tambourine, [(55, 78), (55, 78), (55, 78)]),
    forces(Tom, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 2.5),
    band(Clap, 0.5, 4.75),
    band(Snare, 2.25, 5.25),
    band(Hat, 0.0, 8.75),
    band(OpenHat, 0.0, 1.5),
    band(Tambourine, 0.0, 2.5),
    band(Tom, 0.0, 2.5),
    band(Bass808, 0.25, 2.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[14]), 10.0),
    (Ending::Mute(&[Hat], 12), 10.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Snare), 1.0), (Touch::Less(Hat), 1.0)];
