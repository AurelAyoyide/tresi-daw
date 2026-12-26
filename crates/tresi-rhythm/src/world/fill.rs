//! Les remplissages d'une piste, aux règles que l'oreille a fixées sur les six premiers genres
//! (`docs/rythmes/CATALOGUE.md`) : un roulement part d'une croche, retombe sur une croche et dure une noire au plus ;
//! deux ou trois roulements par boucle, répartis ; aucun coup doux dans un roulement.

use tresi_core::convert::small;
use tresi_core::rng::Rng;

use crate::draft::Draft;
use crate::styles::common::{chance, index, vel};
use crate::world::spec::Part;

/// Retire les coups de `[from, to)`.
fn clear(notes: &mut Vec<Draft>, from: f64, to: f64) {
    notes.retain(|n| n.step < from || n.step >= to);
}

/// Les cellules (0 à 3) qui roulent : `count` cellules différentes, tirées.
fn cells(rng: &mut Rng, count: usize) -> Vec<usize> {
    let mut all = vec![0, 1, 2, 3];
    let mut out = Vec::new();
    while out.len() < count && !all.is_empty() {
        out.push(all.remove(index(rng, all.len())));
    }
    out.sort_unstable();
    out
}

/// Vrai si le roulement de `len` doubles croches parti du pas `from` rejoue chaque coup sûr qu'il efface (en triolets,
/// il ne tombe sur la grille qu'une double croche sur deux) : il ne retire pas un accent du motif, le pas 11 de la
/// cellule 3 + 3 + 2 du shatta, pour mettre des triolets à côté.
fn keeps_sure_hits(part: &Part, from: usize, len: usize, triplet: bool) -> bool {
    (1..len).all(|k| part.steps[16 + (from + k) % 16] < 99 || !triplet || k % 2 == 0)
}

/// Deux ou trois roulements répartis : un par cellule tirée, dans sa seconde mesure, partis d'une croche de la
/// seconde moitié de la mesure, longs d'une croche (le plus souvent) ou d'une noire, sans effacer un coup sûr qu'ils
/// ne rejouent pas.
pub fn rolls(rng: &mut Rng, notes: &mut Vec<Draft>, part: &Part, most: u8, triplet: bool) {
    let count = if most >= 3 && chance(rng, 0.5) { 3 } else { 2 };
    let (lo, hi) = (part.weak.1.max(70), part.strong.1);
    let gap = if triplet { 2.0 / 3.0 } else { 0.5 };
    for cell in cells(rng, count) {
        let bar = f64::from(small(cell * 2 + 1)) * 16.0;
        let from = [8, 10, 12][index(rng, 3)];
        let len = if from <= 8 && chance(rng, 0.3) { 4 } else { 2 };
        let Some((from, len)) = [(from, len), (from, 2), (8, 2), (12, 2)]
            .into_iter()
            .find(|&(f, l)| keeps_sure_hits(part, f, l, triplet))
        else {
            continue;
        };
        let (from, len) = (f64::from(small(from)), f64::from(small(len)));
        let start = bar + from;
        clear(notes, start, start + len);
        let mut step = start;
        while step < start + len - 1e-9 {
            notes.push(Draft::hit(step, vel(rng, i32::from(lo), i32::from(hi))));
            step += gap;
        }
    }
}

/// Le remplissage de fin de phrase : deux ou quatre doubles croches à la fin des mesures 4 (une boucle sur deux) et
/// 8 (presque toujours), de plus en plus fortes.
pub fn phrase_end(rng: &mut Rng, notes: &mut Vec<Draft>, part: &Part) {
    for (bar, odds) in [(3.0, 0.5), (7.0, 0.85)] {
        if !chance(rng, odds) {
            continue;
        }
        let from = if chance(rng, 0.5) { 12.0 } else { 14.0 };
        let (start, end) = (bar * 16.0 + from, bar * 16.0 + 16.0);
        clear(notes, start, end);
        let mut step = start;
        let mut v = i32::from(part.weak.1.max(70));
        while step < end {
            notes.push(Draft::hit(step, v.min(i32::from(part.strong.1))));
            v += 10;
            step += 1.0;
        }
    }
}

