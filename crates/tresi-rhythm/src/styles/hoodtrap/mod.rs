//! Hood trap (moteur 1, genre PAS FINI : pas encore écouté, voir `docs/rythmes/HOOD-TRAP.md`).
//! Mesuré sur les 10 grooves complets à 171 BPM du kit `JayStacksBeats` : le kick et la 808 jouent ensemble, la snare
//! n'a pas de contretemps fixe mais des accents, des notes fantômes et des roulements, la charleston roule en
//! quadruples croches. Le kit répète sa cellule de deux mesures : la boucle joue A, A, A, puis A avec un remplissage.

mod hat;
mod low;
mod roll;
mod snare;
mod weights;

use tresi_core::rng::Rng;
use tresi_session::groove::Swing;

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{CELL, CELLS, chance, groove, rhythm, stream, vel};
use crate::ticks::straight;

/// Une cellule jouée quatre fois : ses notes, cellule après cellule.
fn repeat(cell: &[Draft]) -> Vec<Draft> {
    (0..CELLS)
        .flat_map(|c| {
            cell.iter().map(move |n| Draft {
                step: n.step + f64::from(c * CELL),
                ..*n
            })
        })
        .collect()
}

/// La snare de la boucle : la dernière cellule finit parfois sur un roulement vers son pas 28.
fn snare_loop(rng: &mut Rng, e: f64, cell: &[Draft]) -> Vec<Draft> {
    let mut last = cell.to_vec();
    if chance(rng, 0.3 + 0.4 * e) {
        snare::roll_into(rng, &mut last, 28);
    }
    let mut notes = repeat(cell);
    let from = f64::from((CELLS - 1) * CELL);
    notes.retain(|n| n.step < from);
    notes.extend(last.into_iter().map(|n| Draft {
        step: n.step + from,
        ..n
    }));
    notes
}

/// Une boucle de hood trap de 8 mesures, cinq pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4854);
    let (mut rk, mut rb, mut rs, mut rh) = (rng(0x4b48), rng(0x4248), rng(0x5348), rng(0x4848));
    let low = low::cell(&mut rk, &mut rb, e, settings.root());
    let kicks: Vec<Draft> = low
        .kicks
        .iter()
        .map(|&s| {
            Draft::hit(
                f64::from(s),
                if s % 16 == 0 {
                    vel(&mut rk, 114, 127)
                } else {
                    vel(&mut rk, 104, 120)
                },
            )
        })
        .collect();
    let snare = snare::cell(&mut rs, e, &low.kicks);
    let (hats, opens) = hat::cell(&mut rh, e);
    let tracks = vec![
        (TrackKey::Kick, straight(repeat(&kicks))),
        (TrackKey::Snare, straight(snare_loop(&mut rs, e, &snare))),
        (TrackKey::Hat, straight(repeat(&hats))),
        (TrackKey::OpenHat, straight(repeat(&opens))),
        (TrackKey::Bass808, straight(repeat(&low.bass))),
    ];
    let groove = groove(Style::HoodTrap, settings, Swing::STRAIGHT);
    rhythm(Style::HoodTrap, settings, groove, Extras::HoodTrap, tracks)
}
