//! Les couches : un rôle, et les notes de ce rôle.

use tresi_theory::pitch::Pitch;

use crate::error::SessionError;
use crate::groove::Groove;

/// Le rôle d'une couche dans la session (voir `docs/MELODIE-DECISION.md`, section 5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// La mélodie principale : le hook, ce qu'on retient.
    Lead,
    /// Les accords, joués ou tenus.
    Chords,
    /// La contre-mélodie : elle répond à la mélodie dans ses silences.
    Counter,
    /// Une nappe tenue qui remplit l'espace.
    Pad,
    /// Un arpège ou un motif répété, régulier.
    Arp,
    /// La mélodie principale doublée, à l'octave ou sur un autre son.
    Double,
    /// La basse : quand frapper vient de la batterie, quelle note vient de l'harmonie.
    Bass,
    /// La batterie.
    Drums,
}

/// Une note d'une couche, en ticks (480 par noire).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerNote {
    /// Le départ, en ticks depuis le début de la boucle.
    pub start: u32,
    /// La durée, en ticks (au moins 1).
    pub length: u32,
    /// La hauteur.
    pub pitch: Pitch,
    /// La vélocité, de 1 à 127.
    pub velocity: u8,
    /// La hauteur d'où la note glisse jusqu'à la sienne (une 808, un portamento), ou rien.
    pub glide_from: Option<Pitch>,
}

/// Une couche : son rôle et ses notes, rangées par départ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    role: Role,
    notes: Vec<LayerNote>,
}

impl Layer {
    /// La plus forte vélocité MIDI.
    pub const MAX_VELOCITY: u8 = 127;

    /// Une couche de `role` pour `groove`, notes rangées par départ.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidNote`] pour une note de durée ou de vélocité nulle, de vélocité au-delà de 127, ou qui
    /// commence hors de la boucle.
    pub fn new(groove: Groove, role: Role, mut notes: Vec<LayerNote>) -> Result<Self, SessionError> {
        let valid = |n: &LayerNote| {
            n.length > 0 && (1..=Self::MAX_VELOCITY).contains(&n.velocity) && n.start < groove.loop_ticks()
        };
        if !notes.iter().all(valid) {
            return Err(SessionError::InvalidNote);
        }
        notes.sort_by_key(|n| (n.start, n.pitch));
        Ok(Self { role, notes })
    }

    /// Son rôle.
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// Ses notes, rangées par départ.
    #[must_use]
    pub fn notes(&self) -> &[LayerNote] {
        &self.notes
    }
}
