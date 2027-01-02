//! Le crunk (Lil Jon, Crime Mob) au moteur unique : les ingrédients de la version 4, mesurés sur huit instrumentales.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, eighths, forces, groove, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, Snare, Voice};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("huit instrumentales mesurées et des guides (docs/rythmes/RAP-SUD.md)");
const HEARD: Proof = Proof::Heard("crunk 4 validée (docs/rythmes/RAP-SUD.md)");
const GUIDE: Proof = Proof::Read("le contenu d'un kit de crunk et l'héritage de Memphis (docs/rythmes/RAP-SUD.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "crunk",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, Cowbell, Voice, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Cowbell, GUIDE),
        sound(Voice, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(70, 102, 110), READ),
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
            near: true,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (1, 12.5), (3, 12.5)],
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Snare, Hat, Voice],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Les grosses caisses mesurées : 0 et 6, parfois 3 ou 10.
const KICKS: &[Family] = &cross::<8>(
    &[
        (40.0, often(&[0, 6, 16, 22], &[(30, 20)])),
        (25.0, often(&[0, 6, 16, 22, 26], &[(30, 20)])),
        (20.0, often(&[0, 6, 16, 19, 22], &[(30, 20)])),
        (15.0, often(&[0, 6, 10, 16, 22, 26], &[(30, 20)])),
    ],
    &[65.0, 35.0],
);

/// La 808 : sur le kick, ou avec sa propre ligne.
const LINES: &[Line] = &[ON_KICKS, own_line(often(&[0, 6, 16, 22], &[(26, 50), (30, 50)]))];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(87.5, &[4, 12, 20, 28]), (12.5, &[4, 12, 20, 28, 31])];

/// La charleston, surtout sur les contretemps.
const HATS: &[Manner] = &[
    manner(30.0, eighths(0), 0.0),
    manner(30.0, bars(&[0, 4, 8, 12], &[]), 0.0),
    manner(20.0, bars(&[2, 6, 10, 14], &[]), 0.0),
    manner(20.0, SILENT, 0.0),
];

/// Le roulement de caisse claire, la cloche, rare, et la voix « hey ».
const COLOURS: &[Colour] = &[
    groove(
        Snare,
        70,
        &[
            (25.0, bars(&[4, 12], &[])),
            (25.0, sure(&[28, 29, 30, 31])),
            (20.0, sure(&[14, 15, 28, 30, 31])),
        ],
    ),
    groove(
        Cowbell,
        25,
        &[(13.0, bars(&[0, 3, 6, 10], &[])), (12.0, sure(&[0, 6, 16, 22, 28, 30]))],
    ),
    groove(
        Voice,
        45,
        &[
            (25.0, bars(&[], &[(10, 80)])),
            (20.0, often(&[], &[(22, 90), (30, 90)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(85, 105), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(Cowbell, [(85, 105), (85, 105), (85, 105)]),
    forces(Voice, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 4.25),
    band(Clap, 1.5, 3.5),
    band(Snare, 0.0, 3.5),
    band(Hat, 0.0, 8.75),
    band(Cowbell, 0.0, 5.0),
    band(Voice, 0.0, 2.0),
    band(Bass808, 1.75, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 22.5),
    (Ending::Fill(Clap, &[240, 360]), 22.5),
    (Ending::Kick(&[10, 14]), 18.3),
    (Ending::LowRun(&[10, 14]), 18.3),
    (Ending::Mute(&[Hat], 12), 18.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Voice), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
