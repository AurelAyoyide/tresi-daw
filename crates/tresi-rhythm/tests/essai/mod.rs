//! Une fiche d'essai loin de la trap ; ce n'est pas un style.

use TrackKey::{Bass, Clap, Conga, Kick, OpenHat, Shaker};
use tresi_rhythm::maker::form::{Ending, Touch};
use tresi_rhythm::maker::proof::{Proof, known};
use tresi_rhythm::maker::sheet::{
    Answer, Backbeat, Band, Chances, Colour, Family, Forces, Line, Low, Rolls, Sheet, Skeleton, Sound,
};
use tresi_rhythm::maker::{Made, compose, data};
use tresi_rhythm::{Style, TrackKey, parse_code};

pub const TEST: Proof = Proof::Heard("fiche d'essai");
const BEATS: Chances = data::steps(&[
    (0, 100),
    (4, 100),
    (8, 100),
    (12, 100),
    (16, 100),
    (20, 100),
    (24, 100),
    (28, 100),
    (30, 30),
]);
const OFFBEATS: Chances = data::steps(&[
    (2, 100),
    (6, 100),
    (10, 100),
    (14, 100),
    (18, 100),
    (22, 100),
    (26, 100),
    (30, 100),
]);

const fn sound(key: TrackKey) -> Sound {
    Sound { key, proof: TEST }
}

pub const fn levels(key: TrackKey) -> Forces {
    Forces {
        key,
        levels: [(100, 120), (90, 110), (70, 90)],
    }
}

const fn band(key: TrackKey, least: f64, most: f64) -> Band {
    Band {
        key,
        hits: (least, most),
    }
}

pub const SHEET: Sheet = Sheet {
    tracks: &[Kick, Clap, OpenHat, Shaker, Conga, Bass],
    sounds: &[
        sound(Kick),
        sound(Clap),
        sound(OpenHat),
        sound(Shaker),
        sound(Conga),
        sound(Bass),
    ],
    density: known(
        &[
            band(Kick, 0.0, 5.0),
            band(Clap, 1.5, 2.5),
            band(OpenHat, 3.0, 4.0),
            band(Shaker, 8.0, 16.0),
            band(Conga, 0.0, 6.0),
            band(Bass, 0.5, 5.0),
        ],
        TEST,
    ),
    skeleton: known(
        Skeleton {
            families: &[
                Family {
                    weight: 3.0,
                    kick: BEATS,
                    line: 0,
                },
                Family {
                    weight: 1.0,
                    kick: [0; 32],
                    line: 0,
                },
            ],
            gaps: &[],
            count: (8, 9),
            downbeat: true,
        },
        TEST,
    ),
    low: known(
        Low {
            lines: &[Line {
                with: [100; 32],
                alone: data::steps(&[(0, 100), (8, 50), (14, 50), (22, 50)]),
                longest: None,
            }],
            near: false,
            longest: 4,
        },
        TEST,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: &[(1.0, &[4, 12, 20, 28]), (1.0, &[4, 12, 20, 28, 31])],
            over_kick: true,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        TEST,
    ),
    hats: known(&[], TEST),
    rolls: known(
        Rolls {
            kinds: &[],
            starts: &[],
            most: 0,
        },
        TEST,
    ),
    colours: known(
        &[
            Colour::Groove {
                key: OpenHat,
                presence: 100,
                ways: &[(1.0, OFFBEATS)],
            },
            Colour::Groove {
                key: Shaker,
                presence: 100,
                ways: &[(1.0, data::eighths(70))],
            },
            Colour::Groove {
                key: Conga,
                presence: 50,
                ways: &[(
                    1.0,
                    data::steps(&[(3, 80), (6, 100), (11, 60), (19, 80), (22, 100), (27, 60)]),
                )],
            },
        ],
        TEST,
    ),
    links: known(&[], TEST),
    forces: known(
        &[
            levels(Kick),
            levels(Clap),
            levels(OpenHat),
            levels(Shaker),
            levels(Conga),
            levels(Bass),
        ],
        TEST,
    ),
    answer: known(
        Answer {
            kick: 20,
            low: 50,
            calls: 50,
            hats: 0,
            motif: 90,
            keeps_first_bar: 50,
            moving: &[],
        },
        TEST,
    ),
    touches: known(&[(Touch::Less(Shaker), 1.0)], TEST),
    endings: known(
        &[
            (Ending::Mute(&[Kick, Bass], 8), 1.0),
            (Ending::Fill(Clap, &[0, 120, 240, 360]), 1.0),
            (Ending::Mute(&[Shaker], 8), 1.0),
        ],
        TEST,
    ),
    rules: known(&[], TEST),
    ..data::memphis5::SHEET
};

/// Des boucles de cette fiche, aux trois énergies et dans toutes les tonalités.
pub fn loops(sheet: &Sheet, many: u32) -> Vec<Made> {
    let style = Style::from_prefix("memphis").expect("style connu");
    let energies = [15, 50, 85];
    let settings = (0..many).map(|i| {
        let (seed, energy, key) = (i * 7_919 + 1, energies[(i % 3) as usize], i % 12);
        parse_code(&format!("memphis-5-{seed}-144-{energy}-{key}"))
            .expect("code")
            .settings
    });
    settings.map(|s| compose(style, sheet, &s)).collect()
}
