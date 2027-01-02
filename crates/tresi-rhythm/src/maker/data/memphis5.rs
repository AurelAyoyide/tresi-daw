//! Le rap de Memphis des années 90, validé à l'écoute le 2027-01-02. Aucune batterie MIDI complète n'existe dans les sources :
//! les grilles sont lues dans des projets de tutos, et l'histoire sur 8 mesures est déclarée non vérifiée
//! (`docs/rythmes/MEMPHIS.md`, `docs/mesures/FORMES-ET-LIENS.md`).

use crate::maker::data::{band, eighths, family, forces, sound, sure};
use crate::maker::form::{Echo, Ending, Form, Touch, form};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Link, Low, Manner, Pitch, Proof, Rolls, Rule, Sheet,
    Skeleton, known,
};
use crate::note::{Rhythm, TrackKey};
use crate::style::bpm;
use TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat};
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("projets lus dans docs/rythmes/MEMPHIS.md");
const HEARD: Proof = Proof::Heard("memphis 3 validée (docs/rythmes/MEMPHIS.md)");

/// Toutes leurs places sont sûres : `Pj2TSdcG8yc`, `SmgGO_wgh6I`, puis les deux moitiés de `m6lXfuxrU6E`.
const KICKS: &[Family] = &[
    family(sure(&[0, 12, 14, 18, 22, 28])),
    family(sure(&[0, 6, 18, 22])),
    family(sure(&[0, 4, 14, 22, 26, 30])),
    family(sure(&[0, 4, 6, 14, 18, 20, 30])),
];

/// La 808 suit chaque kick et ne joue jamais seule.
const LOW: Low = Low {
    lines: &[Line {
        with: [100; 32],
        alone: [0; 32],
        longest: None,
    }],
    near: false,
    longest: 16,
};

const HATS: &[Manner] = &[
    Manner {
        weight: (60.0, 40.0),
        steps: eighths(0),
        roll: 0.0,
    },
    Manner {
        weight: (40.0, 60.0),
        steps: {
            let mut doubled = eighths(0);
            doubled[13] = 75;
            doubled[19] = 75;
            doubled
        },
        roll: 0.0,
    },
];

const COLOURS: &[Colour] = &[
    Colour::Motif {
        key: Cowbell,
        ways: &[
            (1.0, &[0, 4, 7, 10, 14, 16, 20, 22, 30]),
            (1.0, &[0, 6, 12, 18, 24]),
            // Les deux réponses courtes de la version 4, validées à l'oreille : admises, jamais tirées (poids 0).
            (0.0, &[0, 4, 7, 10, 14, 16, 20, 23, 26]),
            (0.0, &[0, 6, 12, 16, 22, 28]),
        ],
    },
    Colour::Spot {
        key: OpenHat,
        presence: 50,
        places: &[(14, 1.0)],
        figures: &[(2.0, &[1, 3, 5, 7]), (1.0, &[3, 7])],
        avoid: &[Clap],
    },
];

const FORCES: &[Forces] = &[
    forces(Kick, [(108, 122), (105, 120), (105, 120)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Hat, [(90, 105), (85, 100), (60, 80)]),
    forces(OpenHat, [(85, 105), (85, 105), (85, 105)]),
    forces(Cowbell, [(90, 105), (85, 102), (85, 102)]),
    forces(Bass808, [(106, 118), (98, 112), (98, 112)]),
];

const DENSITY: &[Band] = &[
    band(Kick, 1.5, 3.75),
    band(Clap, 0.9, 1.0),
    band(Hat, 6.0, 10.0),
    band(OpenHat, 0.0, 0.5),
    band(Cowbell, 2.0, 5.0),
    band(Bass808, 1.5, 3.75),
];

const S: Echo = Echo::Same;
const T: Echo = Echo::Touched;
const E: Echo = Echo::Ending;
/// Poids 0 : la répétition exacte de la version 3, validée à l'oreille, reste admise mais n'est jamais tirée.
const FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 3.0),
    (form("A A′ A B′", [(0, S), (0, T), (0, S), (1, E)]), 2.0),
    (form("A A′ B B′", [(0, S), (0, T), (1, S), (1, E)]), 2.0),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 2.0),
    (form("A A A A", [(0, S), (0, S), (0, S), (0, S)]), 0.0),
];

const ANSWER: Answer = Answer {
    kick: 80,
    low: 0,
    calls: 0,
    hats: 30,
    motif: 15,
    keeps_first_bar: 50,
    moving: &[],
};

const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 3.0), (Touch::Less(Cowbell), 1.0)];

const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Mute(&[Hat], 8), 2.0),
    (Ending::Mute(&[Hat], 12), 2.0),
    (Ending::Mute(&[Kick, Bass808], 8), 1.0),
    (Ending::Kick(&[6, 10, 14]), 2.0),
];

const LINKS: &[Link] = &[
    Link {
        of: Kick,
        with: Bass808,
        share: (1.0, 1.0),
    },
    Link {
        of: Bass808,
        with: Kick,
        share: (1.0, 1.0),
    },
];

/// Vrai si la cloche sonne dans chaque moitié de la boucle.
fn bell_rings(r: &Rhythm) -> bool {
    let bells = r.track(Cowbell).unwrap_or_default();
    [0, 1]
        .iter()
        .all(|half| bells.iter().any(|b| b.start_tick * 2 / r.loop_ticks == *half))
}

/// Vrai si la charleston ne joue jamais plus serré qu'une double croche.
fn no_burst(r: &Rhythm) -> bool {
    let hats = r.track(Hat).unwrap_or_default();
    hats.windows(2).all(|w| w[1].start_tick - w[0].start_tick >= 120)
}

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "memphis",
    version: 5,
    validated_on: Some("2027-01-02"),
    tracks: &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Cowbell, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(130, 144, 160), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, READ),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 7),
            downbeat: true,
        },
        READ,
    ),
    low: known(LOW, READ),
    pitch: known(
        Pitch {
            degrees: &[(0, 2.0), (1, 1.0), (3, 1.0), (7, 1.0)],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: &[(1.0, &[8, 24])],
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
        Proof::Heard("memphis 1 refusée : ses rafales de charleston « sonnaient trap »"),
    ),
    colours: known(COLOURS, READ),
    links: known(LINKS, READ),
    forces: known(FORCES, HEARD),
    forms: known(
        FORMS,
        Proof::Unverified("aucune batterie Memphis complète sur 8 mesures dans les sources"),
    ),
    answer: known(
        ANSWER,
        Proof::Unverified("un seul projet lu change de kick entre ses deux moitiés (`m6lXfuxrU6E`)"),
    ),
    touches: known(
        TOUCHES,
        Proof::Unverified("un guide dit que la charleston se coupe ; aucun MIDI ne le montre"),
    ),
    endings: known(
        ENDINGS,
        Proof::Unverified("un guide dit que la boucle se coupe toutes les 4 ou 8 mesures ; aucun MIDI ne le montre"),
    ),
    energy: known(
        (0.7, 1.3),
        Proof::Unverified("aucune source ne donne l'énergie d'un morceau"),
    ),
    variety: known(
        0.9,
        Proof::Unverified("objectif choisi : quatre grosses caisses lues bornent la variété"),
    ),
    rules: known(
        &[
            Rule {
                name: "la cloche sonne dans chaque moitié",
                holds: bell_rings,
            },
            Rule {
                name: "aucune rafale de charleston",
                holds: no_burst,
            },
        ],
        HEARD,
    ),
};
