//! Le hood trap 5 (`docs/rythmes/HOOD-TRAP.md`) : le hood trap 4, et les variations relevées case par case dans trois
//! vidéos de recette d'un même producteur (« `EsDeeKid` x `HoodTrap` », 132 et 142 BPM, step sequencer de FL Studio
//! sur 8 mesures). Dans les trois, la snare joue le rebond entier et un second coup (clap ou snare) tombe sur le 3 de
//! chaque mesure.
//!
//! - La grosse caisse ne joue pas toujours tout le rebond : parfois le 1 des mesures impaires et les coups des paires
//!   (vidéos 1 et 3), avec parfois une levée sur le pas 14 des impaires (vidéo 3).
//! - Le coup fort sur chaque 3 devient le modèle le plus joué de la couche douce, parfois avec une levée au pas 14
//!   des mesures paires (vidéo 2).
//! - Une charleston ouverte dans une boucle sur deux, sur un des trois placements des vidéos.
//! - Les charlestons : aucune, celles du hood trap 4, la fin de phrase seule (vidéo 1), ou un doublé sur les pas 4
//!   et 5 des mesures impaires (vidéo 3) ; le clap fait parfois un roulement à la fin de la 8e mesure.
//! - Une boucle sur deux, la piste d'effets marque aussi le 2 de chaque mesure impaire, où les vidéos posent leur vox.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::bounce::{self, Bounce};
use super::v3::hits;
use super::v4::{rolls, soft_layer};
use super::{hat, repeat};
use crate::draft::{Draft, sort_by_step};
use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{BARS, CLAP, chance, stream, vel};

/// Pas d'une mesure.
const BAR: i32 = 16;
/// Les charlestons : aucune, celles du hood trap 4, la fin de phrase seule, le doublé des pas 4 et 5.
const HATS: [f64; 4] = [3.0, 1.0, 1.0, 1.0];
/// Les placements de la charleston ouverte dans une mesure impaire (vidéos 1, 2 et 3).
pub(super) const OPEN: [&[i32]; 3] = [&[8], &[4], &[0, 12]];

/// La grosse caisse : le rebond entier (`JSewell`), ou quatre fois sur dix le 1 des mesures impaires et les coups des
/// paires, avec une fois sur trois une levée sur le pas 14 des impaires.
fn kicks_of(rng: &mut Rng, bounce: &[i32]) -> Vec<i32> {
    if !chance(rng, 0.4) {
        return bounce.to_vec();
    }
    let mut out: Vec<i32> = bounce
        .iter()
        .copied()
        .filter(|s| (s / BAR) % 2 == 1 || s % BAR == 0)
        .collect();
    if chance(rng, 1.0 / 3.0) {
        out.extend((0..BARS).step_by(2).map(|bar| bar * BAR + 14));
        out.sort_unstable();
    }
    out
}

/// La couche douce : quatre fois sur dix le coup fort sur chaque 3 des vidéos, avec parfois une levée au pas 14 des
/// mesures paires ; sinon les modèles des boucles de `JSewell` (hood trap 4).
fn layer(rng: &mut Rng) -> Vec<Draft> {
    if !chance(rng, 0.4) {
        return soft_layer(rng);
    }
    let pickup = chance(rng, 0.3);
    let mut out = Vec::new();
    for bar in 0..BARS {
        out.push(Draft::hit(f64::from(bar * BAR + CLAP), vel(rng, 96, 112)));
        if pickup && bar % 2 == 1 {
            out.push(Draft::hit(f64::from(bar * BAR + 14), vel(rng, 80, 100)));
        }
    }
    out
}

/// Quatre doubles croches à la fin de la mesure `bar`.
pub(super) fn fill(rng: &mut Rng, bar: i32, lo: i32, hi: i32) -> Vec<Draft> {
    (12..16)
        .map(|s| Draft::hit(f64::from(bar * BAR + s), vel(rng, lo, hi)))
        .collect()
}

/// Les charlestons et l'éventuel roulement du clap, ajouté à `clap`.
fn hats_and_fill(rng: &mut Rng, e: f64, clap: &mut Vec<Draft>) -> Vec<Draft> {
    match pick_index(rng, &HATS).unwrap_or_default() {
        1 => repeat(&hat::cell(rng, e).0),
        2 => {
            if chance(rng, 0.5) {
                clap.retain(|n| n.step < f64::from(7 * BAR + 12));
                clap.extend(fill(rng, 7, 80, 104));
                sort_by_step(clap);
            }
            [3, 7].iter().flat_map(|&bar| fill(rng, bar, 70, 100)).collect()
        }
        3 => (0..BARS)
            .step_by(2)
            .flat_map(|bar| [4, 5].map(|s| (bar * BAR + s, vel(rng, 70, 100))))
            .map(|(s, v)| Draft::hit(f64::from(s), v))
            .collect(),
        _ => Vec::new(),
    }
}

/// La charleston ouverte dans les mesures impaires, une boucle sur deux, sur un des placements des vidéos.
fn open_hat(rng: &mut Rng) -> Vec<Draft> {
    if !chance(rng, 0.5) {
        return Vec::new();
    }
    let at = OPEN[pick_index(rng, &[1.0; 3]).unwrap_or_default()];
    let mut out = Vec::new();
    for bar in (0..BARS).step_by(2) {
        out.extend(
            at.iter()
                .map(|&s| Draft::hit(f64::from(bar * BAR + s), vel(rng, 90, 110))),
        );
    }
    out
}

/// L'impact sur le 1, et une boucle sur deux le 2 de chaque mesure impaire (la vox des vidéos).
pub(super) fn effects(rng: &mut Rng) -> Vec<Draft> {
    let mut out = vec![Draft::hit(0.0, vel(rng, 100, 116))];
    if chance(rng, 0.5) {
        out.extend(
            (0..BARS)
                .step_by(2)
                .map(|bar| Draft::hit(f64::from(bar * BAR + 4), vel(rng, 84, 104))),
        );
    }
    out
}

/// Les sept pistes du hood trap 5.
pub fn tracks(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4835);
    let (mut rk, mut rb, mut rs) = (rng(0x4b48), rng(0x4248), rng(0x5348));
    let (mut rc, mut rh, mut ro, mut rf) = (rng(0x4348), rng(0x4848), rng(0x4f48), rng(0x4648));
    let Bounce { kicks, bass } = bounce::generate(&mut rk, &mut rb, e, settings.root());
    let mut snare = hits(&mut rs, &kicks, (108, 124), (72, 100));
    rolls(&mut rs, &mut snare);
    let kick = kicks_of(&mut rk, &kicks);
    let mut clap = layer(&mut rc);
    let hat = hats_and_fill(&mut rh, e, &mut clap);
    vec![
        (TrackKey::Kick, hits(&mut rk, &kick, (112, 127), (84, 108))),
        (TrackKey::Snare, snare),
        (TrackKey::Clap, clap),
        (TrackKey::Hat, hat),
        (TrackKey::OpenHat, open_hat(&mut ro)),
        (TrackKey::Perc, effects(&mut rf)),
        (TrackKey::Bass808, bass),
    ]
}
