//! La table des styles du moteur commun, dans l'ordre de la page.

use crate::world::data::dembow;
use crate::world::meta::Meta;

/// Tous les styles du moteur commun.
pub const TABLE: &[&Meta] = &[
    &dembow::REGGAETON_META,
    &dembow::NEOPERREO_META,
    &dembow::DOMINICANO_META,
    &dembow::MOOMBAHTON_META,
];
