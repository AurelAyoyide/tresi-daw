//! Ce que les compositeurs de couche partagent : la session à lire, le registre d'un rôle, l'accord qui sonne.

use tresi_core::convert::byte;
use tresi_core::num::round_half_up;
use tresi_core::rng::{Rng, mix_seed};
use tresi_session::error::SessionError;
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::Role;
use tresi_session::request::Request;
use tresi_style::Style;
use tresi_style::record::RoleSpec;
use tresi_theory::chord::Chord;
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::Pitch;
use tresi_theory::scale::ScaleId;
use tresi_theory::voicing::Range;

/// La session telle qu'un compositeur de couche la lit.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    /// La fiche du style.
    pub style: &'a Style,
    /// La demande.
    pub request: &'a Request,
    /// Le groove.
    pub groove: Groove,
    /// L'harmonie.
    pub harmony: &'a Harmony,
    /// La gamme de la mélodie.
    pub melody_scale: ScaleId,
}

impl Ctx<'_> {
    /// La fiche du rôle dans ce style.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidNote`] si le style n'a pas ce rôle.
    pub fn spec(&self, role: Role) -> Result<&RoleSpec, SessionError> {
        self.style
            .roles
            .iter()
            .find(|r| r.role == role)
            .ok_or(SessionError::InvalidNote)
    }

    /// Le registre du rôle.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidNote`] si le style n'a pas ce rôle ou si son registre est vide.
    pub fn range(&self, role: Role) -> Result<Range, SessionError> {
        let spec = self.spec(role)?;
        let (low, high) = Pitch::new(spec.register.min)
            .zip(Pitch::new(spec.register.max))
            .ok_or(SessionError::InvalidNote)?;
        Range::new(low, high).map_err(|_| SessionError::InvalidNote)
    }

    /// L'Énergie, de 0 à 1.
    #[must_use]
    pub fn energy(&self) -> f64 {
        f64::from(self.request.energy.get()) / 100.0
    }

    /// Un hasard propre à `salt`, tiré de la graine de la demande.
    #[must_use]
    pub fn rng(&self, salt: u32) -> Rng {
        Rng::new(mix_seed(self.request.seed, salt))
    }

    /// L'accord qui sonne au pas `step` ; sans accord, la tonique et sa quinte.
    #[must_use]
    pub fn chord_at(&self, step: u32) -> Chord {
        chord_at(self.harmony, step)
    }
}

/// L'accord qui sonne au pas `step` de `harmony` ; sans accord, la tonique et sa quinte.
#[must_use]
pub fn chord_at(harmony: &Harmony, step: u32) -> Chord {
    harmony.chord_at(step).map_or_else(
        || Chord {
            root: harmony.tonic(),
            intervals: vec![0, 7],
        },
        |e| e.chord.clone(),
    )
}

/// Une vélocité autour de `base`, à cinq près, bornée de 1 à 127.
pub fn velocity(rng: &mut Rng, base: f64) -> u8 {
    byte(round_half_up((base + (rng.next_f64() - 0.5) * 10.0).clamp(1.0, 127.0)))
}

/// Vrai si `pitch`, sans être une note de `chord`, sonne à un demi-ton de l'une d'elles.
#[must_use]
pub fn rubs(chord: &Chord, pitch: Pitch) -> bool {
    !chord.contains(pitch.class()) && [1, -1].iter().any(|&d| chord.contains(pitch.class().transpose(d)))
}

/// La note empruntée que `pitch` contredit : une note de `chord` hors de `scale`, à un demi-ton de `pitch`, qui n'est
/// pas elle-même dans l'accord. Sur un accord emprunté, la mélodie prend cette note au lieu de la contredire.
#[must_use]
pub fn borrowed_twin(chord: &Chord, scale: PitchClassSet, pitch: Pitch) -> Option<Pitch> {
    if chord.contains(pitch.class()) {
        return None;
    }
    [1, -1].into_iter().find_map(|d| {
        let class = pitch.class().transpose(d);
        (chord.contains(class) && !scale.contains(class))
            .then(|| pitch.transpose(d))
            .flatten()
    })
}
