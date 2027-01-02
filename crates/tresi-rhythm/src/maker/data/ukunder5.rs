//! Le rap UK underground (`EsDeeKid`, Fakemink) au moteur unique : les façons de faire de la version 4, validée à l'écoute le
//! 2027-01-01, lues dans onze partitions et quatre tutos (`docs/rythmes/UK-UNDERGROUND.md`). Aucun morceau n'est rejoué.

use crate::maker::data::sound;
use crate::maker::data::ukunder5_drums::{COLOURS, DENSITY, FORCES, HATS, KICKS, LINES};
use crate::maker::form::{Echo, Ending, Form, Touch, form};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Snare, Stomp, Triangle, Voice};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("onze partitions de « Rebel » et quatre tutos (docs/rythmes/UK-UNDERGROUND.md)");
const HEARD: Proof = Proof::Heard("ukunder 4 validée (docs/rythmes/UK-UNDERGROUND.md)");

const S: Echo = Echo::Same;
const T: Echo = Echo::Touched;
const E: Echo = Echo::Ending;
const FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 3.0),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 2.0),
    (form("A A′ B B′", [(0, S), (0, T), (1, S), (1, E)]), 2.0),
    (form("A B A C", [(0, S), (1, S), (0, S), (2, E)]), 2.0),
];

const ANSWER: Answer = Answer {
    kick: 50,
    low: 50,
    calls: 0,
    hats: 30,
    motif: 70,
    keeps_first_bar: 40,
    moving: &[],
};

const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 2.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Bass808), 1.0),
    (Touch::Low, 1.0),
];

/// Les roulements des partitions (« 4 Raws », « Prague »), ou la levée de 808.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 80, 160, 240, 320, 400]), 1.5),
    (Ending::Fill(Snare, &[240, 320, 400]), 1.5),
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 1.0),
    (Ending::LowRun(&[14]), 3.0),
];

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "ukunder",
    version: 5,
    validated_on: None,
    tracks: &[
        Kick, Clap, Snare, Hat, OpenHat, Stomp, Voice, Triangle, Cowbell, Bass808,
    ],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Stomp, READ),
        sound(Voice, READ),
        sound(Triangle, READ),
        sound(Cowbell, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(135, 140, 195), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, READ),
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
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 4.0), (1, 1.0), (-2, 1.0)],
            glide: (0.1, 0.0),
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: &[(1.0, &[8, 24])],
            over_kick: false,
            calls_on: None,
            calls: &[],
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(80, 2, 2.0), (80, 4, 1.0)],
            starts: &[(12, 1.0)],
            most: 4,
        },
        Proof::Unverified("les triolets sont dans les partitions, leur nombre et leur place sont choisis"),
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(
        FORMS,
        Proof::Unverified("les partitions font 8 mesures, mais leur forme n'a pas été comptée"),
    ),
    answer: known(
        ANSWER,
        Proof::Unverified("la part des pistes qui changent n'a pas été comptée dans les partitions"),
    ),
    touches: known(
        TOUCHES,
        Proof::Unverified("les retouches n'ont pas été comptées dans les partitions"),
    ),
    endings: known(
        ENDINGS,
        Proof::Unverified("les roulements et la levée sont lus ; la version 4 finit sans rien six fois sur dix"),
    ),
    energy: known(
        (0.7, 1.3),
        Proof::Unverified("aucune source ne donne l'énergie d'un morceau"),
    ),
    variety: known(
        0.95,
        Proof::Unverified("objectif de qualité choisi, pas une valeur mesurée"),
    ),
    rules: known(&[], HEARD),
};
