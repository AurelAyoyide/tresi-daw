//! Le jeu d'un instrument : comment une ligne est jouée, pas quelles notes elle joue. Chaque effet devient une courbe
//! de hauteur en cents posée sur une note (le pitch bend du MIDI).
//!
//! - Le glissé : depuis la note d'où la note glisse (la 808 de la drill et de la trap, un synthé à portamento).
//! - Le scoop : une attaque par en dessous, sur une note longue qui suit un silence (voix pop, R&B, jazz).
//! - Le vibrato : une oscillation régulière qui arrive après le début d'une note tenue.
//!
//! Les valeurs viennent des profils de jeu du moteur 47 ; elles se confirment à l'oreille.

use tresi_core::time::GLIDE_TICKS;

use crate::record::Provenance;

/// Le glissé : le temps pour rejoindre la note écrite depuis la note d'où elle glisse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    /// La durée du glissé, en ticks.
    pub ticks: u32,
}

/// Le scoop : la note commence plus bas et monte jusqu'à sa hauteur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scoop {
    /// De combien la note commence plus bas, en cents.
    pub cents: u32,
    /// Le temps pour rejoindre la note, en ticks.
    pub ticks: u32,
    /// Seules les notes au moins aussi longues, en ticks, ont un scoop.
    pub min_ticks: u32,
}

/// Le vibrato : une oscillation autour de la note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vibrato {
    /// L'amplitude, en cents de part et d'autre de la note.
    pub cents: u32,
    /// La vitesse, en oscillations par seconde.
    pub rate_hz: f64,
    /// Où il commence, en part de la durée de la note (0 : dès l'attaque).
    pub delay: f64,
    /// Seules les notes au moins aussi longues, en ticks, ont un vibrato.
    pub min_ticks: u32,
}

/// Le jeu d'une couche.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expression {
    /// Le glissé, sur les notes qui glissent depuis une autre.
    pub glide: Option<Glide>,
    /// Le scoop.
    pub scoop: Option<Scoop>,
    /// Le vibrato.
    pub vibrato: Option<Vibrato>,
}

impl Expression {
    /// Un jeu droit : la note écrite, ni glissé, ni scoop, ni vibrato.
    pub const DRY: Self = Self {
        glide: None,
        scoop: None,
        vibrato: None,
    };
}

/// Le jeu d'un style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    /// Le jeu de la mélodie principale (et de sa doublure).
    pub lead: Expression,
    /// Le jeu de la basse.
    pub bass: Expression,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}

/// Le jeu de la drill, de la trap et du boom bap : une mélodie droite (profil « dry » du moteur 47), une basse qui
/// glisse quand la rythmique le demande (le glissé de la 808 du moteur de rythme).
pub const RAP: Play = Play {
    lead: Expression::DRY,
    bass: Expression {
        glide: Some(Glide { ticks: GLIDE_TICKS }),
        scoop: None,
        vibrato: None,
    },
    provenance: Provenance::Measured,
};
