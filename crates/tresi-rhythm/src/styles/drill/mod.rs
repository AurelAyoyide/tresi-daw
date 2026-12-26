//! UK drill (moteurs 2 à 4 ; la 3 ne change que la 808, la 4 les roulements de snare et de charleston) : la batterie écrite piste par piste, avec des règles entre les pistes.
//! Voir `docs/rythmes/DRILL.md`.

mod bass;
mod bass_v3;
mod hat;
mod kick;
mod perc;
mod snare;
mod weights;

use tresi_session::groove::Swing;

use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{groove, rhythm, stream};
use crate::ticks::straight;

/// Une boucle de drill de 8 mesures, cinq pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let (mut rs, mut rk, mut rh, mut rp, mut rb) = (
        stream(settings, 0x51),
        stream(settings, 0x4b),
        stream(settings, 0x48),
        stream(settings, 0x50),
        stream(settings, 0x38),
    );
    let snare = snare::Snare::draw(&mut rs, e);
    let snare_notes = snare.notes(&mut rs, e, settings.version >= 4);
    let kicks = kick::Kicks::draw(&mut rk, e, &snare);
    let kick_notes = kicks.notes(&mut rk, e, &snare_notes);
    let hat_notes = hat::notes(&mut rh, e, settings.version >= 4);
    let perc_notes = perc::notes(&mut rp, e, &snare, &kicks);
    // La drill 3 ne change que la 808, qui tire son hasard à part : les autres pistes restent celles de la drill 2.
    let bass_notes = if settings.version >= 3 {
        bass_v3::notes(&mut rb, e, settings.root(), &kick_notes)
    } else {
        bass::notes(&mut rb, e, settings.root(), &kick_notes)
    };
    let tracks = vec![
        (TrackKey::Kick, straight(kick_notes)),
        (TrackKey::Snare, straight(snare_notes)),
        (TrackKey::Hat, straight(hat_notes)),
        (TrackKey::Perc, straight(perc_notes)),
        (TrackKey::Bass808, straight(bass_notes)),
    ];
    let groove = groove(Style::UkDrill, settings, Swing::STRAIGHT);
    rhythm(
        Style::UkDrill,
        settings,
        groove,
        Extras::Drill { snare_skip: snare.skip },
        tracks,
    )
}
