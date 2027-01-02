//! La basse du moteur unique quand elle a sa propre ligne, sur la fiche d'essai.

mod essai;

use essai::{SHEET, TEST, loops};
use std::collections::BTreeSet;

use tresi_rhythm::TrackKey;
use tresi_rhythm::maker::data;
use tresi_rhythm::maker::faults::faults;
use tresi_rhythm::maker::gate::refusals;
use tresi_rhythm::maker::pattern::{CELL, STEP};
use tresi_rhythm::maker::proof::known;
use tresi_rhythm::maker::sheet::{Chances, Family, Line, Low, Pitch, Push, Sheet};

/// Une basse swinguée, avec sa propre ligne, glisse encore, et ne joue jamais deux notes à la fois.
#[test]
fn a_swung_bass_keeps_its_glides() {
    const LINES: &[Line] = &[Line {
        with: data::steps(&[(0, 100), (12, 60)]),
        alone: data::steps(&[(3, 100), (6, 100), (10, 70), (16, 100), (19, 100), (22, 100), (27, 70)]),
        longest: None,
    }];
    let pitch = Pitch {
        degrees: &[(0, 2.0), (3, 1.0), (7, 1.0)],
        glide: (0.5, 0.0),
        hats: &[],
    };
    let sheet = Sheet {
        swing: known(60, TEST),
        pitch: known(pitch, TEST),
        low: known(
            Low {
                lines: LINES,
                near: true,
                longest: 8,
            },
            TEST,
        ),
        ..SHEET
    };
    let all = loops(&sheet, 300);
    let found = refusals(&sheet, &all);
    assert!(found.is_empty(), "{found:#?}");
    let (mut glides, mut late) = (0, 0);
    for made in &all {
        let bass = made.rhythm.low();
        glides += bass.iter().filter(|n| n.glide_from.is_some()).count();
        late += bass.iter().filter(|n| n.start_tick % 120 != 0).count();
        for w in bass.windows(2) {
            assert!(w[0].start_tick + w[0].duration_ticks <= w[1].start_tick, "{w:?}");
        }
    }
    assert!(glides > 300 && late > 300, "{glides} glissés, {late} notes retardées");
}

/// Une piste décalée joue à côté de la grille, toujours pareil, et la note retrouve où elle était écrite.
#[test]
fn a_pushed_track_keeps_its_place() {
    let late = Push {
        key: TrackKey::Shaker,
        ticks: &[0, 30, 0, -15],
    };
    let sheet = Sheet {
        push: known(Box::leak(Box::new([late])), TEST),
        ..SHEET
    };
    let all = loops(&sheet, 300);
    let found = refusals(&sheet, &all);
    assert!(found.is_empty(), "{found:#?}");
    let hits = all.iter().filter_map(|m| m.rhythm.track(TrackKey::Shaker)).flatten();
    let places: BTreeSet<u32> = hits.map(|n| n.start_tick % 480).collect();
    assert_eq!(places, BTreeSet::from([0, 150, 240, 345]));
    let first = Push {
        key: TrackKey::Shaker,
        ticks: &[-10],
    };
    let early = Sheet {
        push: known(Box::leak(Box::new([first])), TEST),
        ..SHEET
    };
    assert!(faults(&early).iter().any(|f| f.contains("décalage impossible")));
}

const ON: Chances = data::steps(&[(0, 100), (8, 100), (16, 100), (24, 100)]);
const OFF: Chances = data::steps(&[(4, 100), (12, 100), (20, 100), (28, 100)]);

/// Deux lignes qui ne jouent jamais aux mêmes places : la première tient longtemps, la seconde reste courte.
const TWO_LENGTHS: &[Line] = &[
    Line {
        with: ON,
        alone: ON,
        longest: None,
    },
    Line {
        with: OFF,
        alone: OFF,
        longest: Some(2),
    },
];

const TWO_FAMILIES: &[Family] = &[
    Family {
        line: 0,
        ..SHEET.skeleton.value.families[0]
    },
    Family {
        line: 1,
        ..SHEET.skeleton.value.families[0]
    },
];

/// Une ligne de basse courte le reste, même si une autre de la fiche tient longtemps.
#[test]
fn each_line_keeps_its_own_length() {
    let mut sheet = SHEET;
    sheet.skeleton.value.families = TWO_FAMILIES;
    let low = Low {
        lines: TWO_LENGTHS,
        near: true,
        longest: 8,
    };
    sheet.low = known(low, TEST);
    // La place d'une note dit sa ligne. La dernière cellule finit la phrase.
    let (mut short, mut long, mut mixed) = (0, 0, 0);
    for made in loops(&sheet, 200) {
        let bass = made.rhythm.low();
        for w in bass.windows(2).filter(|w| w[0].start_tick < 3 * CELL) {
            let brief = w[0].start_tick / STEP % 8 == 4;
            let held = if brief { 2 } else { 8 } * STEP;
            let gap = w[1].start_tick - w[0].start_tick;
            assert_eq!(w[0].duration_ticks, gap.min(held), "{w:?}");
            short += usize::from(brief);
            long += usize::from(!brief);
            mixed += usize::from(w[0].start_tick % CELL == 8 * STEP && w[1].start_tick % CELL == 20 * STEP);
        }
    }
    assert!(short > 50 && long > 50, "{short} courtes, {long} longues");
    assert!(mixed > 5, "{mixed} mesures gardées devant une autre ligne");
}