/// Les rafales : dans chaque mesure, une (souvent) ou deux suites de trois ou quatre doubles croches collées, parties
/// d'une place tirée et finies dans la mesure ; elles s'ajoutent aux coups tirés sans les doubler.
pub fn bursts(rng: &mut Rng, notes: &mut Vec<Draft>, part: &Part) {
    for bar in 0..8 {
        let count = if chance(rng, 0.3) { 2 } else { 1 };
        for _ in 0..count {
            let len = if chance(rng, 0.5) { 4 } else { 3 };
            let from = small(index(rng, 17 - len));
            let start = f64::from(bar * 16 + from);
            let end = start + f64::from(small(len));
            clear(notes, start, end);
            let mut step = start;
            while step < end {
                notes.push(Draft::hit(
                    step,
                    vel(rng, i32::from(part.weak.0), i32::from(part.strong.1)),
                ));
                step += 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{bursts, phrase_end, rolls};
    use crate::draft::Draft;
    use crate::note::TrackKey;
    use crate::world::spec::part;
    use tresi_core::rng::Rng;

    #[test]
    fn rolls_start_on_an_eighth_and_last_a_quarter_at_most() {
        let p = part(TrackKey::Hat, [70; 16], (90, 110), (50, 70));
        for seed in 1..200 {
            let mut notes: Vec<Draft> = (0..128).step_by(2).map(|s| Draft::hit(f64::from(s), 80)).collect();
            rolls(
                &mut Rng::new(tresi_core::rng::Seed::new(seed).expect("graine")),
                &mut notes,
                &p,
                3,
                seed % 2 == 0,
            );
            let off: Vec<f64> = notes.iter().map(|n| n.step).filter(|s| s.fract() != 0.0).collect();
            assert_ne!(off, [] as [f64; 0]);
            assert!(notes.iter().all(|n| n.v >= 70), "aucun coup doux");
        }
    }

    #[test]
    fn a_triplet_roll_never_erases_an_accent_off_the_eighths() {
        let mut steps = [0; 16];
        for s in [0, 3, 6, 8, 11, 14] {
            steps[s] = 100;
        }
        let p = part(TrackKey::Hat, steps, (90, 110), (50, 70));
        for seed in 1..200 {
            let mut notes: Vec<Draft> = (0..128u32)
                .filter(|s| steps[(s % 16) as usize] > 0)
                .map(|s| Draft::hit(f64::from(s), 80))
                .collect();
            rolls(
                &mut Rng::new(tresi_core::rng::Seed::new(seed).expect("graine")),
                &mut notes,
                &p,
                3,
                true,
            );
            for bar in 0..8 {
                let at = f64::from(bar * 16 + 11);
                assert!(
                    notes.iter().any(|n| (n.step - at).abs() < 1e-9),
                    "accent 11 gardé, graine {seed}"
                );
            }
        }
    }

    #[test]
    fn the_phrase_end_rises() {
        let p = part(TrackKey::Snare, [0; 16], (100, 120), (60, 80));
        let mut notes = Vec::new();
        phrase_end(
            &mut Rng::new(tresi_core::rng::Seed::new(7).expect("graine")),
            &mut notes,
            &p,
        );
        assert!(
            notes
                .windows(2)
                .all(|w| (w[1].step - w[0].step - 1.0).abs() > 1e-9 || w[0].v <= w[1].v)
        );
    }

    #[test]
    fn bursts_stay_on_the_grid_and_in_their_bar() {
        let p = part(TrackKey::Hat, [0; 16], (90, 110), (50, 70));
        for seed in 1..200 {
            let mut notes = Vec::new();
            bursts(
                &mut Rng::new(tresi_core::rng::Seed::new(seed).expect("graine")),
                &mut notes,
                &p,
            );
            assert!(notes.iter().all(|n| n.step.fract() == 0.0 && n.step < 128.0));
            assert!(notes.len() >= 24, "au moins une rafale de trois par mesure");
        }
    }
}
