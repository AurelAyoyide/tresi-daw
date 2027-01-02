//! Le gqom de Durban au moteur unique : les ingrédients de la version 4, lus dans un tuto et mesurés sur six morceaux.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, eighths, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Hat, Kick, Shaker, Snare, Tom, Voice};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et six morceaux mesurés (docs/rythmes/AFRIQUE-DU-SUD.md)");
const HEARD: Proof = Proof::Heard("gqom 4 validée (docs/rythmes/AFRIQUE-DU-SUD.md)");
const GUIDE: Proof = Proof::Read("le contenu de trois kits de gqom (docs/rythmes/AFRIQUE-DU-SUD.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "gqom",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, Shaker, Voice, Tom, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, GUIDE),
        sound(Shaker, READ),
        sound(Voice, READ),
        sound(Tom, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(118, 126, 134), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 11),
            downbeat: false,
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
            degrees: &[(0, 80.0), (1, 10.0), (3, 10.0)],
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
            relay: Some(Snare),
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
            moving: &[Snare, Shaker, Voice, Tom],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Les kicks cassés, jamais sur chaque temps.
const KICKS: &[Family] = &cross::<8>(
    &[
        (35.0, often(&[0, 4, 8, 11, 14, 16, 20, 24, 27, 30], &[(31, 20)])),
        (25.0, often(&[0, 4, 8, 11, 14, 21, 24, 27, 30], &[(31, 40)])),
        (20.0, often(&[2, 6, 9, 14, 18, 22, 25, 30], &[(31, 40)])),
        (20.0, often(&[0, 4, 8, 10, 12, 16, 20, 24, 28], &[(19, 60), (31, 60)])),
    ],
    &[60.0, 40.0],
);

/// Le grave long, sous le kick ou à part.
const LINES: &[Line] = &[ON_KICKS, held(3, own_line(bars(&[0, 8, 11, 14], &[])))];

/// Le clap ; quand il se tait, la caisse claire le remplace.
const WAYS: &[(f64, &[u8])] = &[
    (30.0, &[]),
    (20.0, &[8, 11, 14, 24, 27, 30]),
    (15.0, &[12, 28]),
    (12.5, &[4, 7, 10, 20, 23, 26]),
    (12.5, &[4, 7, 10, 20, 23, 26, 30]),
    (10.0, &[4, 12, 20, 28]),
];

/// La charleston, douce, absente plus d'une fois sur deux.
const HATS: &[Manner] = &[
    manner(55.0, SILENT, 0.0),
    manner(30.0, bars(&[2, 6, 10, 14], &[]), 0.0),
    manner(15.0, eighths(0), 0.0),
];

/// La caisse claire, le shaker, la voix et le tom.
const COLOURS: &[Colour] = &[
    groove(Snare, 100, &[(30.0, bars(&[8, 11, 14], &[]))]),
    groove(Shaker, 70, &[(35.0, bars(&[8, 11, 14], &[])), (35.0, [100; 32])]),
    groove(
        Voice,
        65,
        &[
            (35.0, bars(&[2, 6, 10, 14], &[])),
            (30.0, sure(&[2, 10, 14, 18, 22, 26])),
        ],
    ),
    groove(
        Tom,
        70,
        &[
            (30.0, sure(&[8, 11, 14, 24, 25, 27, 30])),
            (25.0, often(&[], &[(24, 90), (25, 90)])),
            (15.0, bars(&[], &[(11, 80), (14, 80)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(105, 122), (105, 122), (105, 122)]),
    forces(Hat, [(55, 78), (55, 78), (35, 55)]),
    forces(Shaker, [(85, 105), (55, 105), (85, 105)]),
    forces(Voice, [(55, 78), (85, 105), (55, 78)]),
    forces(Tom, [(85, 105), (85, 105), (85, 105)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 6.25),
    band(Clap, 0.0, 4.25),
    band(Snare, 0.0, 4.5),
    band(Hat, 0.0, 8.75),
    band(Shaker, 0.0, 16.75),
    band(Voice, 0.0, 5.0),
    band(Tom, 0.0, 4.5),
    band(Bass, 3.5, 6.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 15.0),
    (Ending::Fill(Snare, &[240, 360]), 15.0),
    (Ending::Kick(&[9, 15]), 23.3),
    (Ending::LowRun(&[10, 14]), 23.3),
    (Ending::Mute(&[Hat, Shaker], 12), 23.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Voice), 1.0),
    (Touch::Less(Tom), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
