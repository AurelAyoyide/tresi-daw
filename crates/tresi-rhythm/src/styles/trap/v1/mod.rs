//! Trap, version 1 : les règles d'origine, conservées pour les codes `trap-1-…`.

mod bass;
mod hat;
mod kick;
mod perc;

use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::shared::{claps, kick_notes, snare_roll};
use super::weights::PICKUP_V1;
use tresi_session::groove::Swing;

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{CELL, chance, groove, rhythm, stream, vel};
use crate::ticks::straight;

/// Une boucle de trap 1, cinq pistes.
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
    let snare = snare(&mut rs, e);
    let hats = hat::notes(&mut rh, e);
    let percs = perc::notes(&mut rp, e, &cells);
    let bass = bass::notes(&mut rb, e, settings.root(), &kicks);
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

/// Le clap sur le 3 de chaque mesure, un clap d'appel avant la cellule suivante, un roulement en fin de boucle.
fn snare(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut notes = claps(rng);
    if chance(rng, 0.2 + 0.35 * e) {
        let pickup = pick(rng, PICKUP_V1);
        for c in [0, 2] {
            notes.push(Draft::hit(f64::from(c * CELL + 16 + pickup), vel(rng, 78, 94)));
        }
    }
    if chance(rng, 0.2 + 0.55 * e) {
        notes.extend(snare_roll(rng, |r| if chance(r, 0.6) { 2 } else { 3 }));
    }
    notes
}
