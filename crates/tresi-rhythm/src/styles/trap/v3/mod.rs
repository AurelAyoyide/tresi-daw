//! Trap, versions 3 à 5 : les stems mesurés élément par élément (2026-12-22). La 808 et le kick écrits ensemble par
//! cellule de deux mesures, la charleston en trois manières avec ses roulements. La version 4 garde la perc sur les
//! croches ; la version 5 donne à la 808 les départs, les hauteurs et la densité des MIDI de `ProofOnTheTrack` ; la
//! version 6 ne joue plus deux coups de snare au même instant ; la version 7 rend l'ouverte rare et fixe (`open7.rs`) et
//! retire la perc de 4 boucles sur 10.

mod cell;
mod hat;
mod open7;
mod play;
mod profile;

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::shared::{cell_notes, claps, snare_roll};
use super::weights::{MODE_SNARE_K_V3, PERC_V3, PERC_V4, SNARE_EXTRA};
use tresi_session::groove::Swing;

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, groove, rhythm, stream, vel};
use crate::ticks::straight;

/// Une boucle de trap 3 ou 4, cinq pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x3300);
    let (mut rk, mut rs, mut rh, mut rp, mut rb) = (rng(0x4b54), rng(0x5354), rng(0x4854), rng(0x5054), rng(0x4254));
    let (kicks, bass) = play::notes(&mut rk, &mut rb, e, settings.root(), profile::of(settings.version));
    let mut snare = snare(&mut rs, e);
    if settings.version >= 6 {
        one_hit_per_step(&mut snare);
    }
    let mut hats = hat::notes(&mut rh, e);
    if settings.version >= 7 {
        open7::opens(&mut rng(0x4f37), &mut hats);
    }
    let perc_weights = if settings.version >= 4 { PERC_V4 } else { PERC_V3 };
    let mut motif = || perc_motif(&mut rp, e, perc_weights);
    let perc_cells = [motif(), motif(), motif()];
    let mut percs = cell_notes(&mut rp, &perc_cells, 80, 98);
    // Trap 7 : pas de perc dans 4 boucles sur 10, comme dans les kits mesurés (0,88 coup par mesure en tout, 1,5 dans
    // les boucles qui en ont) ; avant, chaque boucle en avait (« est-ce qu'on a besoin d'autant de percussions ? »).
    if settings.version >= 7 && chance(&mut rng(0x5037), 0.4) {
        percs.clear();
    }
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

/// Un seul coup par instant : quand le roulement de fin retombe sur un coup d'appel, le plus fort reste (trap 6 ;
/// avant, les deux coups sonnaient ensemble dans 6,6 % des boucles).
fn one_hit_per_step(notes: &mut Vec<Draft>) {
    notes.sort_by(|a, b| a.step.total_cmp(&b.step).then(b.v.cmp(&a.v)));
    notes.dedup_by(|later, kept| (later.step - kept.step).abs() < 1e-9);
}

/// Le clap sur le 3 de chaque mesure, des coups d'appel sur le « et » du 1 ou du 4, un roulement en fin de boucle.
fn snare(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut notes = claps(rng);
    let mut extra_cell = || {
        let mut out = Vec::new();
        for m in [0, 1] {
            if chance(rng, 0.18 + 0.3 * e) {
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
        notes.extend(snare_roll(rng, |r| pick(r, MODE_SNARE_K_V3)));
    }
    notes
}

/// Un motif de perc par cellule (sur les deux mesures) ; elle peut doubler un kick ou le clap.
fn perc_motif(rng: &mut Rng, e: f64, weights: &tresi_core::weights::Weights) -> Vec<i32> {
    let first = 3.2 * e * rng.next_f64();
    let n = count(clamp(1.0 + round(first + 1.4 * rng.next_f64()), 1.0, 5.0));
    let mut steps = OrderedSet::new();
    for _ in 0..50 {
        if steps.len() >= n {
            break;
        }
        let s = pick(rng, weights);
        steps.insert(s + if chance(rng, 0.5) { 0 } else { 16 });
    }
    steps.as_slice().to_vec()
}
