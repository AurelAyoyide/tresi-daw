//! Le hood trap 4, la dernière passe (`docs/rythmes/HOOD-TRAP.md`) : le rebond du hood trap 3, et ce qui le varie
//! dans les vraies boucles.
//!
//! - Une couche de coups doux, sur la piste clap, tirée parmi les modèles des 6 boucles audio de `JSewell`, mesurés
//!   à 40 dB de finesse : rien (3 boucles), le 3 de certaines mesures (1), le 3 de chaque mesure, doux (1), le 3 des
//!   mesures impaires et les pas 6 et 12 des paires (1).
//! - Des charlestons dans une boucle sur trois : les boucles de `JSewell` n'en ont pas, le kit de `JayStacks` en a
//!   19 fichiers ; ses figures (`hat.rs`).
//! - Un roulement de snare rare et court en fin de phrase, et un impact sur le 1 de la boucle (piste perc), comme
//!   repère où poser un effet ou une vox. Ces deux fréquences sont des choix.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::bounce::{self, Bounce};
use super::v3::hits;
use super::{hat, repeat, roll};
use crate::draft::{Draft, sort_by_step};
use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{BARS, CLAP, chance, stream, vel};

/// Pas d'une mesure.
const BAR: i32 = 16;

/// Les modèles de la couche douce, et combien des 6 boucles les jouent.
const LAYERS: [f64; 4] = [3.0, 1.0, 1.0, 1.0];

/// La couche douce d'une boucle.
pub(super) fn soft_layer(rng: &mut Rng) -> Vec<Draft> {
    let model = pick_index(rng, &LAYERS).unwrap_or_default();
    let mut out = Vec::new();
    for bar in 0..BARS {
        let at = bar * BAR;
        let steps: &[i32] = match model {
            // Le 3 de certaines mesures, assez fort (la boucle 1 : 6 mesures sur 16).
            1 if chance(rng, 0.4) => &[CLAP],
            // Le 3 de chaque mesure, doux (la boucle 4).
            2 => &[CLAP],
            // Le 3 des mesures impaires, les pas 6 et 12 des paires (la boucle 6).
            3 if bar % 2 == 0 => &[CLAP],
            3 => &[6, 12],
            _ => &[],
        };
        let (lo, hi) = if model == 1 { (88, 108) } else { (48, 72) };
        out.extend(steps.iter().map(|&s| Draft::hit(f64::from(at + s), vel(rng, lo, hi))));
    }
    out
}

/// Un roulement court de snare à la fin de la mesure `bar` (0 à 7) : des triples croches sur les deux derniers pas,
/// parfois sur les quatre. Il remplace les coups de snare qui s'y trouvaient.
fn roll_at(rng: &mut Rng, snare: &mut Vec<Draft>, bar: i32) {
    let span = if chance(rng, 0.3) { 4.0 } else { 2.0 };
    let end = f64::from((bar + 1) * BAR);
    let start = end - span;
    snare.retain(|n| n.step < start || n.step >= end);
    snare.extend(roll::hits(rng, start, span, 0.5));
    sort_by_step(snare);
}

/// Les roulements : à la fin de la 8e mesure dans une boucle sur quatre, de la 4e dans une sur dix.
pub(super) fn rolls(rng: &mut Rng, snare: &mut Vec<Draft>) {
    if chance(rng, 0.25) {
        roll_at(rng, snare, 7);
    }
    if chance(rng, 0.1) {
        roll_at(rng, snare, 3);
    }
}

/// Les charlestons du kit de `JayStacks`, dans une boucle sur trois : sa cellule de deux mesures, quatre fois.
pub(super) fn hats(rng: &mut Rng, e: f64) -> Vec<Draft> {
    if chance(rng, 1.0 / 3.0) {
        repeat(&hat::cell(rng, e).0)
    } else {
        Vec::new()
    }
}

/// Les six pistes du hood trap 4.
pub fn tracks(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4834);
    let (mut rk, mut rb, mut rs) = (rng(0x4b48), rng(0x4248), rng(0x5348));
    let (mut rc, mut rh, mut rf) = (rng(0x4348), rng(0x4848), rng(0x4648));
    let Bounce { kicks, bass } = bounce::generate(&mut rk, &mut rb, e, settings.root());
    let mut snare = hits(&mut rs, &kicks, (108, 124), (72, 100));
    rolls(&mut rs, &mut snare);
    vec![
        (TrackKey::Kick, hits(&mut rk, &kicks, (112, 127), (84, 108))),
        (TrackKey::Snare, snare),
        (TrackKey::Clap, soft_layer(&mut rc)),
        (TrackKey::Hat, hats(&mut rh, e)),
        (TrackKey::Perc, vec![Draft::hit(0.0, vel(&mut rf, 100, 116))]),
        (TrackKey::Bass808, bass),
    ]
}
