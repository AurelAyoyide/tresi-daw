//! La table des styles du moteur commun, dans l'ordre de la page. Un style ne change jamais de place : son numéro
//! n'est pas dans ses codes, mais les tests parcourent la table dans cet ordre.

use crate::world::data::dembow;
use crate::world::meta::Meta;

/// Tous les styles du moteur commun.
pub const TABLE: &[&Meta] = &[&dembow::REGGAETON_META];
