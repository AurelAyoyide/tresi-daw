//! UK drill (moteur 2) : la batterie écrite piste par piste, avec des règles entre les pistes.
//! Voir `docs/rythmes/DRILL.md`.

mod bass;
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
    let snare_notes = snare.notes(&mut rs, e);
    let kicks = kick::Kicks::draw(&mut rk, e, &snare);
    let kick_notes = kicks.notes(&mut rk, e, &snare_notes);
    let hat_notes = hat::notes(&mut rh, e);
    let perc_notes = perc::notes(&mut rp, e, &snare, &kicks);
    let bass_notes = bass::notes(&mut rb, e, settings.root(), &kick_notes);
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
