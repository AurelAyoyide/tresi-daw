//! Les tensions tenues : une note tenue d'un temps ou plus prend la neuvième, la onzième ou la treizième de l'accord
//! au lieu d'une de ses notes (moteur 47, `melodic-tensions.js`).
//!
//! Mesuré le 2026-12-24 sur la ligne du dessus des 27 mélodies de UK drill de PRODBYLJS
//! (`docs/mesures/MELODIES-REPRISES.md`) : 56 des 211 notes tenues (27 %) sont une de ces tensions, 34 sur un temps
//! fort, et aucune ne frotte d'un demi-ton contre une note de l'accord. Le moteur en écrivait 7 %.

use tresi_core::rng::Rng;
use tresi_theory::chord::Chord;
use tresi_theory::pitch::Pitch;

use super::pitch::Palette;

/// La neuvième, la onzième et la treizième, en demi-tons au-dessus de la fondamentale (ramenées dans l'octave).
const TENSIONS: [u8; 3] = [2, 5, 9];

/// Quand une note tenue peut prendre une tension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tension {
    /// La part, de 0 à 1, des notes d'appui tenues qui la prennent.
    pub share: f64,
    /// Une note est tenue à partir de ce nombre de cases (un temps).
    pub from_cells: u32,
}

impl Tension {
    /// Aucune tension.
    pub const NONE: Self = Self {
        share: 0.0,
        from_cells: u32::MAX,
    };

    /// Vrai si la note d'appui de `length` cases prend une tension ; ne tire rien quand la part est nulle, pour que
    /// les styles sans tension gardent les mêmes mélodies.
    pub fn wanted(self, rng: &mut Rng, length: u32) -> bool {
        self.share > 0.0 && length >= self.from_cells && rng.next_f64() < self.share
    }
}

/// La note tenue d'appui : la tension de `chord` la plus proche de `target` dans la gamme, à `cap` demi-tons au plus
/// de `previous` (hors de l'accord, sans frotter d'un demi-ton contre une de ses notes) ; sans tension possible, la
/// note de l'accord la plus proche.
#[must_use]
pub fn held(palette: &Palette, chord: &Chord, target: Pitch, previous: Option<Pitch>, cap: u8) -> Pitch {
    near(palette, chord, target, previous, cap)
        .or_else(|| palette.chord_tone_near(chord, target, previous, cap))
        .unwrap_or(target)
}

fn near(palette: &Palette, chord: &Chord, target: Pitch, previous: Option<Pitch>, cap: u8) -> Option<Pitch> {
    let root = chord.root;
    palette
        .pool
        .iter()
        .copied()
        .filter(|p| TENSIONS.contains(&root.interval_to(p.class())))
        .filter(|&p| !chord.contains(p.class()) && !crate::support::rubs(chord, p))
        .filter(|p| previous.is_none_or(|q| q.distance(*p) <= cap))
        .min_by_key(|p| 5 * u32::from(p.distance(target)) + previous.map_or(0, |q| 3 * u32::from(q.distance(*p))))
}
