//! La phonk sombre (`$uicideboy$`) au moteur unique : les ingrédients de la version 4, lus dans trois MIDI et deux tutos.

use crate::maker::data::{ON_KICKS, band, cross, eighths, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois MIDI et deux tutos (docs/rythmes/MEMPHIS.md)");
const HEARD: Proof = Proof::Heard("phonk 4 validée (docs/rythmes/MEMPHIS.md)");
const GUIDE: Proof = Proof::Read("le reste du genre, hors des cinq sources (docs/rythmes/MEMPHIS.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "phonk",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, GUIDE),
        sound(Cowbell, GUIDE),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(104, 112, 140), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 7),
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
            degrees: &[(0, 70.0), (1, 10.0), (3, 10.0), (7, 10.0)],
            glide: (0.1, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: false,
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
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Les cinq grosses caisses lues.
const KICKS: &[Family] = &cross::<5>(
    &[
        (20.0, sure(&[0, 6, 12, 20])),
        (20.0, sure(&[0, 10, 12, 20, 26, 28])),
        (20.0, sure(&[0, 2, 4, 6, 12, 20, 28])),
        (20.0, sure(&[0, 6, 12, 16, 26, 30])),
        (20.0, sure(&[0, 6, 12, 18, 20])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap, seul sur le 3.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[8, 24])];

/// Des croches, avec les doubles croches lues dans les MIDI.
const HATS: &[Manner] = &[
    manner(30.0, eighths(0), 0.0),
    manner(
        25.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(13, 90), (15, 90), (21, 90), (23, 90), (29, 90), (31, 90)],
        ),
        0.0,
    ),
    manner(
        25.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(29, 80)],
        ),
        0.0,
    ),
    manner(
        20.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(21, 90), (23, 90)],
        ),
        0.0,
    ),
];

/// L'ouverte, un accent, et la cloche, rare : les cinq sources n'en ont pas, le reste du genre oui.
const COLOURS: &[Colour] = &[
    groove(OpenHat, 40, &[(25.0, sure(&[30])), (15.0, sure(&[6]))]),
    groove(
        Cowbell,
        20,
        &[
            (10.0, sure(&[0, 6, 12, 18, 24])),
            (10.0, sure(&[0, 4, 7, 16, 20, 22, 30])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Cowbell, [(85, 105), (85, 105), (85, 105)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 4.25),
    band(Clap, 0.5, 1.75),
    band(Hat, 6.25, 10.5),
    band(OpenHat, 0.0, 1.5),
    band(Cowbell, 0.0, 4.5),
    band(Bass808, 1.75, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10, 12, 14]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Cowbell), 1.0),
];
