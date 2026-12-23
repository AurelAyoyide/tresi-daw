//! Boom bap des années 90 (moteurs 1 et 2) : kick, snare, charleston, shaker et une basse jazzy, avec le swing des
//! croches tiré par la graine. Voir `docs/RYTHMIQUE-BOOM-BAP.md` à la racine du dépôt.

mod bass;
mod hat;
mod kick;
mod shaker;
mod snare;
mod weights;

use tresi_core::num::round_half_up_i32 as round_i32;
use tresi_core::rng::{Rng, Seed, mix_seed};

use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{rhythm, stream};
use crate::ticks::swung;

/// Plage du swing tiré par la graine, en % (croches).
const SWING_MIN: f64 = 51.0;
const SWING_MAX: f64 = 58.0;

/// Le swing de cette graine, en % (51 à 58).
fn swing_of(seed: Seed) -> u32 {
    let draw = Rng::new(mix_seed(seed, 0x5357)).next_f64();
    tresi_core::convert::narrow(round_i32(SWING_MIN + draw * (SWING_MAX - SWING_MIN)))
}

/// Une boucle de boom bap de 8 mesures, cinq pistes (kick, snare, charleston, shaker, basse).
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let swing = swing_of(settings.seed);
    let (mut rk, mut rs, mut rh, mut rp, mut rb) = (
        stream(settings, 0x4b42),
        stream(settings, 0x5342),
        stream(settings, 0x4842),
        stream(settings, 0x5042),
        stream(settings, 0x4242),
    );
    let kick_notes = kick::notes(&mut rk, e, weights::kick(settings.version));
    let snare_notes = snare::notes(&mut rs, e, &kick_notes);
    let hat_notes = hat::notes(&mut rh, e);
    let shaker_notes = shaker::notes(&mut rp, e);
    let bass_notes = bass::notes(&mut rb, e, settings.root(), &kick_notes);
    let tracks = vec![
        (TrackKey::Kick, swung(kick_notes, swing)),
        (TrackKey::Snare, swung(snare_notes, swing)),
        (TrackKey::Hat, swung(hat_notes, swing)),
        (TrackKey::Perc, swung(shaker_notes, swing)),
        (TrackKey::Bass808, swung(bass_notes, swing)),
    ];
    rhythm(Style::BoomBap, settings, Extras::BoomBap { swing }, tracks)
}
