//! Ce que toute boucle du moteur unique respecte, lu dans la boucle finie et non dans la note.

mod damage;

use damage::{BAR, STEP, loop_of};
use tresi_rhythm::maker::SHEETS;
use tresi_rhythm::maker::form::Echo;
use tresi_rhythm::maker::grade::flat;
use tresi_rhythm::maker::pattern::{CELL, distance};
use tresi_rhythm::maker::sheet::{Colour, Sheet};
use tresi_rhythm::maker::{Made, compose};
use tresi_rhythm::{Rhythm, TrackKey, format_code, parse_code};

const LOOPS: u64 = 400;

/// Chaque fiche dans son fil : il y en aura des dizaines.
fn all(check: impl Fn(&Sheet, &Rhythm) + Sync) {
    std::thread::scope(|scope| {
        for sheet in SHEETS {
            scope.spawn(|| (0..LOOPS).for_each(|n| check(sheet, &loop_of(sheet.id, sheet.version, n))));
        }
    });
}

/// La boucle, avec sa forme et ses cellules.
fn made(sheet: &Sheet, r: &Rhythm) -> Made {
    let text = format!(
        "{}-{}-{}-{}-{}-{}",
        sheet.id, sheet.version, r.seed, r.tempo, r.energy, r.key
    );
    let code = parse_code(&text).unwrap_or_else(|e| panic!("{text} : {e}"));
    assert_eq!(format_code(&code), text);
    compose(r.style, sheet, &code.settings)
}

/// Droit : chaque coup tombe sur une double croche, une triple croche ou un triolet.
#[test]
fn the_grid_is_kept() {
    all(|sheet, r| {
        assert_eq!(r.groove.swing().percent(), sheet.swing.value);
        for n in flat(sheet, r).tracks.iter().flat_map(|t| &t.1) {
            assert!(n.start_tick % 60 == 0 || n.start_tick % 80 == 0, "{} : {n:?}", r.seed);
        }
    });
}

/// Un roulement de charleston part d'une croche, dure une noire au plus et reste rare.
#[test]
fn rolls_keep_to_the_beat() {
    all(|sheet, r| {
        let straight = flat(sheet, r);
        let hats: Vec<u32> = straight
            .track(TrackKey::Hat)
            .unwrap_or_default()
            .iter()
            .map(|n| n.start_tick)
            .collect();
        let tight = |i: usize| i > 0 && hats[i] - hats[i - 1] < STEP;
        let starts: Vec<usize> = (1..hats.len())
            .filter(|&i| tight(i) && !tight(i - 1))
            .map(|i| i - 1)
            .collect();
        assert!(
            starts.len() <= sheet.rolls.value.most,
            "{} : {} roulements",
            r.seed,
            starts.len()
        );
        for &s in &starts {
            let last = (s + 1..hats.len()).take_while(|&i| tight(i)).last().unwrap_or(s);
            assert_eq!(hats[s] % (2 * STEP), 0, "{} : tick {}", r.seed, hats[s]);
            assert!(hats[last] - hats[s] <= 4 * STEP, "{} : tick {}", r.seed, hats[s]);
        }
    });
}

/// L'ouverte et la percussion gardent une place, jouent une mesure sur deux au plus et tombent dans un trou.
#[test]
fn rare_hits_keep_one_place_in_the_holes() {
    all(|sheet, r| {
        for colour in sheet.colours.value {
            let Colour::Spot { key, avoid, .. } = colour else {
                continue;
            };
            let hits = r.track(*key).unwrap_or_default();
            assert!(hits.len() <= 4, "{} {}", r.seed, key.id());
            assert!(hits.windows(2).all(|w| w[0].start_tick % BAR == w[1].start_tick % BAR));
            for other in *avoid {
                let busy = r.track(*other).unwrap_or_default();
                let clear = hits.iter().all(|h| busy.iter().all(|b| b.start_tick != h.start_tick));
                assert!(clear, "{} : {} sur {}", r.seed, key.id(), other.id());
            }
        }
    });
}

/// Une reprise A′ change d'un à quatre coups.
#[test]
fn a_return_is_touched_lightly() {
    all(|sheet, r| {
        let m = made(sheet, r);
        for (i, place) in m.form.places.iter().enumerate().filter(|p| p.1.echo == Echo::Touched) {
            let first = |p: &tresi_rhythm::maker::form::Place| p.section == place.section && p.echo == Echo::Same;
            let first = m
                .form
                .places
                .iter()
                .position(first)
                .expect("la section est posée avant sa reprise");
            let changed = distance(&m.cells[i], &m.cells[first], 0..CELL);
            assert!(first < i && (1..=4).contains(&changed), "{} : {changed}", r.seed);
        }
    });
}

/// La huitième mesure ne copie ni la deuxième, ni la quatrième, ni la sixième.
#[test]
fn the_last_bar_ends_the_phrase() {
    all(|sheet, r| {
        let m = made(sheet, r);
        for c in 0..3 {
            assert!(
                distance(&m.cells[3], &m.cells[c], BAR..CELL) > 0,
                "{} : cellule {}",
                r.seed,
                c + 1
            );
        }
    });
}
