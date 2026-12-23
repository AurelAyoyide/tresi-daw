//! Trap, version 2 : les règles mesurées sur les boucles (Atlanta, 2026-12-22), conservées pour les codes `trap-2-…`.

mod bass;
mod hat;
mod kick;

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::shared::{cell_notes, claps, kick_notes, snare_roll};
use super::weights::{PERC_V2, SNARE_EXTRA};
use tresi_session::groove::Swing;

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, CLAP, chance, groove, rhythm, stream, vel};
use crate::ticks::straight;

/// Une boucle de trap 2, cinq pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let (mut rk, mut rs, mut rh, mut rp, mut rb) = (
        stream(settings, 0x4b54),
        stream(settings, 0x5354),
        stream(settings, 0x4854),
        stream(settings, 0x5054),
        stream(settings, 0x4254),
    );
    let cells = kick::cells(&mut rk, e);
    let kicks = kick_notes(&mut rk, &cells);
    let snare = snare(&mut rs, e, 0.22 + 0.32 * e);
    let hats = hat::notes(&mut rh, e);
    let perc_cells = [perc_motif(&mut rp, e), perc_motif(&mut rp, e), perc_motif(&mut rp, e)];
    let percs = cell_notes(&mut rp, &perc_cells, 80, 98);
    let bass = bass::notes(&mut rb, e, settings.root(), &cells);
    let tracks = vec![
        (TrackKey::Kick, straight(kicks)),
        (TrackKey::Snare, straight(snare)),
        (TrackKey::Hat, straight(hats)),
        (TrackKey::Perc, straight(percs)),
        (TrackKey::Bass808, straight(bass)),
    ];
    let groove = groove(Style::Trap, settings, Swing::STRAIGHT);
    rhythm(Style::Trap, settings, groove, Extras::Trap, tracks)
}

/// Le clap sur le 3 de chaque mesure, des coups d'appel sur le « et » du 1 ou du 4, un roulement en fin de boucle.
fn snare(rng: &mut Rng, e: f64, extra_rate: f64) -> Vec<Draft> {
    let mut notes = claps(rng);
    let mut extra_cell = || {
        let mut out = Vec::new();
        for m in [0, 1] {
            if chance(rng, extra_rate) {
                let step = m * 16 + pick(rng, SNARE_EXTRA);
                out.push((step, vel(rng, 78, 94)));
            }
        }
        out
    };
    let cells = [extra_cell(), extra_cell(), extra_cell()];
    for c in 0..CELLS {
        for &(step, v) in &cells[CELL_ORDER[position(c)]] {
            notes.push(Draft::hit(f64::from(c * CELL + step), v));
        }
    }
    if chance(rng, 0.2 + 0.55 * e) {
        notes.extend(snare_roll(rng, |r| if chance(r, 0.6) { 2 } else { 3 }));
    }
    notes
}

/// Un motif de perc par cellule ; jamais sur le clap, mais elle peut doubler un kick.
fn perc_motif(rng: &mut Rng, e: f64) -> Vec<i32> {
    let first = 3.4 * e * rng.next_f64();
    let n = count(clamp(1.0 + round(first + 1.3 * rng.next_f64()), 1.0, 4.0));
    let mut steps = OrderedSet::new();
    for _ in 0..50 {
        if steps.len() >= n {
            break;
        }
        let s = pick(rng, PERC_V2);
        if s != CLAP {
            steps.insert(s);
        }
    }
    steps.as_slice().to_vec()
}
