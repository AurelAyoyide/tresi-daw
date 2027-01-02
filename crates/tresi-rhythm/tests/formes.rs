//! Le garde-fou contre les boucles plates (`world/form.rs`), né de l'écoute du kompa le 2027-01-02 : « c'est la même
//! pattern qu'on entend et qu'on réentend ». Une boucle qui a une forme ne recopie jamais deux mesures, change au
//! moins deux pistes de batterie en chemin et finit sa phrase sur un événement.

use std::collections::BTreeSet;

use tresi_rhythm::world::shaped::SHAPED;
use tresi_rhythm::{Rhythm, Style, TrackKey, generate, parse_code};

/// Ticks d'une cellule de deux mesures.
const CELL: u32 = 32 * 120;

/// Les coups d'une cellule, piste par piste, sans la basse.
fn cell(r: &Rhythm, c: u32) -> Vec<BTreeSet<u32>> {
    r.tracks
        .iter()
        .filter(|(key, _)| *key != TrackKey::Bass808)
        .map(|(_, notes)| {
            notes
                .iter()
                .filter(|n| n.start_tick / CELL == c)
                .map(|n| n.start_tick % CELL)
                .collect()
        })
        .collect()
}

/// Les boucles d'un style qui a une forme : 1 000 graines, trois énergies.
fn loops(id: &str, version: u32) -> Vec<(String, Rhythm)> {
    let style = Style::ALL.into_iter().find(|s| s.id() == id).expect("style");
    (0..1000_u32)
        .map(|i| {
            let energy = [15, 50, 85][(i % 3) as usize];
            let tempo = style.tempo().default;
            let code = format!("{id}-{version}-{}-{tempo}-{energy}-{}", i * 7919 + 1, i % 12);
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            (code, rhythm)
        })
        .collect()
}

#[test]
fn no_shaped_loop_repeats_two_bars() {
    for (id, version, _) in SHAPED {
        for (code, r) in loops(id, *version) {
            let cells: Vec<_> = (0..4).map(|c| cell(&r, c)).collect();
            for a in 0..4 {
                for b in a + 1..4 {
                    assert_ne!(cells[a], cells[b], "{code} : cellules {a} et {b} identiques");
                }
            }
        }
    }
}

#[test]
fn every_shaped_loop_changes_at_least_two_tracks() {
    for (id, version, _) in SHAPED {
        for (code, r) in loops(id, *version) {
            let first = cell(&r, 0);
            let most = (1..4)
                .map(|c| cell(&r, c).iter().zip(&first).filter(|(x, y)| x != y).count())
                .max();
            assert!(most >= Some(2), "{code} : {most:?} piste change");
        }
    }
}

#[test]
fn a_shape_varies_from_one_loop_to_the_next() {
    for (id, version, _) in SHAPED {
        let all: BTreeSet<Vec<Vec<BTreeSet<u32>>>> = loops(id, *version)
            .iter()
            .map(|(_, r)| (0..4).map(|c| cell(r, c)).collect())
            .collect();
        assert!(all.len() >= 990, "{id} : {} batteries différentes sur 1 000", all.len());
    }
}
