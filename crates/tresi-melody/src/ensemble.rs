//! Quelles couches jouent avec la mélodie principale : les accords toujours, les autres selon leur présence dans la
//! fiche du style, plus souvent quand l'Énergie monte (deux fois moins au calme, une fois et demie à fond).

use tresi_session::error::SessionError;
use tresi_session::layer::{Layer, Role};

use crate::support::Ctx;
use crate::{arp, chords, counter, double, pad};

const SALT: u32 = 0x454e_5345;

/// Les couches qui accompagnent `lead` : les accords, puis la contre-mélodie, la nappe, l'arpège et la doublure qui
/// jouent. Sous une mélodie rapide (l'ostinato de UK drill), ni arpège ni contre-mélodie : la mélodie tient déjà
/// l'aigu en croches et ne laisse pas de silence où répondre.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si une couche ne tient pas dans son registre.
pub fn ensemble(cx: &Ctx<'_>, lead: &Layer) -> Result<Vec<Layer>, SessionError> {
    let mut layers = vec![chords::chords(cx)?];
    let fast = crate::lead::fast(cx.style, cx.request);
    for (index, spec) in cx.style.roles.iter().enumerate() {
        let salt = SALT.wrapping_add(u32::try_from(index).unwrap_or(0));
        if !plays(cx, spec.presence, salt) {
            continue;
        }
        let layer = match spec.role {
            Role::Counter | Role::Arp if fast => continue,
            Role::Counter => counter::counter(cx, lead)?,
            Role::Pad => pad::pad(cx)?,
            Role::Arp => arp::arp(cx)?,
            Role::Double => double::double(cx, lead)?,
            _ => continue,
        };
        layers.push(layer);
    }
    Ok(layers)
}

/// La chance qu'une couche joue : sa présence dans la fiche, penchée par l'Énergie.
#[must_use]
pub fn chance(presence: f64, energy: f64) -> f64 {
    (presence * (0.5 + energy)).clamp(0.0, 1.0)
}

fn plays(cx: &Ctx<'_>, presence: f64, salt: u32) -> bool {
    cx.rng(salt).next_f64() < chance(presence, cx.energy())
}
