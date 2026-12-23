//! La nappe : les notes hautes de chaque accord, tenues tout du long, douces, au plus près de la nappe d'avant.

use tresi_session::error::SessionError;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::minimum_movement;

use crate::support::{Ctx, velocity};

const SALT: u32 = 0x5041_4400;

/// La nappe de la session : la fondamentale laissée à la basse et aux accords, les autres notes tenues.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas de nappe, ou si un accord ne tient pas dans son registre.
pub fn pad(cx: &Ctx<'_>) -> Result<Layer, SessionError> {
    let range = cx.range(Role::Pad)?;
    let middle = u8::midpoint(range.low().value(), range.high().value());
    let mut previous = vec![Pitch::new(middle).ok_or(SessionError::InvalidNote)?];
    let mut rng = cx.rng(SALT);
    let mut notes = Vec::new();
    for event in cx.harmony.chords() {
        let upper: Vec<u8> = event.chord.intervals.iter().copied().filter(|&i| i != 0).collect();
        let kept = if upper.len() >= 2 {
            upper
        } else {
            event.chord.intervals.clone()
        };
        let classes = kept.iter().fold(PitchClassSet::EMPTY, |set, &i| {
            set.with(event.chord.root.transpose(i32::from(i)))
        });
        let voices = minimum_movement(&previous, classes, range).map_err(|_| SessionError::InvalidNote)?;
        let (start, length) = (event.start * 120, event.length * 120);
        let velocity = velocity(&mut rng, 46.0 + 14.0 * cx.energy());
        notes.extend(voices.iter().map(|&pitch| LayerNote {
            start,
            length,
            pitch,
            velocity,
            glide_from: None,
        }));
        previous = voices;
    }
    Layer::new(cx.groove, Role::Pad, notes)
}
