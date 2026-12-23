//! La note avant son passage en ticks : un pas de la grille (fractionnaire pour les triolets), une force, et ce que
//! le style y ajoute (longueur, hauteur, charleston ouverte, glissé).

use tresi_core::time::ONE_SHOT_NOTE;

/// Une note en pas, comme les objets `{ step, v, len, midi, open, glideFrom }` du JavaScript.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draft {
    /// Pas de départ (16 par mesure).
    pub step: f64,
    /// Force (vélocité avant les bornes 1 à 127).
    pub v: i32,
    /// Longueur en pas, si la note en a une (808, basse, charleston ouverte du boom bap).
    pub len: Option<f64>,
    /// Hauteur MIDI ; sinon le son d'un coup, sur C5.
    pub midi: i32,
    /// Charleston ouverte.
    pub open: bool,
    /// La hauteur d'où la note glisse.
    pub glide_from: Option<i32>,
}

impl Draft {
    /// Un coup de batterie, sans longueur.
    #[must_use]
    pub const fn hit(step: f64, v: i32) -> Self {
        Self {
            step,
            v,
            len: None,
            midi: ONE_SHOT_NOTE,
            open: false,
            glide_from: None,
        }
    }

    /// Une note tenue, à sa hauteur.
    #[must_use]
    pub const fn held(step: f64, len: f64, midi: i32, v: i32) -> Self {
        Self {
            step,
            v,
            len: Some(len),
            midi,
            open: false,
            glide_from: None,
        }
    }

    /// Une note à sa hauteur, dont la longueur viendra plus tard.
    #[must_use]
    pub const fn pitched(step: f64, midi: i32, v: i32) -> Self {
        Self {
            step,
            v,
            len: None,
            midi,
            open: false,
            glide_from: None,
        }
    }
}

/// Trie par pas, en gardant l'ordre d'ajout à égalité (comme `notes.sort((a, b) => a.step - b.step)`).
pub fn sort_by_step(notes: &mut [Draft]) {
    // `partial_cmp` comme la soustraction du JavaScript : 0 et −0 sont égaux (`total_cmp` les séparerait).
    notes.sort_by(|a, b| a.step.partial_cmp(&b.step).unwrap_or(std::cmp::Ordering::Equal));
}
