//! La doublure : la mélodie principale une octave plus haut, plus douce, là où elle tient dans son registre.

use tresi_session::error::SessionError;
use tresi_session::layer::{Layer, LayerNote, Role};

use crate::support::Ctx;

/// La doublure de `lead`.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si le style n'a pas de doublure.
pub fn double(cx: &Ctx<'_>, lead: &Layer) -> Result<Layer, SessionError> {
    let range = cx.range(Role::Double)?;
    let notes = lead
        .notes()
        .iter()
        .filter_map(|n| {
            let pitch = n.pitch.transpose(12).filter(|&p| range.contains(p))?;
            Some(LayerNote {
                pitch,
                velocity: n.velocity.saturating_sub(14).max(1),
                glide_from: None,
                ..*n
            })
        })
        .collect();
    Layer::new(cx.groove, Role::Double, notes)
}
