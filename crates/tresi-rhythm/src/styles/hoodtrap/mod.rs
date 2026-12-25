//! Hood trap (moteurs 1 à 4, genre PAS FINI, voir `docs/rythmes/HOOD-TRAP.md`). Un code `hoodtrap-1-…` ou
//! `hoodtrap-2-…` rejoue la boucle de son moteur. Le moteur 2 pose le rebond mesuré chez `JSewell` Beats (`bounce.rs`)
//! sur la snare et la charleston du moteur 1 ; le moteur 3 (`v3.rs`) ne garde que le rebond, comme ses boucles audio ;
//! le moteur 4 (`v4.rs`) y ajoute de rares roulements et une piste d'effets, le moteur 5 (`v5.rs`) les variations
//! d'une recette en vidéo, le moteur 6 (`v6.rs`) les retouches de l'écoute.
//!
//! Le moteur 1 est mesuré sur les 10 grooves complets à 171 BPM du kit `JayStacksBeats` : le kick et la 808 jouent ensemble, la snare
//! n'a pas de contretemps fixe mais des accents, des notes fantômes et des roulements, la charleston roule en
//! quadruples croches. Le kit répète sa cellule de deux mesures : la boucle joue A, A, A, puis A avec un remplissage.

mod bounce;
mod hat;
mod low;
mod roll;
mod snare;
mod v3;
mod v4;
mod v5;
mod v6;
mod weights;

use tresi_core::rng::Rng;
use tresi_session::groove::Swing;

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{BARS, CELL, CELLS, CLAP, chance, groove, rhythm, stream, vel};
use crate::ticks::straight;

/// Une cellule jouée quatre fois : ses notes, cellule après cellule.
pub(super) fn repeat(cell: &[Draft]) -> Vec<Draft> {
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

/// Une boucle de hood trap de 8 mesures : cinq pistes au moteur 1, six au moteur 2, quatre au moteur 3, cinq au
/// moteur 4.
pub fn generate(settings: &Settings) -> Rhythm {
    let tracks = match settings.version {
        1 => v1(settings),
        2 => v2(settings),
        3 => v3::tracks(settings),
        4 => v4::tracks(settings),
        5 => v5::tracks(settings),
        _ => v6::tracks(settings),
    }
    .into_iter()
    .map(|(key, notes)| (key, straight(notes)))
    .collect();
    let groove = groove(Style::HoodTrap, settings, Swing::STRAIGHT);
    rhythm(Style::HoodTrap, settings, groove, Extras::HoodTrap, tracks)
}

/// Les kicks d'une boucle, avec leur force.
fn kick_hits(rk: &mut Rng, steps: &[i32]) -> Vec<Draft> {
    steps
        .iter()
        .map(|&s| {
            let v = if s % 16 == 0 {
                vel(rk, 114, 127)
            } else {
                vel(rk, 104, 120)
            };
            Draft::hit(f64::from(s), v)
        })
        .collect()
}

/// Le clap sur le 3 de chaque mesure : les claps du kit de `JayStacks` (3 fichiers) et du Money Pack le jouent tous,
/// ses 10 grooves complets jamais. Joué dans quatre boucles sur dix.
fn claps(rc: &mut Rng) -> Vec<Draft> {
    if !chance(rc, 0.4) {
        return Vec::new();
    }
    (0..BARS)
        .map(|bar| Draft::hit(f64::from(bar * 16 + CLAP), vel(rc, 100, 116)))
        .collect()
}

/// Le moteur 2 : le rebond sur les huit mesures, la snare et la charleston du moteur 1 sur la première cellule.
fn v2(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4832);
    let (mut rk, mut rb, mut rs, mut rh, mut rc) = (rng(0x4b48), rng(0x4248), rng(0x5348), rng(0x4848), rng(0x4348));
    let low = bounce::generate(&mut rk, &mut rb, e, settings.root());
    let first: Vec<i32> = low.kicks.iter().copied().filter(|&s| s < CELL).collect();
    // Les snares de JayStacks accentuent le 1 et le pas 6 dans 10 cellules sur 10, le pas 12 dans 9.
    let snare = snare::cell_with(&mut rs, e, &first, &[0, 6, 12, 28]);
    let (hats, opens) = hat::cell(&mut rh, e);
    vec![
        (TrackKey::Kick, kick_hits(&mut rk, &low.kicks)),
        (TrackKey::Clap, claps(&mut rc)),
        (TrackKey::Snare, snare_loop(&mut rs, e, &snare)),
        (TrackKey::Hat, repeat(&hats)),
        (TrackKey::OpenHat, repeat(&opens)),
        (TrackKey::Bass808, low.bass),
    ]
}

/// Le moteur 1 : une cellule de deux mesures jouée quatre fois.
fn v1(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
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
    vec![
        (TrackKey::Kick, repeat(&kicks)),
        (TrackKey::Snare, snare_loop(&mut rs, e, &snare)),
        (TrackKey::Hat, repeat(&hats)),
        (TrackKey::OpenHat, repeat(&opens)),
        (TrackKey::Bass808, repeat(&low.bass)),
    ]
}
