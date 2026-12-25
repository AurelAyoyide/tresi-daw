//! Le hood trap 6 (`docs/rythmes/HOOD-TRAP.md`) : le hood trap 5, retouché d'après l'écoute du 2026-12-26 (27 boucles
//! bonnes sur 30 notées, et trois remarques qui revenaient).
//!
//! - « Il manque le clap », « trop de clap » : une boucle sans couche douce reçoit un clap léger sur quelques 3, et le
//!   coup fort sur chaque 3 passe de quatre boucles sur dix à trois.
//! - « Trop répétitif sur 8 mesures » : la grosse caisse s'allège ou non à chaque moitié de boucle, et six fois sur
//!   dix les pages 1 et 3 (mesures 1-2 et 5-6) perdent leur dernier coup, comme la première vidéo de recette.
//! - « Trop de roulements sur la charleston », « pas des ouvertes partout » : les charlestons du kit de `JayStacks`
//!   jouent deux fois moins et sans leurs roulements, la charleston ouverte dans trois boucles sur dix.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::bounce::{self, Bounce};
use super::v3::hits;
use super::v4::{rolls, soft_layer};
use super::v5::{OPEN, effects, fill};
use super::{hat, repeat};
use crate::draft::{Draft, sort_by_step};
use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::{BARS, CLAP, chance, stream, vel};

/// Pas d'une mesure.
const BAR: i32 = 16;
/// Les charlestons : aucune, celles de `JayStacks` sans roulement, la fin de phrase seule, le doublé des pas 4 et 5.
const HATS: [f64; 4] = [3.0, 0.5, 1.0, 1.0];

/// La grosse caisse de chaque moitié de boucle : le rebond entier, ou quatre fois sur dix le 1 des mesures impaires
/// et les coups des paires, avec une fois sur trois une levée sur le pas 14 des impaires.
fn kicks_of(rng: &mut Rng, bounce: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for half in 0..2 {
        let part = bounce.iter().copied().filter(|s| s / (4 * BAR) == half);
        if chance(rng, 0.4) {
            out.extend(part.filter(|s| (s / BAR) % 2 == 1 || s % BAR == 0));
            if chance(rng, 1.0 / 3.0) {
                out.extend([0, 2].map(|bar| (half * 4 + bar) * BAR + 14));
            }
        } else {
            out.extend(part);
        }
    }
    out.sort_unstable();
    out
}

/// Les pas retirés six fois sur dix : le dernier coup des mesures 2 et 6, s'il y en a au moins deux dans la mesure.
fn answers(rng: &mut Rng, bounce: &[i32]) -> Vec<i32> {
    if !chance(rng, 0.6) {
        return Vec::new();
    }
    [1, 5]
        .iter()
        .filter_map(|&bar| {
            let inside: Vec<i32> = bounce.iter().copied().filter(|s| s / BAR == bar).collect();
            (inside.len() >= 2).then(|| inside[inside.len() - 1])
        })
        .collect()
}

/// La couche douce : trois fois sur dix le coup fort sur chaque 3, sinon les modèles de `JSewell` ; une boucle qui
/// n'en tire aucun reçoit un clap léger sur le 3 des mesures 4 et 8 et d'une mesure sur deux des autres.
fn layer(rng: &mut Rng) -> Vec<Draft> {
    if chance(rng, 0.3) {
        let pickup = chance(rng, 0.3);
        let mut out = Vec::new();
        for bar in 0..BARS {
            out.push(Draft::hit(f64::from(bar * BAR + CLAP), vel(rng, 96, 112)));
            if pickup && bar % 2 == 1 {
                out.push(Draft::hit(f64::from(bar * BAR + 14), vel(rng, 80, 100)));
            }
        }
        return out;
    }
    let soft = soft_layer(rng);
    if !soft.is_empty() {
        return soft;
    }
    let mut out = Vec::new();
    for bar in 0..BARS {
        if bar % 4 == 3 || chance(rng, 0.5) {
            out.push(Draft::hit(f64::from(bar * BAR + CLAP), vel(rng, 56, 76)));
        }
    }
    out
}

/// Les charlestons et l'éventuel roulement du clap, ajouté à `clap`.
fn hats_and_fill(rng: &mut Rng, e: f64, clap: &mut Vec<Draft>) -> Vec<Draft> {
    match pick_index(rng, &HATS).unwrap_or_default() {
        1 => repeat(&hat::cell(rng, e).0)
            .into_iter()
            .filter(|n| n.step.fract() == 0.0)
            .collect(),
        2 => {
            if chance(rng, 0.5) {
                clap.retain(|n| n.step < f64::from(7 * BAR + 12));
                clap.extend(fill(rng, 7, 80, 104));
                sort_by_step(clap);
            }
            [3, 7].iter().flat_map(|&bar| fill(rng, bar, 70, 100)).collect()
        }
        3 => {
            let mut out = Vec::new();
            for bar in (0..BARS).step_by(2) {
                out.extend([4, 5].map(|s| Draft::hit(f64::from(bar * BAR + s), vel(rng, 70, 100))));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// La charleston ouverte dans les mesures impaires, trois boucles sur dix, sur un des placements des vidéos.
fn open_hat(rng: &mut Rng) -> Vec<Draft> {
    if !chance(rng, 0.3) {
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

/// Les sept pistes du hood trap 6.
pub fn tracks(settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4836);
    let (mut rk, mut rb, mut rs) = (rng(0x4b48), rng(0x4248), rng(0x5348));
    let (mut rc, mut rh, mut ro, mut rf) = (rng(0x4348), rng(0x4848), rng(0x4f48), rng(0x4648));
    let Bounce { kicks, mut bass } = bounce::generate(&mut rk, &mut rb, e, settings.root());
    let gone = answers(&mut rk, &kicks);
    let kicks: Vec<i32> = kicks.into_iter().filter(|s| !gone.contains(s)).collect();
    bass.retain(|n| !gone.iter().any(|&s| (n.step - f64::from(s)).abs() < 0.01));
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
