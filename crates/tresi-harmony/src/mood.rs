//! L'ambiance : sombre à 0, lumineuse à 100. Elle penche le tirage vers les gammes sombres (tierce mineure) ou
//! lumineuses (tierce majeure), sans jamais en interdire une. C'est une convention, à régler à l'écoute.

use tresi_session::request::Amount;
use tresi_theory::scale::ScaleId;

/// De combien l'ambiance tout au bout multiplie ou divise le poids d'une gamme (1 + 0,8, ou 1 − 0,8).
pub const LEAN: f64 = 0.8;

/// Le poids le plus bas qu'une gamme garde, en part de son poids d'origine.
pub const FLOOR: f64 = 0.2;

const MAJOR_THIRD: u8 = 4;

/// Vrai pour une gamme lumineuse : sa tierce est majeure.
#[must_use]
pub fn is_bright(scale: ScaleId) -> bool {
    scale.scale().intervals.contains(&MAJOR_THIRD)
}

/// Le poids `weight` d'une gamme, penché par l'ambiance.
#[must_use]
pub fn leaned(weight: f64, scale: ScaleId, ambiance: Amount) -> f64 {
    let lean = (f64::from(ambiance.get()) - 50.0) / 50.0;
    let toward = if is_bright(scale) { lean } else { -lean };
    weight * (1.0 + LEAN * toward).max(FLOOR)
}
