//! Deux pistes qui ne tombent jamais ensemble, et le roulement de fin de phrase qui mène au dernier coup.

mod essai;

use essai::{SHEET, TEST, loops};
use tresi_rhythm::TrackKey::{Bass, Clap, Conga, Kick};
use tresi_rhythm::maker::form::Ending;
use tresi_rhythm::maker::pattern::{Pattern, STEP};
use tresi_rhythm::maker::proof::known;
use tresi_rhythm::maker::sheet::{Backbeat, Colour, Family, Line, Link, Low, Sheet, Skeleton};
use tresi_rhythm::maker::{data::steps, faults};

/// Un kick qui tombe souvent sur le clap, et une fiche qui l'interdit.
const APART: Sheet = Sheet {
    skeleton: known(
        Skeleton {
            families: &[Family {
                weight: 1.0,
                kick: steps(&[(0, 100), (4, 60), (10, 60), (22, 60), (28, 60)]),
                line: 0,
            }],
            gaps: &[],
            count: (1, 5),
            downbeat: true,
        },
        TEST,
    ),
    backbeat: known(
        Backbeat {
            ways: &[(1.0, &[4, 12, 20, 28])],
            over_kick: true,
            ..SHEET.backbeat.value
        },
        TEST,
    ),
    low: known(
        Low {
            lines: &[Line {
                with: [100; 32],
                alone: [0; 32],
                longest: None,
            }],
            near: false,
            longest: 4,
        },
        TEST,
    ),
    links: known(
        &[Link {
            of: Kick,
            with: Clap,
            share: (0.0, 0.0),
        }],
        TEST,
    ),
    endings: known(&[(Ending::Kick(&[10, 12]), 1.0)], TEST),
    ..SHEET
};

#[test]
fn two_parts_kept_apart_never_meet() {
    for made in loops(&APART, 300) {
        for cell in &made.cells {
            let met = cell.hits(Kick).iter().any(|h| cell.plays(Clap, h.at));
            assert!(!met, "{}", made.rhythm.seed);
            // La basse s'efface avec son kick.
            let low = cell.hits(Clap).iter().any(|h| cell.plays(Bass, h.at));
            assert!(!low, "{}", made.rhythm.seed);
        }
    }
}

#[test]
fn a_tied_part_plays_with_the_other() {
    let sheet = Sheet {
        links: known(
            &[Link {
                of: Conga,
                with: Bass,
                share: (1.0, 1.0),
            }],
            TEST,
        ),
        ..SHEET
    };
    for made in loops(&sheet, 200) {
        for cell in &made.cells {
            let places = |key| cell.hits(key).iter().map(|h| h.at).collect::<Vec<_>>();
            assert_eq!(places(Conga), places(Bass), "{}", made.rhythm.seed);
        }
    }
}

#[test]
fn a_roll_leads_to_the_last_hit_on_a_beat() {
    let sheet = Sheet {
        endings: known(&[(Ending::Lead(Clap, 2, 60), 1.0)], TEST),
        ..APART
    };
    assert_eq!(faults::faults(&sheet), Vec::<String>::new());
    for made in loops(&sheet, 100) {
        let last = made.cells[3].hits(Clap);
        let rolled: Vec<u32> = last.iter().filter(|h| h.force.is_some()).map(|h| h.at).collect();
        assert_eq!(rolled, [26 * STEP, 26 * STEP + 60, 27 * STEP, 27 * STEP + 60]);
        assert!(
            last.windows(2)
                .filter(|w| w[1].force.is_some())
                .all(|w| w[0].force < w[1].force)
        );
        assert!(made.cells[3].plays(Clap, 28 * STEP));
    }
}

/// Un relais joue quand le contretemps se tait, et seulement là.
#[test]
fn a_relay_fills_in_for_the_backbeat() {
    const ALONE: &[Colour] = &[Colour::Groove {
        key: Conga,
        presence: 100,
        ways: &[(1.0, steps(&[(8, 100), (24, 100)]))],
    }];
    let sheet = Sheet {
        backbeat: known(
            Backbeat {
                ways: &[(1.0, &[]), (1.0, &[4, 12, 20, 28])],
                relay: Some(Conga),
                ..SHEET.backbeat.value
            },
            TEST,
        ),
        colours: known(ALONE, TEST),
        ..SHEET
    };
    let all = loops(&sheet, 100);
    let cells = || all.iter().flat_map(|m| &m.cells);
    let claps = |c: &Pattern| c.hits(Clap).iter().any(|h| h.force.is_none());
    assert!(cells().all(|c| claps(c) == c.hits(Conga).is_empty()));
    assert!(cells().any(claps) && !cells().all(claps));
}
