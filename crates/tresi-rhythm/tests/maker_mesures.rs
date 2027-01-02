//! Le moteur unique hors de 4/4 : une fiche d'essai en 6/8, avec une basse qui n'est pas une 808. Ce n'est pas un style : elle
//! vérifie que la mesure change tout ce qui en dépend, de la grille au fichier MIDI.

use TrackKey::{Bass, Clap, Hat, Kick};
use tresi_rhythm::maker::faults::faults;
use tresi_rhythm::maker::form::{Ending, Touch};
use tresi_rhythm::maker::gate::refusals;
use tresi_rhythm::maker::proof::{Proof, known};
use tresi_rhythm::maker::sheet::{Backbeat, Band, Family, Forces, Line, Low, Manner, Sheet, Skeleton, Sound};
use tresi_rhythm::maker::{Made, compose, data};
use tresi_rhythm::{Style, TrackKey, parse_code, rhythm_midi};
use tresi_session::groove::Meter;

const TEST: Proof = Proof::Heard("fiche d'essai");
/// Ticks d'une mesure à 6/8.
const BAR: u32 = 1440;

const fn family(kick: &[(usize, u8)]) -> Family {
    Family {
        weight: 1.0,
        kick: data::steps(kick),
        line: 0,
    }
}

const fn levels(key: TrackKey, high: i32) -> Forces {
    Forces {
        key,
        levels: [(high - 10, high), (high - 20, high - 8), (high - 30, high - 16)],
    }
}

const fn band(key: TrackKey, most: f64) -> Band {
    Band { key, hits: (0.9, most) }
}

const SIX_EIGHT: Meter = match Meter::new(6, 8) {
    Ok(meter) => meter,
    Err(_) => Meter::FOUR_FOUR,
};

const HATS: &[Manner] = &[Manner {
    weight: (1.0, 1.0),
    steps: {
        let mut steps = data::eighths(0);
        let mut s = 0;
        while s < 32 {
            steps[s] = if s >= 24 {
                0
            } else if s % 6 == 0 {
                100
            } else if s % 2 == 0 {
                80
            } else {
                10
            };
            s += 1;
        }
        steps
    },
    roll: 0.0,
}];

const FORCES: &[Forces] = &[
    levels(Kick, 120),
    levels(Clap, 115),
    levels(Hat, 100),
    levels(Bass, 115),
];

const SHEET: Sheet = Sheet {
    meter: known(SIX_EIGHT, TEST),
    tracks: &[Kick, Clap, Hat, Bass],
    sounds: &[
        Sound { key: Kick, proof: TEST },
        Sound { key: Clap, proof: TEST },
        Sound { key: Hat, proof: TEST },
        Sound { key: Bass, proof: TEST },
    ],
    density: known(
        &[band(Kick, 4.0), band(Clap, 1.0), band(Hat, 9.0), band(Bass, 4.0)],
        TEST,
    ),
    skeleton: known(
        Skeleton {
            families: &[
                family(&[(0, 100), (4, 50), (10, 50), (12, 100), (16, 50), (22, 50)]),
                family(&[(0, 100), (2, 50), (8, 50), (12, 60), (20, 50)]),
            ],
            gaps: &[],
            count: (3, 5),
            downbeat: true,
        },
        TEST,
    ),
    low: known(
        Low {
            lines: &[Line {
                with: data::steps(&[
                    (0, 100),
                    (2, 100),
                    (4, 100),
                    (8, 100),
                    (10, 100),
                    (12, 100),
                    (16, 100),
                    (20, 100),
                    (22, 100),
                ]),
                alone: [0; 32],
                longest: None,
            }],
            near: false,
            longest: 12,
        },
        TEST,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: &[(1.0, &[6, 18])],
            over_kick: false,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        TEST,
    ),
    hats: known(HATS, TEST),
    colours: known(&[], TEST),
    links: known(&[], TEST),
    forces: known(FORCES, TEST),
    touches: known(&[(Touch::Less(Hat), 1.0)], TEST),
    endings: known(
        &[
            (Ending::Mute(&[Hat], 6), 1.0),
            (Ending::Fill(Clap, &[0, 240, 480]), 1.0),
        ],
        TEST,
    ),
    rules: known(&[], TEST),
    ..data::memphis5::SHEET
};

fn loops(many: u32) -> Vec<Made> {
    let style = Style::from_prefix("memphis").expect("style connu");
    (0..many)
        .map(|i| {
            let code = format!(
                "memphis-5-{}-144-{}-{}",
                i * 7_919 + 1,
                [15, 50, 85][(i % 3) as usize],
                i % 12
            );
            compose(style, &SHEET, &parse_code(&code).expect("code").settings)
        })
        .collect()
}

#[test]
fn a_six_eight_sheet_passes_the_gate() {
    let found = refusals(&SHEET, &loops(600));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_bar_is_six_eighths_long() {
    for made in loops(60) {
        let r = &made.rhythm;
        assert_eq!((r.bars, r.loop_ticks), (8, 8 * BAR));
        let claps = r.track(Clap).expect("clap");
        assert!(
            (0..7).all(|bar| claps.iter().any(|n| n.start_tick == bar * BAR + 720)),
            "{}",
            r.seed
        );
        let ends = r
            .tracks
            .iter()
            .flat_map(|t| &t.1)
            .map(|n| n.start_tick + n.duration_ticks);
        assert!(ends.max().is_some_and(|end| end <= r.loop_ticks), "{}", r.seed);
        assert!(r.low().iter().any(|n| n.start_tick % BAR == 0), "{}", r.seed);
    }
}

#[test]
fn the_midi_file_says_six_eight() {
    let midi = rhythm_midi(&loops(1)[0].rhythm, None).expect("MIDI");
    assert!(midi.windows(7).any(|w| w == [0xff, 0x58, 4, 6, 3, 36, 8]));
}

#[test]
fn a_hit_after_the_bar_is_refused() {
    const LATE: &[Family] = &[family(&[(0, 100), (26, 50)])];
    let late = Sheet {
        skeleton: known(
            Skeleton {
                families: LATE,
                gaps: &[],
                count: (1, 2),
                downbeat: true,
            },
            TEST,
        ),
        ..SHEET
    };
    assert!(faults(&late).iter().any(|f| f.contains("après la fin")));
    let long = Sheet {
        meter: known(Meter::new(5, 4).expect("5/4"), TEST),
        ..SHEET
    };
    assert!(faults(&long).iter().any(|f| f.contains("plus longue que 4/4")));
}
