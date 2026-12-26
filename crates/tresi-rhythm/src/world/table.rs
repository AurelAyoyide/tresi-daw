//! La table des styles du moteur commun, dans l'ordre de la page.

use crate::world::data::{afro, dancehall, dembow, mzansi};
use crate::world::meta::Meta;

/// Tous les styles du moteur commun.
pub const TABLE: &[&Meta] = &[
    &dembow::REGGAETON_META,
    &dembow::NEOPERREO_META,
    &dembow::DOMINICANO_META,
    &dembow::MOOMBAHTON_META,
    &dancehall::DANCEHALL_META,
    &dancehall::TRAP_META,
    &dancehall::SHATTA_META,
    &dancehall::AFRO_META,
    &dancehall::GENGETONE_META,
    &dancehall::REGGAE_META,
    &afro::AFROBEATS_META,
    &afro::AFROSWING_META,
    &afro::AZONTO_META,
    &afro::AFROTRAP_META,
    &afro::BONGO_META,
    &afro::CHAMPETA_META,
    &mzansi::AMAPIANO_META,
    &mzansi::PRIVATE_META,
    &mzansi::BACARDI_META,
    &mzansi::THREESTEP_META,
    &mzansi::GQOM_META,
    &mzansi::KWAITO_META,
];
