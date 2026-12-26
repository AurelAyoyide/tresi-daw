//! Rage underground (moteurs 1 et 2, voir `docs/rythmes/RAGE.md` ; le moteur 2 fixe la place de l'ouverte, `v2.rs`).
//! Une batterie de trap jouée plus fort et plus sec, la 808 qui tient la mesure puis relance en croches, le kick collé
//! à la 808. Voir `docs/rythmes/RAGE.md`.

mod bass;
mod clap;
mod hat;
mod open;
mod perc;
mod snare;
mod v2;
mod weights;

use tresi_session::groove::Swing;

use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{groove, rhythm, stream};
use crate::ticks::straight;

/// Une boucle de rage de 8 mesures, sept pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x4a00);
    let (mut rk, mut rc, mut rs, mut rh, mut ro, mut rp, mut rb) = (
        rng(0x4b52),
        rng(0x4352),
        rng(0x5352),
        rng(0x4852),
        rng(0x4f52),
        rng(0x5052),
        rng(0x4252),
    );
    let (kick_notes, bass_notes) = bass::notes(&mut rb, &mut rk, e, settings.root());
    let clap_notes = clap::notes(&mut rc, e);
    let snare_notes = snare::notes(&mut rs, e);
    let (mode, bars) = hat::bars(&mut rh, e);
    let (hat_notes, open_notes) = if settings.version >= 2 {
        let (mut hats, _) = hat::notes(&mut rh, &mut ro, &bars, &[Vec::new(), Vec::new(), Vec::new()]);
        let opens = v2::opens(&mut rng(0x4f32), &mut hats);
        (hats, opens)
    } else {
        let opens = open::cells(&mut ro, e);
        hat::notes(&mut rh, &mut ro, &bars, &opens)
    };
    let perc_notes = perc::notes(&mut rp, e);
    let tracks = vec![
        (TrackKey::Kick, straight(kick_notes)),
        (TrackKey::Clap, straight(clap_notes)),
        (TrackKey::Snare, straight(snare_notes)),
        (TrackKey::Hat, straight(hat_notes)),
        (TrackKey::OpenHat, straight(open_notes)),
        (TrackKey::Perc, straight(perc_notes)),
        (TrackKey::Bass808, straight(bass_notes)),
    ];
    let groove = groove(Style::Rage, settings, Swing::STRAIGHT);
    rhythm(Style::Rage, settings, groove, Extras::Rage { hat_mode: mode }, tracks)
}
